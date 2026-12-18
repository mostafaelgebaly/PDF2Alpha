//! Exercise the same event flow as the desktop workspace without a window.
#![cfg(all(windows, target_arch = "x86_64"))]
use base64::{Engine, engine::general_purpose::STANDARD};
use pdf2alpha::jobs::process;
use pdfium_render::prelude::*;
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    fs,
    sync::atomic::{AtomicBool, Ordering},
};

#[test]
fn workspace_events_and_safe_reruns() {
    let pdfium = Pdfium::new(Pdfium::bind_to_library("../engine/pdfium.dll").unwrap());
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let input = root.join("Alpine Prints.pdf");
    fs::copy("../engine/Alpine Prints.pdf", &input).unwrap();
    let cancel = AtomicBool::new(false);
    let events = RefCell::new(Vec::<Value>::new());
    let request = |req| {
        process(&pdfium, req, &cancel, &|msg| events.borrow_mut().push(msg));
        events.take()
    };
    let info = request(json!({"type":"inspect","path":input}));
    assert_eq!(info[0]["pages"], 3);
    for (page, remove, expected) in [
        (1, true, false),
        (2, false, false),
        (2, true, true),
        (3, true, true),
    ] {
        let msg =
            &request(json!({"type":"preview","path":input,"page":page,"token":17,"remove":remove}))
                [0];
        assert_eq!(msg["type"], "preview");
        assert_eq!(msg["token"], 17);
        assert_eq!(msg["removed"], expected);
        let bytes = STANDARD.decode(msg["image"].as_str().unwrap()).unwrap();
        assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    }
    let export = json!({"type":"export","files":[input],"pages":"1,3","one":true,
        "size":"384x256","quality":2,"output":root,"remove":true});
    for suffix in ["", " (2)"] {
        let results = request(export.clone());
        assert_eq!(results.len(), 5);
        assert_eq!(results[0]["type"], "rendering");
        assert_eq!(results[1]["type"], "saved");
        assert_eq!(results[3]["page"], 3);
        assert_eq!(results[3]["removed"], true);
        assert_eq!(results[4]["type"], "done");
        assert_eq!(results[4]["stopped"], false);
        assert!(results[4]["error"].is_null());
        for n in [1, 3] {
            assert!(
                root.join(format!("Alpine Prints{suffix}_{n:02}.png"))
                    .is_file()
            );
        }
    }
    process(&pdfium, export, &cancel, &|msg| {
        if msg["type"] == "saved" {
            cancel.store(true, Ordering::Relaxed);
        }
        events.borrow_mut().push(msg)
    });
    let stopped = events.take();
    assert_eq!(stopped.last().unwrap()["stopped"], true);
    assert!(root.join("Alpine Prints (3)_01.png").exists());
    assert!(!root.join("Alpine Prints (3)_03.png").exists());
    assert_eq!(
        fs::read(input).unwrap(),
        include_bytes!("../../engine/Alpine Prints.pdf")
    );
}
