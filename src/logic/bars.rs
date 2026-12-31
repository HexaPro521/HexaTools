//! Barcodes: EAN-13, as on goods, and Code 128 for any plain text.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Ean,
    Code128,
}
/// Dark and light, from the left, without the empty edge, and what stands below.
#[derive(Clone, Debug, PartialEq)]
pub struct Bars {
    pub dark: Vec<bool>,
    pub text: String,
}

const LEFT: [&str; 10] = ["0001101", "0011001", "0010011", "0111101", "0100011", "0110001", "0101111", "0111011", "0110111", "0001011"];
/// Which of the left digits are written the other way, by the first digit.
const FIRST: [&str; 10] = ["000000", "001011", "001101", "001110", "010011", "011001", "011100", "010101", "010110", "011010"];
/// Widths of bars and gaps in turn, for each of the 106 signs; the last is the end.
const WIDTHS: [&str; 107] = [
    "212222", "222122", "222221", "121223", "121322", "131222", "122213", "122312", "132212", "221213", "221312", "231212", "112232", "122132", "122231", "113222", "123122", "123221", "223211",
    "221132", "221231", "213212", "223112", "312131", "311222", "321122", "321221", "312212", "322112", "322211", "212123", "212321", "232121", "111323", "131123", "131321", "112313", "132113",
    "132311", "211313", "231113", "231311", "112133", "112331", "132131", "113123", "113321", "133121", "313121", "211331", "231131", "213113", "213311", "213131", "311123", "311321", "331121",
    "312113", "312311", "332111", "314111", "221411", "431111", "111224", "111422", "121124", "121421", "141122", "141221", "112214", "112412", "122114", "122411", "142112", "142211", "241211",
    "221114", "413111", "241112", "134111", "111242", "121142", "121241", "114212", "124112", "124211", "411212", "421112", "421211", "212141", "214121", "412121", "111143", "111341", "131141",
    "114113", "114311", "411113", "411311", "113141", "114131", "311141", "411131", "211412", "211214", "211232", "2331112",
];

/// The last digit, which finds mistakes in the others.
fn check(d: &[u8]) -> u8 {
    let sum: u32 = d.iter().rev().enumerate().map(|(i, x)| *x as u32 * if i % 2 == 0 { 3 } else { 1 }).sum();
    ((10 - sum % 10) % 10) as u8
}

pub fn make(kind: Kind, t: &str) -> Result<Bars, String> {
    match kind {
        Kind::Ean => {
            let t: String = t.chars().filter(|c| !c.is_whitespace() && *c != '-').collect();
            let mut d: Vec<u8> = t.bytes().map(|b| b.wrapping_sub(b'0')).collect();
            if d.iter().any(|x| *x > 9) {
                return Err("Only digits can go into this kind".into());
            }
            // The shorter American one is the same with a 0 in front.
            if d.len() == 12 && check(&d[..11]) == d[11] && check(&d) != 0 && d[0] == 0 {
                d.insert(0, 0);
            }
            match d.len() {
                12 => d.push(check(&d)),
                13 if check(&d[..12]) == d[12] => {}
                13 => return Err(format!("There is a mistake in this number: the last digit should be {}", check(&d[..12]))),
                n => return Err(format!("This kind needs 12 or 13 digits, and these are {n}")),
            }
            let mut bits = String::from("101");
            for (x, other) in d[1..7].iter().zip(FIRST[d[0] as usize].bytes()) {
                let code = LEFT[*x as usize];
                // The other way is the right side's sign, back to front.
                bits.extend(if other == b'1' { code.chars().rev().map(|c| if c == '1' { '0' } else { '1' }).collect::<String>() } else { code.into() }.chars());
            }
            bits += "01010";
            d[7..].iter().for_each(|x| bits.extend(LEFT[*x as usize].chars().map(|c| if c == '1' { '0' } else { '1' })));
            bits += "101";
            Ok(Bars { dark: bits.bytes().map(|b| b == b'1').collect(), text: d.iter().map(|x| (x + b'0') as char).collect() })
        }
        Kind::Code128 => {
            if t.is_empty() {
                return Err("Type what the code should say".into());
            }
            if t.len() > 60 {
                return Err("At most 60 signs fit into a barcode. A QR code holds more".into());
            }
            if !t.bytes().all(|b| (32..127).contains(&b)) {
                return Err("Only plain letters, digits and signs can go into a barcode. A QR code holds everything".into());
            }
            // Two digits take one sign if there are only digits.
            let pairs = t.len() >= 4 && t.len().is_multiple_of(2) && t.bytes().all(|b| b.is_ascii_digit());
            let mut signs: Vec<usize> = vec![if pairs { 105 } else { 104 }];
            if pairs {
                signs.extend(t.as_bytes().chunks(2).map(|c| ((c[0] - b'0') * 10 + c[1] - b'0') as usize));
            } else {
                signs.extend(t.bytes().map(|b| b as usize - 32));
            }
            signs.push((signs[0] + signs.iter().enumerate().skip(1).map(|(i, s)| i * s).sum::<usize>()) % 103);
            signs.push(106);
            let mut dark = vec![];
            for s in signs {
                for (i, w) in WIDTHS[s].bytes().enumerate() {
                    dark.extend(std::iter::repeat_n(i % 2 == 0, (w - b'0') as usize));
                }
            }
            Ok(Bars { dark, text: t.into() })
        }
    }
}
impl Bars {
    /// Readers need an empty edge as wide as ten bars.
    pub const EDGE: usize = 11;
    pub fn wide(&self) -> usize {
        self.dark.len() + 2 * Self::EDGE
    }
    /// Without the text below, which the page or label can write.
    pub fn png(&self, scale: u32) -> Vec<u8> {
        let i = image::GrayImage::from_fn(self.wide() as u32 * scale, 60 * scale, |x, y| {
            let at = (x / scale) as usize;
            let on = at >= Self::EDGE && self.dark.get(at - Self::EDGE) == Some(&true) && (4 * scale..56 * scale).contains(&y);
            image::Luma([if on { 0 } else { 255 }])
        });
        let mut out = std::io::Cursor::new(vec![]);
        i.write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn barcodes() {
        let e = make(Kind::Ean, "400638133393").unwrap();
        assert_eq!((e.text.as_str(), e.dark.len()), ("4006381333931", 95));
        assert_eq!(make(Kind::Ean, "4006381333931"), Ok(e));
        assert_eq!(make(Kind::Ean, "036000291452").unwrap().text, "0036000291452");
        assert!(["", "123", "4006381333932", "40063813339a"].iter().all(|t| make(Kind::Ean, t).is_err()));
        assert!(WIDTHS[..106].iter().all(|w| w.bytes().map(|b| b - b'0').sum::<u8>() == 11));
        assert_eq!(WIDTHS.iter().collect::<std::collections::HashSet<_>>().len(), 107);
        assert_eq!(make(Kind::Code128, "Hexa-1").unwrap().dark.len(), 11 * 8 + 13);
        assert_eq!(make(Kind::Code128, "123456").unwrap().dark.len(), 11 * 5 + 13);
        assert!(make(Kind::Code128, "ä").is_err() && make(Kind::Code128, "").is_err());
        // For a reader that is not ours: see target/tmp/bars.
        let d = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/tmp/bars");
        std::fs::create_dir_all(&d).unwrap();
        let all: String = (32..127u8).map(char::from).collect();
        let codes = [(Kind::Ean, "4006381333931"), (Kind::Ean, "9780306406157"), (Kind::Code128, "20261231"), (Kind::Code128, &all[..50]), (Kind::Code128, &all[50..])];
        for (i, (k, t)) in codes.into_iter().enumerate() {
            std::fs::write(d.join(format!("{i}.png")), make(k, t).unwrap().png(3)).unwrap();
            std::fs::write(d.join(format!("{i}.txt")), t).unwrap();
        }
    }
}
