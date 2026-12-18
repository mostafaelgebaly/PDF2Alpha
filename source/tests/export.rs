//! End-to-end test of the portable Windows package, including the bundled PDFium.
#![cfg(all(windows, target_arch = "x86_64"))]

use std::{
    fs,
    io::{BufReader, Cursor},
    path::Path,
    process::Command,
};

fn read(path: &Path) -> (u32, u32, Vec<u8>) {
    let bytes = fs::read(path).unwrap();
    let mut decoder = png::Decoder::new(BufReader::new(Cursor::new(bytes)))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; decoder.output_buffer_size().unwrap()];
    let info = decoder.next_frame(&mut pixels).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    (info.width, info.height, pixels)
}

fn portable_app() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    let exe = tmp.path().join("pdf2alpha.exe");
    fs::copy(env!("CARGO_BIN_EXE_pdf2alpha"), &exe).unwrap();
    fs::copy("../engine/pdfium.dll", tmp.path().join("pdfium.dll")).unwrap();
    tmp
}

#[test]
fn preset_fit_and_fixed_canvas_use_each_pages_dimensions() {
    let dir = portable_app();
    let root = dir.path();
    fs::copy("tests/mixed.pdf", root.join("test.pdf")).unwrap();
    for (spec, sizes) in [
        (
            "auto:1920x1080",
            [(1440, 1080), (960, 1920), (1080, 1080), (1080, 1620)],
        ),
        (
            "fit:1920x1080",
            [(1440, 1080), (540, 1080), (1080, 1080), (720, 1080)],
        ),
        ("1920x1080", [(1920, 1080); 4]),
    ] {
        let out = Command::new(root.join("pdf2alpha.exe"))
            .current_dir(root)
            .args([
                "test.pdf",
                "--size",
                spec,
                "--one-folder",
                "--overwrite",
                "-q",
                "1",
                "--json",
            ])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let log = String::from_utf8(out.stdout).unwrap();
        assert_eq!(log.lines().count(), 4);
        for (i, (w, h)) in sizes.into_iter().enumerate() {
            let (width, height, pixels) = read(&root.join(format!("PNGs/test_{:02}.png", i + 1)));
            assert_eq!((width, height), (w, h), "{spec} page {}", i + 1);
            if i == 1 {
                if spec == "1920x1080" {
                    // The opaque page is centered, with 690 transparent columns on either side.
                    assert_eq!(pixels[4 * 689 + 3], 0);
                    assert_eq!(pixels[4 * 690 + 3], 255);
                    assert_eq!(pixels[4 * 1229 + 3], 255);
                    assert_eq!(pixels[4 * 1230 + 3], 0);
                } else {
                    assert_eq!(pixels[3], 255);
                    assert_eq!(pixels.last(), Some(&255));
                }
            }
        }
    }
}

#[test]
fn mixed_pdf() {
    let tmp = portable_app();
    let exe = tmp.path().join("pdf2alpha.exe");
    let input = tmp.path().join("رسم 01.pdf");
    fs::copy("tests/mixed.pdf", &input).unwrap();
    let run = |args: &[&str]| {
        Command::new(&exe)
            .current_dir(tmp.path())
            .arg(&input)
            .args(args)
            .output()
            .unwrap()
    };
    let out = run(&["-s", "400", "-q", "2", "--json"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let items: Vec<serde_json::Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(items.len(), 4);
    let path = |n: usize| Path::new(items[n - 1]["path"].as_str().unwrap());
    let (w, h, rgba) = read(path(1));
    assert_eq!((w, h), (400, 300));
    let at = |x: usize, y: usize| &rgba[(400 * y + x) * 4..][..4];
    assert_eq!(at(5, 5)[3], 0);
    assert_eq!(at(90, 120), [255, 255, 255, 255]); // opaque white vector
    assert_eq!(at(40, 120), [20, 46, 110, 255]);
    assert!((126..=129).contains(&at(180, 120)[3])); // translucent rectangle
    assert_eq!(at(230, 120), [0, 180, 144, 255]);
    assert_eq!(at(270, 120), [240, 72, 40, 128]); // PNG soft mask
    assert_eq!(at(310, 120)[3], 0);
    assert_eq!(at(350, 120), [255, 255, 255, 255]);
    assert_eq!(read(path(2)).2[3], 255); // page fill kept by default
    assert!(read(path(3)).2.iter().all(|&byte| byte == 0));
    assert_eq!(
        (items[3]["width"].as_u64(), items[3]["height"].as_u64()),
        (Some(267), Some(400))
    );
    assert!(!run(&["-s", "500"]).status.success()); // existing files protected
    assert_eq!(read(path(1)).0, 400);
    let out = run(&[
        "--overwrite",
        "--remove-background",
        "--pages",
        "2",
        "--size",
        "300x300",
        "-q",
        "4",
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let (w, h, rgba) = read(path(2));
    assert_eq!((w, h), (300, 300));
    assert_eq!(rgba[(150 * 300 + 100) * 4 + 3], 0);
    assert_eq!(&rgba[(150 * 300 + 150) * 4..][..4], [0, 0, 255, 255]);
    assert_eq!(read(path(1)).0, 400);
    assert_eq!(fs::read(input).unwrap(), include_bytes!("mixed.pdf"));
}

#[test]
fn batch_separates_identically_named_inputs() {
    let temp = portable_app();
    let root = temp.path();
    for subdir in ["One", "Two"] {
        let dir = root.join(subdir);
        fs::create_dir(&dir).unwrap();
        fs::copy("tests/mixed.pdf", dir.join("Floor plan.pdf")).unwrap();
    }
    let out = Command::new(root.join("pdf2alpha.exe"))
        .current_dir(root)
        .args([
            "One/Floor plan.pdf",
            "Two/Floor plan.pdf",
            "-o",
            "out",
            "--overwrite",
            "-p",
            "1,3",
            "-s",
            "160x120",
            "-q",
            "3",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let rows: Vec<serde_json::Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(rows.len(), 4);
    assert_ne!(rows[0]["input"], rows[2]["input"]);
    for (i, dir) in ["Floor plan-png", "Floor plan-png (2)"].iter().enumerate() {
        let folder = root.join("out").join(dir);
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 2);
        for (j, page) in [1, 3].iter().enumerate() {
            let row = &rows[i * 2 + j];
            let file = folder.join(format!("page-{page:03}.png"));
            assert_eq!(row["path"], file.to_str().unwrap());
            assert_eq!(row["quality"], 3);
            let (w, h, _) = read(&file);
            assert_eq!((w, h), (160, 120));
        }
    }
}

#[test]
fn batch_continues_past_bad_pdf_and_reports_failure() {
    let temp = portable_app();
    let root = temp.path();
    for name in ["First.pdf", "آخر.pdf"] {
        fs::copy("tests/mixed.pdf", root.join(name)).unwrap();
    }
    fs::write(root.join("broken.pdf"), b"broken").unwrap();
    let out = Command::new(root.join("pdf2alpha.exe"))
        .current_dir(root)
        .args(["First.pdf", "broken.pdf", "آخر.pdf", "-s", "100", "-p", "1"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let errors = String::from_utf8_lossy(&out.stderr);
    assert!(
        errors.contains("broken.pdf") && errors.contains("2 of 3"),
        "{errors}"
    );
    assert!(!root.join("broken-png").exists());
    for dir in ["First-png", "آخر-png"] {
        assert_eq!(read(&root.join(dir).join("page-001.png")).0, 100);
    }
}

#[test]
fn one_folder_preserves_pdf_names_and_original_page_numbers() {
    let temp = portable_app();
    let root = temp.path();
    let dir = root.join("All PNGs");
    fs::create_dir(root.join("other")).unwrap();
    let inputs = ["Floor plan.v2.pdf", "رسم.pdf", "other/Floor plan.v2.PDF"];
    for input in inputs {
        fs::copy("tests/mixed.pdf", root.join(input)).unwrap();
    }
    let result = Command::new(root.join("pdf2alpha.exe"))
        .current_dir(root)
        .args(inputs)
        .args([
            "--one-folder",
            "-o",
            "All PNGs",
            "-s",
            "180",
            "-p",
            "2,4",
            "--overwrite",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let rows: Vec<serde_json::Value> = String::from_utf8(result.stdout)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(rows.len(), 6);
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 6);
    for (i, stem) in ["Floor plan.v2", "رسم", "Floor plan.v2 (2)"]
        .iter()
        .enumerate()
    {
        for (j, number) in [2, 4].iter().enumerate() {
            let path = dir.join(format!("{stem}_{number:02}.png"));
            assert_eq!(rows[i * 2 + j]["path"], path.to_str().unwrap());
            assert_eq!(read(&path).1, 180);
        }
    }
}

#[test]
fn one_folder_defaults_beside_first_pdf_and_protects_existing_images() {
    let temp = portable_app();
    let root = temp.path();
    fs::create_dir(root.join("a")).unwrap();
    fs::copy("tests/mixed.pdf", root.join("a/First.pdf")).unwrap();
    fs::copy("tests/mixed.pdf", root.join("Second.pdf")).unwrap();
    let run = |args: &[&str]| {
        Command::new(root.join("pdf2alpha.exe"))
            .current_dir(root)
            .args(["--one-folder", "-p", "1", "-s", "120"])
            .args(args)
            .output()
            .unwrap()
    };
    let out = run(&["a/First.pdf", "Second.pdf"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let dir = root.join("a/PNGs");
    let first = dir.join("First_01.png");
    assert_eq!(read(&first).0, 120);
    assert_eq!(read(&dir.join("Second_01.png")).0, 120);
    fs::write(&first, b"existing file").unwrap();
    assert!(!run(&["a/First.pdf"]).status.success());
    assert_eq!(fs::read(&first).unwrap(), b"existing file");
    assert!(run(&["a/First.pdf", "--overwrite"]).status.success());
    assert_eq!(read(&first).0, 120);
}
