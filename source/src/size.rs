use anyhow::{Result, bail, ensure};
use std::str::FromStr;

#[derive(Clone, Copy, Debug)]
pub enum Size {
    Dpi(u32),
    LongEdge(u32),
    Canvas(u32, u32),
    Fit { w: u32, h: u32, orient: bool },
}

#[derive(Debug, PartialEq)]
pub struct Layout {
    pub canvas: (u32, u32),
    pub page: (u32, u32),
    pub dpi: Option<u32>,
}

impl FromStr for Size {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let s = text.trim().to_ascii_lowercase();
        let number = |n: &str| n.trim().parse::<u32>().ok().filter(|n| *n > 0);
        if let Some(d) = s.strip_suffix("dpi").and_then(number) {
            return Ok(Self::Dpi(d));
        }
        let (box_size, orient) = if let Some(v) = s.strip_prefix("auto:") {
            (v, Some(true))
        } else if let Some(v) = s.strip_prefix("fit:") {
            (v, Some(false))
        } else {
            (s.as_str(), None)
        };
        if let Some((w, h)) = box_size.split_once('x')
            && let (Some(w), Some(h)) = (number(w), number(h))
        {
            return Ok(match orient {
                Some(orient) => Self::Fit { w, h, orient },
                None => Self::Canvas(w, h),
            });
        }
        if let Some(edge) = number(&s) {
            return Ok(Self::LongEdge(edge));
        }
        Err("Use a long edge (2048), DPI (300dpi), canvas (1920x1080), or bounds (fit:1920x1080 or auto:1920x1080)".into())
    }
}

impl Size {
    pub fn layout(self, width: f64, height: f64) -> Result<Layout> {
        ensure!(
            width.is_finite() && height.is_finite() && width > 0. && height > 0.,
            "The PDF page has invalid dimensions"
        );
        let scale = match self {
            Self::Dpi(d) => d as f64 / 72.,
            Self::LongEdge(n) => n as f64 / width.max(height),
            Self::Canvas(w, h) => (w as f64 / width).min(h as f64 / height),
            Self::Fit { w, h, orient } => {
                // Pick the bounds independently for each page. Never rotate the artwork.
                let swap = orient && ((width < height && w > h) || (width > height && w < h));
                let (w, h) = if swap { (h, w) } else { (w, h) };
                (w as f64 / width).min(h as f64 / height)
            }
        };
        let page = (
            (width * scale).round().max(1.) as u32,
            (height * scale).round().max(1.) as u32,
        );
        let canvas = match self {
            Self::Canvas(w, h) => (w, h),
            _ => page,
        };
        if canvas.0.max(canvas.1) > 32768 || u64::from(canvas.0) * u64::from(canvas.1) > 150_000_000
        {
            bail!(
                "Requested image is {}x{}. Choose a smaller --size (up to 32768 per side and 150 megapixels)",
                canvas.0,
                canvas.1
            );
        }
        let dpi = if let Self::Dpi(d) = self {
            Some(d)
        } else {
            None
        };
        Ok(Layout { canvas, page, dpi })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dimensions() {
        let layout = |s: &str| s.parse::<Size>().unwrap().layout(360., 720.).unwrap();
        assert_eq!(layout("2048").canvas, (1024, 2048));
        assert_eq!(layout("300 DPI").page, (1500, 3000));
        assert_eq!(
            layout("1920X1080"),
            Layout {
                canvas: (1920, 1080),
                page: (540, 1080),
                dpi: None
            }
        );
        assert_eq!(layout("1").page, (1, 1));
    }
    #[test]
    fn proportional_presets() {
        let fit = |spec: &str, w, h| {
            let l = spec.parse::<Size>().unwrap().layout(w, h).unwrap();
            assert_eq!(l.page, l.canvas);
            l.canvas
        };
        assert_eq!(fit("auto:1920x1080", 400., 300.), (1440, 1080));
        assert_eq!(fit("auto:1920x1080", 300., 400.), (1080, 1440));
        assert_eq!(fit("fit:1920x1080", 300., 400.), (810, 1080));
        assert_eq!(fit("auto:3840x2160", 720., 405.), (3840, 2160));
        assert_eq!(fit("auto:3840x2160", 405., 720.), (2160, 3840));
        assert_eq!(fit("auto:3840x2160", 700., 700.), (2160, 2160));
        assert_eq!(fit("auto:3840x2160", 690., 470.), (3171, 2160));
        assert_eq!(fit("fit:512x512", 900., 1.), (512, 1));
    }
    #[test]
    fn validate() {
        for s in [
            "",
            "0",
            "0x90",
            "one",
            "120x",
            "-1dpi",
            "1x2x3",
            "fit:0x10",
            "fit:10",
            "auto:2dpi",
            "auto:1x-3",
        ] {
            assert!(s.parse::<Size>().is_err());
        }
        assert!(Size::LongEdge(50000).layout(70., 200.).is_err());
        assert!(Size::Dpi(144).layout(0., 200.).is_err());
        assert!(Size::Canvas(16000, 16000).layout(100., 100.).is_err());
    }
}
