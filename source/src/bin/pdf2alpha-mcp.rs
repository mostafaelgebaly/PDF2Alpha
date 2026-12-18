//! Line-delimited MCP over stdio. Only explicit command-line switches manage a client.
#[path = "../connection.rs"]
mod connection;
use anyhow::{Context, Result, bail, ensure};
use pdfium_render::prelude::Pdfium;
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    env,
    io::{self, BufRead, Write},
    path::{Component, Path, Prefix},
    process::{Command, Stdio},
    sync::atomic::AtomicBool,
};

const MODERN: &str = "2026-07-28";
const LEGACY: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

fn tools() -> Value {
    let path = json!({"type":"string","description":"Absolute path of an existing local PDF on this Windows computer."});
    let paths = json!({"type":"array","minItems":1,"maxItems":128,"items":path});
    let remove = json!({"type":"boolean","default":false,"description":"Try to remove a solid full-page fill. Empty areas are always transparent."});
    let defs = [
        (
            "inspect_pdf",
            "Inspect a local PDF. Returns page count, byte size and first-page dimensions in points.",
            true,
            json!({"path":path}),
            vec!["path"],
        ),
        (
            "preview_pdf",
            "Return a PNG preview of one page to the requesting client. The client may share images with its AI provider. No file is written.",
            true,
            json!({"path":path,"page":{"type":"integer","minimum":1,"default":1},"remove_background":remove}),
            vec!["path"],
        ),
        (
            "export_png",
            "Convert local PDFs to transparent PNGs. Preserves proportions and never replaces an existing file. Returns the actual output paths.",
            false,
            json!({"files":paths,"output":{"type":"string","description":"Existing absolute destination folder. Omit to export beside each source or to PNGs beside the first in one-folder mode."},
            "one_folder":{"type":"boolean","default":false,"description":"Save directly together as Name_01.png, Name_02.png. Otherwise create one folder per PDF."},
            "pages":{"type":"string","default":"all","description":"all or 1-based ranges like 1,3-5"},
            "quality":{"type":"integer","minimum":1,"maximum":4,"default":2},
            "size":{"type":"string","default":"full-hd","description":"hd, full-hd, 2k, qhd, 4k, 8k, classic, square, portrait, vertical, 300dpi, 2048 (long edge), auto:1920x1080 (fit by orientation), fit:1920x1080 (fixed bounds), or 1920x1080 (exact transparent canvas)."},
            "remove_background":remove}),
            vec!["files"],
        ),
        (
            "open_pdf2alpha",
            "Open the PDF2Alpha desktop window with the specified PDFs for the user to review. Only use when an interactive window is requested.",
            false,
            json!({"files":paths}),
            vec!["files"],
        ),
    ];
    Value::Array(defs.into_iter().map(|(name,desc,read,props,required)|json!({
        "name":name,"description":desc,
        "inputSchema":{"type":"object","properties":props,"required":required,"additionalProperties":false},
        "annotations":{"readOnlyHint":read,"destructiveHint":false,"idempotentHint":read,"openWorldHint":false}
    })).collect())
}

fn validate_path(s: &str, pdf: bool) -> Result<()> {
    let p = Path::new(s);
    ensure!(
        p.is_absolute()
            && matches!(p.components().next(), Some(Component::Prefix(x)) if matches!(x.kind(), Prefix::Disk(_)))
            && !s[2..].contains([':', '\0'])
            && !p.components().any(|c| matches!(c, Component::ParentDir)),
        "Use an absolute local drive path without '..', network or device prefixes."
    );
    if pdf {
        ensure!(
            p.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf")) && p.is_file(),
            "Choose an existing PDF on this computer."
        );
    } else {
        ensure!(p.is_dir(), "Choose an existing output folder.");
    }
    Ok(())
}
fn size(s: &str) -> String {
    match s.trim().to_ascii_lowercase().as_str() {
        "hd" | "720p" => "auto:1280x720",
        "full-hd" | "full hd" | "fhd" | "1080p" => "auto:1920x1080",
        "2k" | "2k dci" => "auto:2048x1080",
        "qhd" | "1440p" => "auto:2560x1440",
        "4k" | "4k uhd" => "auto:3840x2160",
        "8k" | "8k uhd" => "auto:7680x4320",
        "classic" => "auto:1600x1200",
        "square" => "fit:1080x1080",
        "portrait" => "fit:1080x1350",
        "vertical" => "fit:1080x1920",
        _ => s,
    }
    .into()
}
fn answer(value: Value, error: bool) -> Value {
    json!({"content":[{"type":"text","text":value.to_string()}],"isError":error})
}
fn call(pdfium: &Result<Pdfium>, params: &Value, defs: &Value) -> Result<Value> {
    let name = params["name"].as_str().context("Missing tool name")?;
    let schema = defs
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == name)
        .context("Unknown tool")?;
    let args = &params["arguments"];
    for (key, v) in args.as_object().context("Expected tool arguments")? {
        let ty = &schema["inputSchema"]["properties"][key]["type"];
        let ok = match ty.as_str() {
            Some("string") => v.as_str().is_some_and(|s| !s.trim().is_empty()),
            Some("array") => v.as_array().is_some_and(|a| (1..=128).contains(&a.len())),
            Some("boolean") => v.is_boolean(),
            Some("integer") => v
                .as_u64()
                .is_some_and(|n| n > 0 && (key != "quality" || n <= 4)),
            _ => false,
        };
        ensure!(ok, "Invalid argument: {key}");
    }
    let mut req = args.clone();
    req["remove"] = json!(args["remove_background"] == true);
    if matches!(name, "inspect_pdf" | "preview_pdf") {
        validate_path(args["path"].as_str().context("Specify a PDF path")?, true)?;
        req["type"] = json!(if name == "inspect_pdf" {
            "inspect"
        } else {
            "preview"
        });
        req["page"] = json!(args["page"].as_u64().unwrap_or(1));
    } else {
        let files = args["files"]
            .as_array()
            .context("Specify files")?
            .iter()
            .map(|file| {
                let s = file.as_str().context("Specify a PDF path")?;
                validate_path(s, true)?;
                Ok(s)
            })
            .collect::<Result<Vec<_>>>()?;
        if name == "open_pdf2alpha" {
            let exe = env::current_exe()?;
            let base = exe
                .parent()
                .and_then(Path::parent)
                .context("Missing application folder")?;
            Command::new(base.join("PDF2Alpha.exe"))
                .current_dir(base)
                .args(files)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()?;
            return Ok(answer(json!({"opened":args["files"]}), false));
        }
        if let Some(out) = args["output"].as_str() {
            validate_path(out, false)?;
        }
        req["type"] = json!("export");
        req["size"] = json!(size(args["size"].as_str().unwrap_or("full-hd")));
        req["one"] = json!(args["one_folder"] == true);
        req["quality"] = json!(args["quality"].as_u64().unwrap_or(2));
    }
    let messages = RefCell::new(Vec::new());
    pdf2alpha::jobs::process(
        pdfium.as_ref().map_err(|e| anyhow::anyhow!("{e:#}"))?,
        req,
        &AtomicBool::new(false),
        &|m| {
            if m["type"] != "rendering" {
                messages.borrow_mut().push(m)
            }
        },
    );
    let mut messages = messages.into_inner();
    let mut last = messages.pop().context("No response from the engine")?;
    match last["type"].as_str() {
        Some("error") => bail!(
            "{}",
            last["message"].as_str().unwrap_or("Conversion failed")
        ),
        Some("done") => {
            let failed = !last["error"].is_null();
            let count = messages.iter().filter(|m| m["type"] == "saved").count();
            Ok(answer(
                json!({"saved":count,"results":messages,"error":last["error"]}),
                failed,
            ))
        }
        Some("preview") => {
            let data = last
                .as_object_mut()
                .unwrap()
                .remove("image")
                .context("Missing preview")?;
            last.as_object_mut().unwrap().remove("token");
            let mut r = answer(last, false);
            r["content"]
                .as_array_mut()
                .unwrap()
                .push(json!({"type":"image","data":data,"mimeType":"image/png"}));
            Ok(r)
        }
        _ => Ok(answer(last, false)),
    }
}
fn rpc_error(id: &Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}
fn dispatch(pdfium: &Result<Pdfium>, req: &Value, defs: &Value) -> Option<Value> {
    let id = &req["id"];
    if req["jsonrpc"] != "2.0"
        || !req["method"].is_string()
        || !(id.is_string() || id.is_number() || id.is_null())
    {
        return Some(rpc_error(&Value::Null, -32600, "Invalid request"));
    }
    req.get("id")?;
    let p = &req["params"];
    let info = json!({"name":"pdf2alpha","version":env!("CARGO_PKG_VERSION")});
    let method = req["method"].as_str()?;
    let version = p["_meta"]["io.modelcontextprotocol/protocolVersion"].as_str();
    let modern = version.is_some() || method == "server/discover";
    if let Some(v) = version
        && v != MODERN
    {
        let mut error = rpc_error(id, -32022, "Unsupported protocol version");
        error["error"]["data"] = json!({"supported":[MODERN],"requested":v});
        return Some(error);
    }
    let mut result = match method {
        "initialize" => {
            json!({"protocolVersion":p["protocolVersion"].as_str().filter(|v|LEGACY.contains(v)).unwrap_or(LEGACY[0]),
            "capabilities":{"tools":{}},"serverInfo":info})
        }
        "server/discover" => {
            json!({"supportedVersions":[MODERN],"capabilities":{"tools":{}},"_meta":{"io.modelcontextprotocol/serverInfo":info}})
        }
        "ping" => json!({}),
        "tools/list" => json!({"tools":defs}),
        "tools/call" => {
            if !defs
                .as_array()
                .unwrap()
                .iter()
                .any(|t| t["name"] == p["name"])
            {
                return Some(rpc_error(id, -32602, "Unknown tool"));
            }
            call(pdfium, p, defs)
                .unwrap_or_else(|e| answer(json!({"error":format!("{e:#}")}), true))
        }
        _ => return Some(rpc_error(id, -32601, "Method not found")),
    };
    if modern {
        result["resultType"] = json!("complete");
        if matches!(method, "server/discover" | "tools/list") {
            result["ttlMs"] = json!(3600000);
            result["cacheScope"] = json!("public");
        }
    }
    Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
}
fn main() -> Result<()> {
    if let Some(flag) = env::args().nth(1) {
        return connection::run(&flag);
    }
    let pdfium = pdf2alpha::load_pdfium();
    let definitions = tools();
    let mut output = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let response = match serde_json::from_str::<Value>(&line) {
            Ok(req) => dispatch(&pdfium, &req, &definitions),
            Err(_) => Some(rpc_error(&Value::Null, -32700, "Parse error")),
        };
        if let Some(resp) = response {
            serde_json::to_writer(&mut output, &resp)?;
            writeln!(output)?;
            output.flush()?;
        }
    }
    Ok(())
}
