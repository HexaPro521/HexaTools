//! QR codes: makes them and reads them.

use qrcodegen::{QrCode, QrCodeEcc};

/// Special letters in the text for a network or person need a backslash.
fn safe(t: &str) -> String {
    t.chars().flat_map(|c| if "\\;,:\"".contains(c) { vec!['\\', c] } else { vec![c] }).collect()
}
pub fn wifi(name: &str, password: &str, hidden: bool) -> String {
    let kind = if password.is_empty() { "nopass" } else { "WPA" };
    format!("WIFI:T:{kind};S:{};P:{};{};", safe(name), safe(password), if hidden { "H:true;" } else { "" })
}
pub fn person(name: &str, phone: &str, mail: &str) -> String {
    let field = |k: &str, v: &str| if v.trim().is_empty() { String::new() } else { format!("{k}:{}\n", v.trim().replace('\\', "\\\\").replace(',', "\\,").replace(';', "\\;")) };
    format!("BEGIN:VCARD\nVERSION:3.0\n{}{}{}{}END:VCARD", field("N", name), field("FN", name), field("TEL", phone), field("EMAIL", mail))
}

pub struct Code {
    pub size: usize,
    pub dark: Vec<bool>,
}
pub fn make(t: &str, strong: bool) -> Result<Code, String> {
    let q = QrCode::encode_text(t, if strong { QrCodeEcc::High } else { QrCodeEcc::Medium }).map_err(|_| "This is too long for a QR code".to_string())?;
    let n = q.size();
    Ok(Code { size: n as usize, dark: (0..n * n).map(|i| q.get_module(i % n, i / n)).collect() })
}
impl Code {
    /// A picture with a white edge, which readers need.
    pub fn png(&self, dot: usize, ink: [u8; 3]) -> Vec<u8> {
        let w = (self.size + 8) * dot;
        let img = image::RgbImage::from_fn(w as u32, w as u32, |x, y| {
            let (x, y) = (x as usize / dot, y as usize / dot);
            let on = x >= 4 && y >= 4 && x < self.size + 4 && y < self.size + 4 && self.dark[(y - 4) * self.size + x - 4];
            image::Rgb(if on { ink } else { [255; 3] })
        });
        let mut out = vec![];
        let _ = img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png);
        out
    }
    pub fn svg(&self, ink: [u8; 3]) -> String {
        let n = self.size + 8;
        let dots: String = self.dark.iter().enumerate().filter(|d| *d.1).map(|(i, _)| format!("M{} {}h1v1h-1z", i % self.size + 4, i / self.size + 4)).collect();
        format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {n} {n}\"><path fill=\"#fff\" d=\"M0 0h{n}v{n}H0z\"/><path fill=\"{}\" d=\"{dots}\"/></svg>", super::colour::hex(ink))
    }
}

/// What the QR codes in a picture say.
pub fn read(bytes: &[u8]) -> Result<Vec<String>, String> {
    let img = image::load_from_memory(bytes).map_err(|_| "This is not a picture that HexaTools can read".to_string())?;
    // Large photos are read faster and just as well when smaller.
    let img = if img.width().max(img.height()) > 2000 { img.thumbnail(2000, 2000) } else { img };
    // See-through parts count as white.
    let mut g = image::GrayImage::from_pixel(img.width() + 40, img.height() + 40, image::Luma([255]));
    for (x, y, p) in img.to_rgba8().enumerate_pixels() {
        let l = (p[0] as u32 * 299 + p[1] as u32 * 587 + p[2] as u32 * 114) / 1000;
        g.put_pixel(x + 20, y + 20, image::Luma([((l * p[3] as u32 + 255 * (255 - p[3] as u32)) / 255) as u8]));
    }
    let (w, h) = (g.width() as usize, g.height() as usize);
    let raw = g.into_raw();
    // Light codes on a dark ground are read the other way round.
    for turn in [false, true] {
        let mut p = rqrr::PreparedImage::prepare_from_greyscale(w, h, |x, y| if turn { 255 - raw[y * w + x] } else { raw[y * w + x] });
        let found: Vec<String> = p.detect_grids().iter().filter_map(|g| g.decode().ok().map(|x| x.1)).collect();
        if !found.is_empty() {
            return Ok(found);
        }
    }
    Err("There is no QR code in this picture, or it is not sharp enough".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn made_and_read_again() {
        for t in ["https://example.com/a?b=c", &wifi("My; net", "p:a\\ss", false), &"long text ".repeat(60), "Grüße 😀"] {
            for strong in [false, true] {
                let c = make(t, strong).unwrap();
                assert_eq!(read(&c.png(6, [20, 40, 90])).unwrap(), [t.to_string()]);
            }
        }
        assert_eq!(wifi("My; net", "", true), "WIFI:T:nopass;S:My\\; net;P:;H:true;;");
        assert!(make(&"x".repeat(5000), false).is_err());
        assert!(read(b"nothing").is_err());
        assert!(make("x", false).unwrap().svg([0; 3]).contains("#000000"));
    }
}
