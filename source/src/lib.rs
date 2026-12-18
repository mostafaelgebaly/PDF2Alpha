mod render;
mod size;

use anyhow::{Context, Result, bail, ensure};
use clap::Parser;
use pdfium_render::prelude::*;
use serde_json::json;
use size::Size;
use std::{
    collections::BTreeSet,
    env,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};
use tempfile::NamedTempFile;

#[derive(Debug, Parser)]
#[command(
    name = "pdf2alpha",
    version,
    about = "Export PDF pages as lossless PNGs with transparent empty areas.",
    after_help = "For the visual workspace launch PDF2Alpha.exe in the parent folder.\nEach PDF gets its own folder by default. With --one-folder, the default destination is PNGs beside the first PDF.\nPainted backgrounds and white artwork remain visible by default.\n\nExamples:\n  pdf2alpha drawing.pdf -s 2048 -q 3\n  pdf2alpha first.pdf second.pdf --one-folder -o images -s 2048 -q 3 --json\n  pdf2alpha book.pdf -p 1,3-5 -s 1920x1080 -o images --json"
)]
pub struct Options {
    /// One or more PDFs to render with the same settings
    #[arg(value_name = "PDF", required = true)]
    inputs: Vec<PathBuf>,
    /// Output location, used directly with --one-folder or a single PDF
    #[arg(short, long, value_name = "DIR")]
    output: Option<PathBuf>,
    /// Save all pages together as <PDF name>_01.png, <PDF name>_02.png, etc.
    #[arg(long)]
    one_folder: bool,
    /// Long edge, DPI, exact WxH, fit:WxH without padding, or auto:WxH to also follow page orientation
    #[arg(short, long, default_value = "144dpi", value_name = "SIZE")]
    size: Size,
    /// Supersampling per axis, from 1 (fast) to 4 (finest). PNG stays lossless
    #[arg(short, long, default_value_t=2, value_parser=clap::value_parser!(u32).range(1..=4))]
    quality: u32,
    /// One-based pages and inclusive ranges, e.g. 1,3-5
    #[arg(short, long, default_value = "all", value_name = "LIST")]
    pages: String,
    /// Hide a simple opaque full-page rectangle if it is the first object
    #[arg(long)]
    remove_background: bool,
    /// Replace existing PNGs with matching names
    #[arg(long)]
    overwrite: bool,
    /// Write one JSON object per saved page to stdout
    #[arg(long)]
    json: bool,
}

fn select_pages(spec: &str, count: i32) -> Result<Vec<i32>> {
    ensure!(count > 0, "The document has no pages");
    if spec.trim().eq_ignore_ascii_case("all") {
        return Ok((1..=count).collect());
    }
    let number = |s: &str| -> Result<i32> {
        let n = s
            .trim()
            .parse::<i32>()
            .context("Use page numbers or ranges such as 1,3-5")?;
        ensure!(
            (1..=count).contains(&n),
            "Page {n} is outside the document (1-{count})"
        );
        Ok(n)
    };
    let mut pages = BTreeSet::new();
    for part in spec.split(',') {
        if let Some((a, b)) = part.split_once('-') {
            let (start, end) = (number(a)?, number(b)?);
            ensure!(start <= end, "Page range {part} is reversed");
            pages.extend(start..=end);
        } else {
            pages.insert(number(part)?);
        }
    }
    Ok(pages.into_iter().collect())
}

fn output_folder(
    input: &Path,
    opts: &Options,
    interactive: bool,
    reserved: &mut BTreeSet<String>,
) -> Result<PathBuf> {
    if opts.one_folder {
        return match &opts.output {
            Some(dir) => Ok(std::path::absolute(dir)?),
            None => Ok(std::path::absolute(&opts.inputs[0])?.with_file_name("PNGs")),
        };
    }
    let parent = match &opts.output {
        Some(dir) if opts.inputs.len() == 1 && !interactive => {
            return Ok(std::path::absolute(dir)?);
        }
        Some(dir) => std::path::absolute(dir)?,
        None => input.parent().context("Missing PDF folder")?.to_owned(),
    };
    let mut base = input
        .file_stem()
        .context("Invalid PDF filename")?
        .to_owned();
    base.push("-png");
    // Reserve each folder even with --overwrite. Separate inputs named e.g.
    // A/plan.pdf and B/plan.pdf must never replace one another in a batch.
    for n in 1usize.. {
        let mut name = base.clone();
        if n > 1 {
            name.push(format!(" ({n})"));
        }
        let dir = parent.join(name);
        if interactive && dir.try_exists()? {
            continue;
        }
        if reserved.insert(dir.to_string_lossy().to_lowercase()) {
            return Ok(dir);
        }
    }
    bail!("No available output folder")
}

pub fn run_cli() -> Result<()> {
    let opts = Options::parse();
    let pdfium = load_pdfium()?;
    convert(&pdfium, &opts, None).map(|_| ())
}

pub fn load_pdfium() -> Result<Pdfium> {
    let dll_name = Pdfium::pdfium_platform_library_name();
    let mut dll = env::current_exe()?.with_file_name(&dll_name);
    if !dll.is_file() {
        dll = env::current_exe()?.with_file_name("engine").join(dll_name);
    }
    Ok(Pdfium::new(Pdfium::bind_to_library(&dll).with_context(
        || {
            format!(
                "Cannot load {}. Keep the engine folder with PDF2Alpha.",
                dll.display()
            )
        },
    )?))
}

pub mod jobs;

struct ExportObserver<'a> {
    notify: &'a dyn Fn(serde_json::Value),
    cancel: &'a AtomicBool,
}

fn convert(
    pdfium: &Pdfium,
    opts: &Options,
    observer: Option<&ExportObserver<'_>>,
) -> Result<Vec<PathBuf>> {
    let interactive = observer.is_some();
    ensure!(!opts.inputs.is_empty(), "Select at least one PDF");
    ensure!(
        (1..=4).contains(&opts.quality),
        "Choose a quality level from 1 to 4"
    );
    let mut reserved = BTreeSet::new();
    let mut saved = Vec::new();
    let mut errors = Vec::new();
    let total = opts.inputs.len();
    for (index, file) in opts.inputs.iter().enumerate() {
        if observer.is_some_and(|o| o.cancel.load(Ordering::Relaxed)) {
            break;
        }
        if !interactive && !opts.json && total > 1 {
            println!("[{}/{}] Exporting {}", index + 1, total, file.display());
        }
        let result = (|| -> Result<PathBuf> {
            let input = std::path::absolute(file)?;
            ensure!(input.is_file(), "Cannot find PDF");
            let dir = output_folder(&input, opts, interactive, &mut reserved)?;
            convert_file(pdfium, opts, &input, &dir, observer, &mut reserved)?;
            Ok(dir)
        })();
        match result {
            Ok(dir) => saved.push(dir),
            Err(err) => {
                if let Some(o) = observer {
                    if o.cancel.load(Ordering::Relaxed) {
                        break;
                    }
                    (o.notify)(json!({"type":"failed","path":file,"message":format!("{err:#}")}));
                }
                errors.push(format!("{} — {err:#}", file.display()))
            }
        }
    }
    if !errors.is_empty() {
        let failed = errors.len();
        if interactive && failed > 4 {
            errors.truncate(4);
            errors.push(format!("… and {} more.", failed - 4));
        }
        bail!(
            "Exported {} of {total} PDFs. {failed} failed.\n{}",
            saved.len(),
            errors.join("\n")
        );
    }
    Ok(saved)
}

fn convert_file(
    pdfium: &Pdfium,
    opts: &Options,
    input: &Path,
    dir: &Path,
    observer: Option<&ExportObserver<'_>>,
    reserved: &mut BTreeSet<String>,
) -> Result<()> {
    let interactive = observer.is_some();
    let doc = pdfium
        .load_pdf_from_file(input, None)
        .context("Cannot open file. Check that it is a valid, unlocked PDF")?;
    let count = doc.pages().len();
    let pages = select_pages(&opts.pages, count)?;
    let digits = if opts.one_folder {
        2
    } else {
        count.to_string().len().max(3)
    };
    let path_for = |prefix: &OsString, n: i32| {
        let mut name = prefix.clone();
        name.push(format!("{n:0digits$}.png"));
        dir.join(name)
    };
    let mut prefix = OsString::from("page-");
    if opts.one_folder {
        // Reserve one prefix for the entire document, even with --overwrite.
        // In the picker, also avoid older exports already in this destination.
        let stem = input.file_stem().context("Invalid PDF filename")?;
        'names: for copy in 1usize.. {
            let mut candidate = stem.to_owned();
            if copy > 1 {
                candidate.push(format!(" ({copy})"));
            }
            candidate.push("_");
            let key = candidate.to_string_lossy().to_lowercase();
            if reserved.contains(&key) {
                continue;
            }
            if interactive {
                for &n in &pages {
                    if path_for(&candidate, n).try_exists()? {
                        continue 'names;
                    }
                }
            }
            reserved.insert(key);
            prefix = candidate;
            break;
        }
    }
    let path = |n: i32| path_for(&prefix, n);
    if !opts.overwrite {
        for &n in &pages {
            if path(n).try_exists()? {
                bail!(
                    "{} already exists. Choose another --output folder or pass --overwrite",
                    path(n).display()
                );
            }
        }
    }
    fs::create_dir_all(dir).with_context(|| format!("Cannot create {}", dir.display()))?;
    for n in pages {
        if let Some(o) = observer {
            ensure!(!o.cancel.load(Ordering::Relaxed), "Export stopped");
            (o.notify)(json!({"type":"rendering","path":input,"page":n}));
        }
        let page = doc
            .pages()
            .get(n - 1)
            .with_context(|| format!("Cannot load page {n}"))?;
        let layout = opts
            .size
            .layout(page.width().value.into(), page.height().value.into())
            .with_context(|| format!("Page {n}"))?;
        let removed = opts.remove_background
            && render::hide_page_fill(&page)
                .with_context(|| format!("Cannot check the background on page {n}"))?;
        let output = path(n);
        let mut temp = NamedTempFile::new_in(dir)
            .with_context(|| format!("Cannot write to {}", dir.display()))?;
        render::write_png(
            &page,
            &layout,
            opts.quality,
            temp.as_file_mut(),
            observer.map(|o| o.cancel),
        )
        .with_context(|| format!("Cannot render page {n}"))?;
        // Publish only complete PNGs. The no-clobber operation also covers races.
        if opts.overwrite {
            temp.persist(&output)
        } else {
            temp.persist_noclobber(&output)
        }
        .with_context(|| format!("Cannot save {}", output.display()))?;
        let (width, height) = layout.canvas;
        if let Some(o) = observer {
            (o.notify)(
                json!({"type":"saved","path":input,"folder":dir,"file":output,"page":n,"removed":removed,
                       "width":width,"height":height}),
            );
        } else if opts.json {
            println!(
                "{}",
                json!({"input":input,"page":n,"width":width,"height":height,"path":output,"quality":opts.quality,"background_removed":removed})
            );
        } else {
            let note = match (opts.remove_background, removed) {
                (false, _) => "",
                (true, true) => "  (page fill removed)",
                (true, false) => "  (no simple page fill detected)",
            };
            println!("Page {n}  {width} x {height}  {}{note}", output.display());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection() {
        assert_eq!(select_pages("all", 3).unwrap(), [1, 2, 3]);
        assert_eq!(select_pages("4, 1-2,2", 4).unwrap(), [1, 2, 4]);
        for s in ["2-1", "3", "0", "0-1", "1,", "", "1-999999999"] {
            assert!(select_pages(s, 2).is_err());
        }
    }
}
