//! Explicit opt-in only. Never called by an MCP request.
use anyhow::{Context, Result, bail, ensure};
use serde_json::json;
use std::{
    env, fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{HSTRING, w};

const START: &str = "# BEGIN PDF2Alpha managed connection";
fn block(exe: &Path) -> Result<String> {
    Ok(format!(
        "\n{START}\n[mcp_servers.pdf2alpha]\ncommand = {}\ndefault_tools_approval_mode = \"prompt\"\ntool_timeout_sec = 600\n# END PDF2Alpha managed connection\n",
        serde_json::to_string(exe)?
    ))
}
fn parse(s: &str) -> Result<toml::Table> {
    s.trim_start_matches('\u{feff}')
        .parse::<toml::Table>()
        .map_err(|_| {
            anyhow::anyhow!("Cannot safely edit this TOML file. Check your Codex settings.")
        })
}
fn edit(old: &str, exe: &Path, connect: bool) -> Result<Option<String>> {
    if !connect && !old.contains(START) {
        return Ok(None);
    }
    let orig = parse(old)?;
    let entry = orig.get("mcp_servers").and_then(|t| t.get("pdf2alpha"));
    let owned = block(exe)?;
    let updated = if old.contains(START) {
        let exact=[owned.clone(),owned.replace('\n',"\r\n")].into_iter().find(|b|old.contains(b))
            .context("The managed entry was edited or belongs to another copy. Review it manually in Codex settings.")?;
        let expected = parse(&owned)?;
        ensure!(
            entry == expected.get("mcp_servers").and_then(|t| t.get("pdf2alpha")),
            "The connection has been edited. Leave your custom settings intact and review this entry in Codex."
        );
        if connect {
            return Ok(None);
        }
        let (before, after) = old.split_once(&exact).unwrap();
        let line_break = if !before.is_empty()
            && !before.ends_with('\n')
            && !after.is_empty()
            && !after.starts_with(['\n', '\r'])
        {
            "\n"
        } else {
            ""
        };
        format!("{before}{line_break}{after}")
    } else {
        ensure!(
            entry.is_none(),
            "A PDF2Alpha server already exists in Codex. Review that connection first."
        );
        let suffix = if old.contains("\r\n") {
            owned.replace('\n', "\r\n")
        } else {
            owned
        };
        format!("{old}{suffix}")
    };
    let checked = parse(&updated)?;
    let (small, mut large) = if connect {
        (orig, checked)
    } else {
        (checked, orig)
    };
    let table = large
        .get_mut("mcp_servers")
        .and_then(toml::Value::as_table_mut)
        .context("Missing MCP configuration")?;
    ensure!(
        table.remove("pdf2alpha").is_some(),
        "Connection entry missing"
    );
    if table.is_empty() && !small.contains_key("mcp_servers") {
        large.remove("mcp_servers");
    }
    ensure!(
        large == small,
        "Edit would affect other Codex settings. Please check your config manually."
    );
    Ok(Some(updated))
}
fn home() -> Result<PathBuf> {
    let dir = env::var_os("CODEX_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join(".codex")))
        .context("Missing user profile")?;
    ensure!(dir.is_absolute(), "Codex home must be an absolute path");
    Ok(dir)
}
fn change(dir: &Path, exe: &Path, connect: bool) -> Result<()> {
    let path = dir.join("config.toml");
    ensure!(
        !path.is_symlink(),
        "Please manage symlinked settings in Codex directly."
    );
    let old = match fs::read_to_string(&path) {
        Ok(s) => Some(s),
        Err(e) if e.kind() == ErrorKind::NotFound => None,
        Err(e) => return Err(e.into()),
    };
    let Some(updated) = edit(old.as_deref().unwrap_or(""), exe, connect)? else {
        return Ok(());
    };
    fs::create_dir_all(dir)?;
    let mut tmp = NamedTempFile::new_in(dir)?;
    tmp.write_all(updated.as_bytes())?;
    tmp.as_file().sync_all()?;
    if let Some(original) = old {
        ensure!(
            fs::read_to_string(&path)? == original,
            "Codex settings changed while saving. Try again."
        );
        tmp.persist(&path)?;
    } else {
        tmp.persist_noclobber(&path)?;
    }
    Ok(())
}
fn client(exe: &Path) -> Result<String> {
    Ok(serde_json::to_string_pretty(
        &json!({"mcpServers":{"pdf2alpha":{"command":exe,"args":[]}}}),
    )?)
}
fn configure(exe: &Path, connect: bool) -> Result<()> {
    let marker = exe.with_file_name("pdf2alpha-codex.linked");
    let dir = home()?;
    change(&dir, exe, connect)?;
    // Only the installed copy uses this flag. Never store a profile path or settings.
    if exe
        .parent()
        .and_then(Path::parent)
        .is_some_and(|root| root.join("Uninstall.exe").is_file())
    {
        if connect {
            let _ = fs::File::create_new(&marker);
        } else if marker.metadata().is_ok_and(|m| m.len() == 0) {
            let _ = fs::remove_file(marker);
        }
    }
    Ok(())
}
pub fn run(flag: &str) -> Result<()> {
    let exe = env::current_exe()?;
    match flag {
        "--version" => println!("pdf2alpha-mcp {}", env!("CARGO_PKG_VERSION")),
        "--client-config" => println!("{}", client(&exe)?),
        "--connect" | "--disconnect" => configure(&exe, flag == "--connect")?,
        "--connect-ui" | "--disconnect-ui" => {
            let connect = flag == "--connect-ui";
            let confirm = if connect {
                "Connect PDF2Alpha to Codex for your account?\n\nThis adds a local MCP server to your Codex configuration. Tools can open PDFs, inspect pages and save PNGs. Your AI client can receive file paths and page previews."
            } else {
                "Remove the PDF2Alpha connection added by this app from your Codex settings?"
            };
            unsafe {
                if MessageBoxW(
                    None,
                    &HSTRING::from(confirm),
                    w!("PDF2Alpha  |  Codex"),
                    MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
                ) != IDYES
                {
                    return Ok(());
                }
                let action = configure(&exe, connect);
                let (message,icon)=match action{
                    Ok(())=>(if connect{"Connected. Restart Codex and open a new conversation."}else{"No connection managed by this copy remains. Restart Codex to refresh your tools."}.to_string(),MB_ICONINFORMATION),
                    Err(e)=>(format!("Could not update your connection.\n\n{e:#}"),MB_ICONERROR)
                };
                MessageBoxW(
                    None,
                    &HSTRING::from(message),
                    w!("PDF2Alpha  |  Codex"),
                    MB_OK | icon,
                );
            }
        }
        _ => bail!(
            "Use no arguments for MCP over stdio, --version, --client-config, --connect or --disconnect."
        ),
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let exe = Path::new(r"C:\Apps\ألفا 画像\engine\pdf2alpha-mcp.exe");
        for old in [
            "",
            "# custom settings",
            "\u{feff}a=6\r\n[mcp_servers.other]\r\ncommand=\"test\"\r\n",
            "[mcp_servers]\n",
            "[other]\nflag=true\n",
        ] {
            let added = edit(old, exe, true).unwrap().unwrap();
            assert!(edit(&added, exe, true).unwrap().is_none());
            assert_eq!(edit(&added, exe, false).unwrap().unwrap(), old);
            assert!(edit(old, exe, false).unwrap().is_none());
            assert!(edit(&added.replace("600", "601"), exe, false).is_err());
            assert!(edit(&(added.clone() + "custom=true\n"), exe, false).is_err());
            assert_eq!(
                edit(&(added + "\n[unrelated]\nx=2\n"), exe, false)
                    .unwrap()
                    .unwrap(),
                format!("{old}\n[unrelated]\nx=2\n")
            );
        }
    }
    #[test]
    fn keep_custom_servers() {
        let exe = Path::new(r"C:\test.exe");
        for old in [
            "[mcp_servers.'pdf2alpha']\ncommand='other'\n",
            "mcp_servers.pdf2alpha.command='other'",
        ] {
            assert!(edit(old, exe, true).is_err());
            assert!(edit(old, exe, false).unwrap().is_none());
        }
        assert!(edit("bad [", exe, true).is_err());
    }
}
