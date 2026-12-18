<p align="center"><img src="docs/images/logo.svg" alt="" width="64" height="64"></p>
<h1 align="center">PDF2Alpha</h1>
<p align="center">Turn PDF pages into transparent PNGs. Preview the edges, set the resolution and export an entire batch on Windows.</p>

<p align="center">
  <strong><a href="https://github.com/mostafaelgebaly/PDF2Alpha/releases/download/v2.1.0/PDF2Alpha-2.1-Setup-x64.exe">Download for Windows x64</a></strong>
  &nbsp; · &nbsp;
  <a href="https://github.com/mostafaelgebaly/PDF2Alpha/releases/download/v2.1.0/PDF2Alpha-2.1-Portable-x64.zip">Portable ZIP</a>
  &nbsp; · &nbsp;
  <a href="https://github.com/mostafaelgebaly/PDF2Alpha/releases/latest">Release notes</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/Dark.png">
    <img src="docs/images/Workspace.png" alt="PDF2Alpha showing a Mount Fuji print on a transparent background with resolution, quality and page controls" width="970">
  </picture>
</p>

## Your first export

1. **Open a PDF.** Drag one or more documents into the app, or choose **Try a sample PDF**.
2. **Choose a size.** Pick from 17 screen and print presets, including Full HD, 4K, 8K and 300 DPI. The preview shows the actual dimensions for the selected page.
3. **Check transparency.** Switch the preview between a checkerboard, white and dark backgrounds. If the PDF paints a solid page background, try **Remove solid page fill**.
4. **Export PNGs.** Choose all pages or a range such as `1,3-5`. Save each document separately or use one folder with names like `Plan_01.png`. The app keeps existing images intact.

## How page proportions work

For a landscape 4∶3 page with Full HD selected, both modes preserve the entire page.

| Mode | PNG dimensions | What you get |
| --- | --- | --- |
| **Fit to page** | 1440 × 1080 px | A tight image with the page's original proportions |
| **Exact size** | 1920 × 1080 px | The same image with 240 transparent pixels on each side |

With **Exact size**, the preview highlights the margins and offers a one-click switch to the closest proportional dimensions. Each page in a mixed batch gets its own calculation.

## Use with Codex

The desktop app works independently. To add the optional MCP tools, select **Connect to Codex (MCP)** during setup or use **Connect PDF2Alpha to Codex** in the Windows Start menu. Restart Codex and start a new conversation.

> Use PDF2Alpha to preview page 1 of `C:\Art\Plan.pdf`, then export pages 1–3 at 4K, quality 3. Keep the original proportions and save everything in one folder.

| Tool | Action |
| --- | --- |
| `inspect_pdf` | Read the page count, file size and first-page dimensions |
| `preview_pdf` | Return a PNG preview of one page to your client |
| `export_png` | Convert one or more PDFs and report the saved files and pixel sizes |
| `open_pdf2alpha` | Open the selected PDFs in the desktop workspace |

For other local MCP clients, use the full path to `engine\pdf2alpha-mcp.exe` as the stdio command with no arguments. The [user guide](docs/guide.md) covers portable setup, command-line examples and disconnection.

**Privacy.** The desktop converter renders locally. An AI client can receive document paths, metadata and requested page previews and may forward them to its provider. Connect only clients you trust.

## Installation

- Windows 10 or 11 x64. Setup downloads Microsoft WebView2 if it is missing.
- For the portable edition, extract the entire ZIP and run `PDF2Alpha.exe`. Keep the `engine` folder beside the app.
- This release is unsigned. Windows may show an unknown-publisher warning. Compare your download with the [SHA-256 checksums](https://github.com/mostafaelgebaly/PDF2Alpha/releases/download/v2.1.0/SHA256SUMS.txt).

[Full guide](docs/guide.md) · [Third-party notices](licenses/) · [Report an issue](https://github.com/mostafaelgebaly/PDF2Alpha/issues)


[Build from source](BUILD.md)
