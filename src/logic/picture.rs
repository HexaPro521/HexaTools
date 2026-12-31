//! Changes the size and kind of pictures.

use image::{DynamicImage, ImageDecoder, ImageFormat};
use std::io::Cursor;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Png, Jpeg, WebP, Ico, Bmp,
}
pub const KINDS: [(Kind, &str, &str); 5] = [(Kind::Jpeg, "JPEG", "jpg"), (Kind::Png, "PNG", "png"), (Kind::WebP, "WebP (lossless)", "webp"), (Kind::Ico, "Icon (ICO)", "ico"), (Kind::Bmp, "BMP", "bmp")];

/// Opens a picture the right way up, as cameras mean it.
pub fn open(b: &[u8]) -> Result<DynamicImage, String> {
    let wrong = |_| "This is not a picture that HexaTools can read".to_string();
    let r = image::ImageReader::new(Cursor::new(b)).with_guessed_format().map_err(|_| "This is not a picture".to_string())?;
    let mut d = r.into_decoder().map_err(wrong)?;
    let turn = d.orientation().ok();
    let mut img = DynamicImage::from_decoder(d).map_err(wrong)?;
    if let Some(t) = turn {
        img.apply_orientation(t);
    }
    Ok(img)
}

/// A new file without place, camera and other hidden notes: only the picture itself is written.
pub fn save(img: &DynamicImage, (w, h): (u32, u32), kind: Kind, quality: u8) -> Result<Vec<u8>, String> {
    let (w, h) = (w.clamp(1, 20_000), h.clamp(1, 20_000));
    let img = if (w, h) == (img.width(), img.height()) { img.clone() } else { img.resize_exact(w, h, image::imageops::FilterType::Lanczos3) };
    let mut out = vec![];
    let bad = |e: image::ImageError| format!("The picture cannot be written ({e})");
    let to = Cursor::new(&mut out);
    match kind {
        Kind::Jpeg => {
            // JPEG has no see-through parts: they become white.
            let mut flat = image::RgbImage::new(w, h);
            for (p, q) in flat.pixels_mut().zip(img.to_rgba8().pixels()) {
                *p = image::Rgb(std::array::from_fn(|i| ((q[i] as u32 * q[3] as u32 + 255 * (255 - q[3] as u32)) / 255) as u8));
            }
            image::codecs::jpeg::JpegEncoder::new_with_quality(to, quality.clamp(1, 100)).encode_image(&flat).map_err(bad)?;
        }
        Kind::Png => img.to_rgba8().write_to(&mut { to }, ImageFormat::Png).map_err(bad)?,
        Kind::WebP => img.to_rgba8().write_to(&mut { to }, ImageFormat::WebP).map_err(bad)?,
        Kind::Bmp => img.to_rgb8().write_to(&mut { to }, ImageFormat::Bmp).map_err(bad)?,
        Kind::Ico => {
            // All sizes that Windows uses, each square.
            let side = img.width().max(img.height());
            let mut sq = image::RgbaImage::new(side, side);
            image::imageops::overlay(&mut sq, &img.to_rgba8(), ((side - img.width()) / 2) as i64, ((side - img.height()) / 2) as i64);
            let frames = [256u32, 128, 64, 48, 32, 16].iter().map(|s| {
                let i = image::imageops::resize(&sq, *s, *s, image::imageops::FilterType::Lanczos3);
                image::codecs::ico::IcoFrame::as_png(&i, *s, *s, image::ExtendedColorType::Rgba8)
            }).collect::<Result<Vec<_>, _>>().map_err(bad)?;
            image::codecs::ico::IcoEncoder::new(to).encode_images(&frames).map_err(bad)?;
        }
    }
    Ok(out)
}

pub fn size(bytes: u64) -> String {
    match bytes {
        0..1000 => format!("{bytes} bytes"),
        1000..1_000_000 => format!("{:.1} kB", bytes as f64 / 1e3),
        1_000_000..1_000_000_000 => format!("{:.1} MB", bytes as f64 / 1e6),
        _ => format!("{:.2} GB", bytes as f64 / 1e9),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kinds_and_sizes() {
        let img = DynamicImage::ImageRgba8(image::RgbaImage::from_fn(60, 40, |x, _| image::Rgba([200, 30, 30, if x < 30 { 255 } else { 0 }])));
        for (k, name, _) in KINDS {
            let b = save(&img, (30, 20), k, 90).unwrap();
            let back = open(&b).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!((back.width(), back.height()), if k == Kind::Ico { (256, 256) } else { (30, 20) }, "{name}");
        }
        let p = open(&save(&img, (60, 40), Kind::Jpeg, 95).unwrap()).unwrap().to_rgb8().get_pixel(50, 20).0;
        assert!(p.iter().all(|c| *c > 245), "{p:?}");
        assert!(open(b"text").is_err());
    }
}
