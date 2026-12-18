use crate::size::Layout;
use anyhow::{Result, ensure};
use pdfium_render::prelude::*;
use std::io::Write;

// Only consider the bottom-most object. An opt-in page fill removal must
// leave white foreground artwork and all embedded image pixels intact.
pub fn hide_page_fill(page: &PdfPage<'_>) -> Result<bool> {
    if page.objects().is_empty() {
        return Ok(false);
    }
    let mut first = page.objects().first()?;
    let Some(path) = first.as_path_object() else {
        return Ok(false);
    };
    if path.is_stroked()?
        || path.fill_mode()? == PdfPathFillMode::None
        || first.has_transparency()
        || first.get_clip_path().is_some_and(|clip| !clip.is_empty())
    {
        return Ok(false);
    }
    let segments = path.segments().transform(first.matrix()?);
    if !(4..=5).contains(&segments.len()) {
        return Ok(false);
    }
    let mut points = Vec::new();
    for i in 0..segments.len() {
        let segment = segments.get(i)?;
        let expected = if i == 0 {
            PdfPathSegmentType::MoveTo
        } else {
            PdfPathSegmentType::LineTo
        };
        if segment.segment_type() != expected {
            return Ok(false);
        }
        let (x, y) = segment.point();
        points.push((x.value, y.value));
    }
    if points.len() == 5 && points[4] != points[0] {
        return Ok(false);
    }
    // Match four corners in sequence, in either winding and starting corner.
    let [(a, b), (c, d), (e, f), (g, h)] = [points[0], points[1], points[2], points[3]];
    let rect = (a == c && d == f && e == g && h == b) || (b == d && c == e && f == h && g == a);
    let bounds = page.boundaries().bounding()?.bounds;
    let tol = 0.01;
    if rect
        && a.min(e) <= bounds.left().value + tol
        && a.max(e) >= bounds.right().value - tol
        && b.min(f) <= bounds.bottom().value + tol
        && b.max(f) >= bounds.top().value - tol
    {
        first.set_inactive()?;
        return Ok(true);
    }
    Ok(false)
}

// A PDF may mix transparent images, paths and text. Filter *after* compositing.
// Weight RGB by coverage so invisible samples cannot tint an edge.
fn reduce(rows: &[u8], dest: &mut [u8], q: usize) {
    if q == 1 {
        dest.copy_from_slice(rows);
        return;
    }
    let stride = dest.len() * q;
    let samples = (q * q) as u32;
    for (x, out) in dest.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let mut color = [0_u32; 3];
        let mut alpha = 0_u32;
        for row in rows.chunks_exact(stride) {
            for pixel in row[x * q * 4..][..q * 4].as_chunks::<4>().0 {
                let a = u32::from(pixel[3]);
                alpha += a;
                for c in 0..3 {
                    color[c] += u32::from(pixel[c]) * a;
                }
            }
        }
        out[3] = ((alpha + samples / 2) / samples) as u8;
        for c in 0..3 {
            out[c] = if out[3] == 0 {
                0
            } else {
                ((color[c] + alpha / 2) / alpha) as u8
            };
        }
    }
}

pub fn write_png(
    page: &PdfPage<'_>,
    layout: &Layout,
    q: u32,
    dest: impl Write,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<()> {
    let (cw, ch) = layout.canvas;
    let (w, h) = layout.page;
    let mut encoder = png::Encoder::new(dest, cw, ch);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    if let Some(dpi) = layout.dpi {
        let ppm = (dpi as f64 / 0.0254).round() as u32;
        encoder.set_pixel_dims(Some(png::PixelDimensions {
            xppu: ppm,
            yppu: ppm,
            unit: png::Unit::Meter,
        }));
    }
    let mut writer = encoder.write_header()?;
    let mut stream = writer.stream_writer_with_size(64 * 1024)?;
    let mut row = vec![0; cw as usize * 4];
    let left = ((cw - w) / 2) as usize * 4;
    let top = (ch - h) / 2;
    for _ in 0..top {
        stream.write_all(&row)?;
    }

    // Keep large exports bounded. The same page-to-pixel transform is used in
    // every strip, with an integral vertical offset in the supersampled grid.
    let config = |y: u32| {
        PdfRenderConfig::new()
            .set_origin(0, -((y * q) as i32))
            .set_fixed_size((w * q) as i32, (h * q) as i32)
            .set_clear_color(PdfColor::new(0, 0, 0, 0))
            .set_reverse_byte_order(false)
            .limit_render_image_cache_size(true)
    };
    let strip_height = (8_000_000 / (w * q * q)).max(1);
    for y in (0..h).step_by(strip_height as usize) {
        ensure!(
            !cancel.is_some_and(|c| c.load(std::sync::atomic::Ordering::Relaxed)),
            "Export stopped"
        );
        let lines = strip_height.min(h - y);
        let mut bitmap =
            PdfBitmap::empty((w * q) as i32, (lines * q) as i32, PdfBitmapFormat::BGRA)?;
        page.render_into_bitmap_with_config(&mut bitmap, &config(y))?;
        let bytes = bitmap.as_rgba_bytes();
        let block = (w * q * q * 4) as usize;
        ensure!(
            bytes.len() == block * lines as usize,
            "Unexpected PDFium bitmap size"
        );
        drop(bitmap);
        for rows in bytes.chunks_exact(block) {
            reduce(rows, &mut row[left..left + (w * 4) as usize], q as usize);
            stream.write_all(&row)?;
        }
    }
    row.fill(0);
    for _ in top + h..ch {
        stream.write_all(&row)?;
    }
    stream.finish()?;
    writer.finish()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hidden_color_never_bleeds_into_edges() {
        let mut out = [0; 4];
        reduce(
            &[255, 0, 0, 255, 0, 255, 0, 0, 0, 0, 255, 0, 0, 0, 0, 0],
            &mut out,
            2,
        );
        assert_eq!(out, [255, 0, 0, 64]);
    }
    #[test]
    fn preserves_translucency_and_clears_empty_pixels() {
        let mut out = [42; 8];
        let rows = [180, 60, 100, 128, 180, 60, 100, 128, 0, 0, 0, 0, 0, 0, 0, 0].repeat(2);
        reduce(&rows, &mut out, 2);
        assert_eq!(out, [180, 60, 100, 128, 0, 0, 0, 0]);
    }
}
