//! Serial PDF worker used by the visual workspace. No window or COM objects here.
use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::Value;

fn pdf_path(v: &Value) -> Result<PathBuf> {
    let p = PathBuf::from(v.as_str().context("Choose a file")?);
    ensure!(
        p.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf")),
        "Only PDF files can be added"
    );
    ensure!(p.is_file(), "This file has moved or is unavailable");
    Ok(p)
}

fn inspect(pdfium: &Pdfium, req: &Value) -> Result<Value> {
    let path = pdf_path(&req["path"])?;
    let size = path.metadata()?.len();
    let doc = pdfium
        .load_pdf_from_file(&path, None)
        .map_err(|_| anyhow::anyhow!("Choose a valid, unlocked PDF."))?;
    let pages = doc.pages().len();
    ensure!(pages > 0, "This document has no pages");
    let page = doc.pages().get(0)?;
    Ok(json!({"type":"info","path":path,"bytes":size,"pages":pages,
        "width":f64::from(page.width().value),"height":f64::from(page.height().value)}))
}

fn preview(pdfium: &Pdfium, req: &Value) -> Result<Value> {
    let path = pdf_path(&req["path"])?;
    let doc = pdfium
        .load_pdf_from_file(&path, None)
        .context("Cannot reopen this PDF")?;
    let index = req["page"].as_i64().unwrap_or_default();
    ensure!(
        (1..=doc.pages().len() as i64).contains(&index),
        "Page unavailable"
    );
    let page = doc.pages().get(index as i32 - 1)?;
    let (w, h) = (page.width().value, page.height().value);
    let layout = Size::LongEdge(1440).layout(w.into(), h.into())?;
    let removed = req["remove"] == true && render::hide_page_fill(&page)?;
    let mut png = Vec::new();
    render::write_png(&page, &layout, 1, &mut png, None)?;
    Ok(
        json!({"type":"preview","token":req["token"],"path":path,"width":f64::from(w),"height":f64::from(h),
        "removed":removed,"image":STANDARD.encode(png)}),
    )
}

fn export(
    pdfium: &Pdfium,
    req: &Value,
    cancel: &AtomicBool,
    notify: &dyn Fn(Value),
) -> Result<Value> {
    let inputs = req["files"]
        .as_array()
        .context("Select at least one PDF")?
        .iter()
        .map(|p| p.as_str().map(PathBuf::from).context("Invalid PDF path"))
        .collect::<Result<Vec<_>>>()?;
    let output = req["output"].as_str().map(PathBuf::from);
    if let Some(dir) = &output {
        ensure!(dir.is_dir(), "Choose an available destination folder.")
    }
    let options = Options {
        inputs,
        output,
        one_folder: req["one"] == true,
        size: req["size"]
            .as_str()
            .unwrap_or("")
            .parse()
            .map_err(anyhow::Error::msg)?,
        quality: req["quality"]
            .as_u64()
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(0),
        pages: req["pages"].as_str().unwrap_or("all").to_owned(),
        remove_background: req["remove"] == true,
        overwrite: false,
        json: false,
    };
    let result = convert(pdfium, &options, Some(&ExportObserver { notify, cancel }));
    Ok(
        json!({"type":"done","stopped":cancel.load(Ordering::Relaxed),
        "error":result.err().map(|e|format!("{e:#}"))}),
    )
}

pub fn process(pdfium: &Pdfium, req: Value, cancel: &AtomicBool, notify: &dyn Fn(Value)) {
    let result = match req["type"].as_str().unwrap_or("") {
        "inspect" => inspect(pdfium, &req),
        "preview" => preview(pdfium, &req),
        "export" => export(pdfium, &req, cancel, notify),
        _ => return,
    };
    notify(result.unwrap_or_else(|e| {
        json!({"type":"error","action":req["type"],"token":req["token"],
        "path":req["path"],"message":format!("{e:#}")})
    }))
}
