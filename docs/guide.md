# PDF2Alpha 2.1

Convert one or more PDFs into transparent, lossless PNGs on Windows x64. Your PDFs stay on your computer. Each page is rendered as a single image with its text, vectors and embedded pictures in place.

## First export

1. If you received a ZIP, extract it. Double-click **PDF2Alpha.exe** in the main folder. Keep the **engine** folder with the app.
2. Drop PDFs into the window, or use **Browse files** and hold Ctrl or Shift to select several. For a quick tour, choose **Try a sample PDF**, go to page 2 and switch on **Remove solid page fill**.
3. Select a file to inspect its pages. The numbers below the preview show the output dimensions. Checkered, white and dark backgrounds help you inspect transparency. These preview colors stay out of the exported PNG.
4. Choose your size, quality and pages. A custom range such as `1,3-5` applies to all files. If a document is too short, correct the range or remove that document. **All pages** works for PDFs of different lengths.
5. Select **Export PNGs**. The app creates a folder for each PDF, such as `Drawing-png`, beside the original. Use **Change** to choose a different parent folder. Exporting the sample prompts for a destination.
6. To put everything together, enable **Save all PNGs in one folder**. Page 3 of `Floor Plan.pdf` becomes `Floor Plan_03.png`. The app preserves the original page number. If a name is already in use, the app adds a number such as `Floor Plan (2)_03.png`.

Use **Cancel** to stop an export. Pages already saved remain available. The result window lets you open the destination folders. Removing a PDF from the list has no effect on the source file.

## Choosing a resolution

Open **Resolution** to select one of 17 presets or enter a custom size.

- **Screen** includes HD, Full HD, 2K DCI, QHD, 4K UHD, 8K UHD, Classic 4:3, Square, Portrait and Vertical.
- **Print** offers 72, 96, 144, 150, 300, 600 and 1200 DPI. The PDF page’s physical size determines the pixel dimensions.
- **Custom** accepts a width and height, the length of the longer edge in pixels, or your own DPI. Select **Apply** to use the values.

**Fit to page** gives you the largest proportional PNG within the selected bounds, rounded to whole pixels. The HD through 8K and Classic presets automatically swap the bounds for portrait pages. Square, Portrait, Vertical and custom bounds stay in the orientation shown. The converter calculates each page separately and keeps the artwork upright.

**Exact size** always uses the selected dimensions. When the page has a different aspect ratio, the preview outlines the page and shows how much transparent space surrounds it. Choose **Fit to …** below the preview to accept the suggested size. The setting applies across the batch, with each page getting its own best fit.

For example, a landscape 4:3 page fits Full HD at **1440 × 1080 px**. Exact size centers the same page in a **1920 × 1080 px** PNG with 240 transparent pixels on either side. Both choices preserve the whole page without cropping or stretching.

The desktop app starts with Full HD and Fit to page on a fresh setup. Existing 2.0 preferences carry over, including exact canvas sizes. **Reset** restores the desktop defaults.

## Working in the preview

The preview uses a reduced rendering for speed. Zoom in with **+** and drag to pan. To judge the final edge quality at full size, open an exported PNG.

| Shortcut | Action |
| --- | --- |
| Ctrl + O | Add files |
| Left / Right arrow | Previous or next page |
| F | Expand or restore the preview |
| 0 | Fit the page |
| Ctrl + Enter | Start exporting |
| F1 | Open help |
| Esc | Close help or leave expanded preview |

The app remembers your theme, image size and quality in `%LOCALAPPDATA%\PDF2Alpha\preferences.json`. It starts each session with an empty queue unless you open it with PDF paths. The **Reset** button restores the export defaults without removing files.

## Command-line settings

| Control | Example | Result |
| --- | --- | --- |
| Size | `2048` | The long edge is 2048 pixels. The other edge follows the page proportions. |
| Size | `auto:1920x1080` | Fit without padding and follow the orientation of each page. |
| Size | `fit:1920x1080` | Fit without padding inside the bounds as entered. |
| Size | `1920x1080` | The page fits inside this exact canvas, centered with transparent padding. |
| Size | `300dpi` | Output dimensions follow the physical page size. The PNG includes resolution metadata. The command-line default is `144dpi`. |
| Quality | `1`, `2`, `3`, `4` | Fast, balanced (default), high or finest. Higher levels smooth fine edges by rendering at a larger size and averaging samples with their opacity. |
| Pages | `all` or `1,3-5` | Export every page or just pages 1, 3, 4 and 5. Page numbers start at 1. |

PNG encoding is always lossless. Quality 3 samples a 3 × 3 grid for each final pixel. Higher settings take longer. Increase the pixel dimensions when you want more output pixels. A low-resolution embedded image still has its original level of detail.

## Transparency

The converter renders vectors, text and embedded images together on a clear canvas. Empty areas stay transparent. Explicitly drawn white shapes and the opacity of embedded PNGs are preserved. Some viewers display transparency as white or black.

Select **Remove solid page fill** if a PDF contains a painted page background. This optional setting hides an opaque, unbordered, unclipped rectangular fill covering the page when it is the first drawing object. It leaves photos, scans, complex backgrounds and fills inside grouped objects alone.

## PowerShell and automation

Use the command-line executable inside the engine folder for scripts. Run these examples from the main PDF2Alpha folder and replace the sample paths with your own.

```powershell
.\engine\pdf2alpha.exe "C:\Art\drawing.pdf" --size auto:3840x2160 --quality 3 --one-folder -o ".\4K"
.\engine\pdf2alpha.exe "C:\Art\drawing.pdf" --size 2048 --quality 3
.\engine\pdf2alpha.exe "C:\Art\drawing.pdf" "C:\Art\cover.pdf" -s 2048 -q 3 -o ".\images" --json
.\engine\pdf2alpha.exe "Floor Plan.pdf" "Notes.pdf" --one-folder -o ".\All PNGs" --size 2048 --quality 3
.\engine\pdf2alpha.exe "C:\Art\drawing.pdf" -s 1920x1080 -q 4 -p "1,3-5" -o ".\slides" --json
.\engine\pdf2alpha.exe "C:\Art\drawing.pdf" -s 300dpi --remove-background -o ".\print"
.\engine\pdf2alpha.exe --help
```

- Use `--one-folder` to save `<PDF name>_01.png`, `<PDF name>_02.png` and so on directly in the `--output` folder. Without `--output`, this mode uses a folder named `PNGs` beside the first input PDF.
- By default, the command line saves `page-001.png`, `page-002.png` and so on. For a single PDF, `--output` specifies the exact destination. For a batch in the default mode, it specifies the parent of the individual `<name>-png` folders.
- Existing files are protected unless you supply `--overwrite`. Duplicate PDF names within a batch get numbered suffixes in both modes, even with `--overwrite`.
- With `--json`, each saved page produces one JSON line containing `input`, `page`, `path`, `width`, `height`, `quality` and `background_removed`. Errors go to standard error. Exit status 0 means every export succeeded. If one fails, completed PNGs remain available and the converter tries the remaining PDFs.
- Use an unlocked PDF. Each PNG can be up to 32,768 pixels per side and 150 million pixels total.
## Optional AI connection

Select **Connect to Codex (MCP)** during setup or use the **Connect PDF2Alpha to Codex** shortcut in Start. Restart Codex and open a new conversation. Your AI client can receive file paths, document details and requested page previews and may forward them to its provider.

To disconnect, choose **Disconnect PDF2Alpha from Codex** in Start and restart Codex.

### Portable ZIP

Extract the entire folder to a permanent location. Open PowerShell in the folder containing `PDF2Alpha.exe` and run the following command to connect.

```powershell
.\engine\pdf2alpha-mcp.exe --connect-ui
```

Restart Codex. To remove the connection before moving or deleting the folder, run the following command and restart Codex again.

```powershell
.\engine\pdf2alpha-mcp.exe --disconnect-ui
```

### Other MCP clients

The stdio server is `engine\pdf2alpha-mcp.exe`. Use its full path as the command with no arguments. For a JSON configuration example, run `.\engine\pdf2alpha-mcp.exe --client-config` in the app folder. Merge only the `pdf2alpha` entry into the client configuration.

Tools accept absolute paths on a Windows drive. The server never replaces existing PNGs.

* inspect_pdf takes path and returns the page count, byte size and first-page dimensions in points.
* preview_pdf takes path, page (default 1) and remove_background (default false). It returns an in-memory PNG preview to the client.
* export_png takes files (an array), output (optional existing directory), one_folder (false), pages (all), quality (2), remove_background (false) and size (full-hd). Use a screen preset such as 4k or any size syntax in the table. It reports saved paths and pixel dimensions for each page, including partial successes.
* open_pdf2alpha takes files and opens the desktop workspace with these PDFs.

Only the explicit connection commands manage Codex settings. They use CODEX_HOME when set, or .codex inside your user profile. They leave an existing custom PDF2Alpha server untouched. If you have changed the managed section, review it in your client before manual removal.

## Requirements

Use Windows 10 or 11 x64. The desktop app requires Microsoft Edge WebView2 Runtime. The command line and MCP server use PDFium directly. The installer downloads WebView2 from Microsoft only if it is missing. No Python, Rust or AI account is required for the desktop converter.

The Windows build includes PDFium 159.0.8149.0 from the `pypdfium2` 5.15.2 win_amd64 package. Python is unnecessary at runtime. The bundled library SHA-256 is `42d87f68957d745ce9377dfb1d8d63691e19082a7ec29ff421d22779d3142b29`. Third-party notices are in the licenses folder.


