# PDF2Alpha 2.1 for Windows x64

The release includes a native WebView2 desktop app, a command-line converter and a local stdio MCP server. Both distribution formats use the same files. Each recipient can decide whether to add a Codex connection. The server starts on demand and has no network listener.

## Build

Use Windows x64, stable Rust with the x86_64-pc-windows-msvc toolchain, the Visual Studio C++ linker, Windows SDK, Python 3.11 or newer, and NSIS 3.12. This archive contains the sample, PDFium DLL and notices used by the renderer tests. The wizard bitmaps are already rendered. To change them, use the supplied vector assets and run source/setup/banners.py with Pillow and resvg_py.

Run these PowerShell commands from the folder containing this document.

```powershell
$root = (Get-Location).Path
$env:CARGO_TARGET_DIR = Join-Path $root 'target'
$env:CARGO_HOME = Join-Path $root 'cargo'
$env:CARGO_ENCODED_RUSTFLAGS = ("--remap-path-prefix="+$env:USERPROFILE+"=profile"+[char]31+"--remap-path-prefix="+$root+"=pdf2alpha"+[char]31+"-Ctarget-feature=+crt-static")
Push-Location source
cargo test --locked --release
cargo build --locked --release --bins
Pop-Location
python .\source\setup\stage.py
```

The staging script checks PDFium, copies a fixed set of program files, prepares the guide, generates the installer file list and writes the portable ZIP. Keep the stage folder dedicated to this build. Do not add unrelated files. The Rust binaries statically link the MSVC runtime.

## Package the installer

Download the [Evergreen Bootstrapper from Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/) to tools/MicrosoftEdgeWebview2Setup.exe. Use the official signed bootstrapper. Make sure the NSIS Bin folder is on your build PATH. Run the following from the same project root.

```powershell
$signature = Get-AuthenticodeSignature .\tools\MicrosoftEdgeWebview2Setup.exe
if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notlike 'CN=Microsoft Corporation,*') { throw 'Check WebView2 bootstrapper signature' }
makensis.exe /INPUTCHARSET UTF8 .\source\setup\installer.nsi
```

Setup installs for the current Windows user. The app and MCP executable are unsigned in this build. For a signed release, sign the application binaries with your publisher certificate before staging. Sign the final setup executable before calculating any public checksums.

## Validate without installing

Use 7-Zip to extract the setup EXE into an empty test directory. The smoke test uses a temporary Codex home inside the current folder. Install the test-only Python packages Pillow and mcp 1.x in a virtual environment, then run the following commands.

```powershell
7z.exe x .\PDF2Alpha-2.1-Setup-x64.exe -overify
python .\source\setup\smoke.py .\verify
python .\source\setup\smoke.py .\stage
```

The tests use the bundled PDFs. They exercise MCP initialization, discovery, preview, PNG conversion, safe naming, configuration round trips, existing server protection and command-line conversion. They do not run the wizard or open the interactive desktop tool. Test the installation and removal flow on a clean Windows VM before a public rollout.

For recipient instructions see Quick start.html in either distribution. Codex configuration follows the [Codex MCP documentation](https://developers.openai.com/codex/mcp/). The installer checks the [Microsoft WebView2 runtime registration](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution) and starts the bundled bootstrapper only when needed.

