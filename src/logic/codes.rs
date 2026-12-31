//! Ways to write the same thing: Base64, web addresses, Morse, Roman numbers, checksums.

use sha2::Digest;

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64(b: &[u8]) -> String {
    let mut out = String::with_capacity(b.len() * 4 / 3 + 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            out.push(if i <= c.len() { B64[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}
/// Also reads the kind used in web addresses.
pub fn from_base64(t: &str) -> Option<Vec<u8>> {
    let (mut out, mut n, mut bits) = (vec![], 0u32, 0);
    let t: Vec<u8> = t.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let end = t.iter().rposition(|b| *b != b'=').map_or(0, |i| i + 1);
    if t.len() - end > 2 || end % 4 == 1 {
        return None;
    }
    for b in &t[..end] {
        let b = match b { b'-' => b'+', b'_' => b'/', b => *b };
        n = n << 6 | B64.iter().position(|x| *x == b)? as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((n >> bits) as u8);
        }
    }
    Some(out)
}

pub fn percent(t: &str) -> String {
    t.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
pub fn from_percent(t: &str) -> Option<String> {
    let b = t.as_bytes();
    let (mut out, mut i) = (vec![], 0);
    while i < b.len() {
        if b[i] == b'%' {
            out.push(u8::from_str_radix(std::str::from_utf8(b.get(i + 1..i + 3)?).ok()?, 16).ok()?);
            i += 3;
        } else {
            out.push(if b[i] == b'+' { b' ' } else { b[i] });
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

pub fn html(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}
pub fn from_html(t: &str) -> String {
    let mut out = String::new();
    let mut rest = t;
    while let Some(i) = rest.find('&') {
        out += &rest[..i];
        rest = &rest[i..];
        let one = rest[1..].find(';').filter(|n| *n <= 10).and_then(|n| {
            let name = &rest[1..=n];
            let c = match name {
                "amp" => '&', "lt" => '<', "gt" => '>', "quot" => '"', "apos" => '\'', "nbsp" => '\u{a0}', "euro" => '€', "copy" => '©',
                _ => {
                    let d = name.strip_prefix('#')?;
                    char::from_u32(d.strip_prefix(['x', 'X']).map_or_else(|| d.parse().ok(), |h| u32::from_str_radix(h, 16).ok())?)?
                }
            };
            Some((c, n + 2))
        });
        let (c, n) = one.unwrap_or(('&', 1));
        out.push(c);
        rest = &rest[n..];
    }
    out + rest
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}
pub fn from_hex(t: &str) -> Option<Vec<u8>> {
    let t: Vec<char> = t.chars().filter(|c| !c.is_whitespace() && *c != ':').collect();
    if t.len() % 2 == 1 {
        return None;
    }
    t.chunks(2).map(|c| Some((c[0].to_digit(16)? * 16 + c[1].to_digit(16)?) as u8)).collect()
}

const MORSE: [(char, &str); 45] = [
    ('A', ".-"), ('B', "-..."), ('C', "-.-."), ('D', "-.."), ('E', "."), ('F', "..-."), ('G', "--."), ('H', "...."), ('I', ".."), ('J', ".---"), ('K', "-.-"), ('L', ".-.."), ('M', "--"), ('N', "-."),
    ('O', "---"), ('P', ".--."), ('Q', "--.-"), ('R', ".-."), ('S', "..."), ('T', "-"), ('U', "..-"), ('V', "...-"), ('W', ".--"), ('X', "-..-"), ('Y', "-.--"), ('Z', "--.."),
    ('0', "-----"), ('1', ".----"), ('2', "..---"), ('3', "...--"), ('4', "....-"), ('5', "....."), ('6', "-...."), ('7', "--..."), ('8', "---.."), ('9', "----."),
    ('.', ".-.-.-"), (',', "--..--"), ('?', "..--.."), ('!', "-.-.--"), ('/', "-..-."), ('@', ".--.-."), ('=', "-...-"), ('-', "-....-"), (':', "---..."),
];
pub fn morse(t: &str) -> String {
    t.to_uppercase().split_whitespace().map(|w| w.chars().filter_map(|c| MORSE.iter().find(|m| m.0 == c).map(|m| m.1)).collect::<Vec<_>>().join(" ")).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" / ")
}
pub fn from_morse(t: &str) -> String {
    let t = t.replace(['·', '•'], ".").replace(['–', '—', '_'], "-").replace('\n', " / ");
    t.split('/').map(|w| w.split_whitespace().map(|c| MORSE.iter().find(|m| m.1 == c).map_or('□', |m| m.0)).collect::<String>()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

const ROMAN: [(u32, &str); 13] = [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")];
pub fn roman(mut n: u32) -> Option<String> {
    if !(1..4000).contains(&n) {
        return None;
    }
    let mut out = String::new();
    for (v, t) in ROMAN {
        while n >= v {
            out += t;
            n -= v;
        }
    }
    Some(out)
}
pub fn from_roman(t: &str) -> Option<u32> {
    let up = t.trim().to_uppercase();
    let (mut rest, mut n) = (up.as_str(), 0);
    while !rest.is_empty() {
        let (v, s) = ROMAN.iter().find(|r| rest.starts_with(r.1))?;
        n += v;
        rest = &rest[s.len()..];
    }
    // Refuses odd spellings such as IIII.
    (roman(n)? == up).then_some(n)
}

/// A whole number in another system, from 2 to 36.
pub fn in_base(mut n: u128, base: u32) -> String {
    let mut out = vec![];
    loop {
        out.push(char::from_digit((n % base as u128) as u32, base).unwrap_or('?').to_ascii_uppercase());
        n /= base as u128;
        if n == 0 {
            break;
        }
    }
    out.iter().rev().collect()
}
pub fn from_base(t: &str, base: u32) -> Option<u128> {
    let t: String = t.chars().filter(|c| !c.is_whitespace() && *c != '_').collect();
    let low = t.to_lowercase();
    let t = match base { 16 => low.strip_prefix("0x"), 2 => low.strip_prefix("0b"), 8 => low.strip_prefix("0o"), _ => None }.unwrap_or(&low);
    u128::from_str_radix(t, base).ok()
}

fn crc32(b: &[u8]) -> u32 {
    let table: [u32; 256] = std::array::from_fn(|i| (0..8).fold(i as u32, |c, _| if c & 1 == 1 { 0xEDB88320 ^ c >> 1 } else { c >> 1 }));
    !b.iter().fold(!0, |c, b| table[((c ^ *b as u32) & 255) as usize] ^ c >> 8)
}
/// The checksums of some data, by name.
pub fn sums(b: &[u8]) -> [(&'static str, String); 5] {
    [("SHA-256", hex(&sha2::Sha256::digest(b))), ("SHA-512", hex(&sha2::Sha512::digest(b))), ("SHA-1", hex(&sha1::Sha1::digest(b))), ("MD5", hex(&md5::Md5::digest(b))), ("CRC-32", format!("{:08x}", crc32(b)))]
}

pub fn json(t: &str, tidy: bool) -> Result<String, String> {
    let v: serde_json::Value = serde_json::from_str(t).map_err(|e| format!("There is a mistake in line {}, place {}: {}", e.line(), e.column(), e.to_string().split(" at line").next().unwrap_or_default()))?;
    Ok(if tidy { serde_json::to_string_pretty(&v) } else { serde_json::to_string(&v) }.unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn there_and_back() {
        for t in ["", "a", "ab", "abc", "Grüße 😀 & <b>\"x\"</b>", "50% + 1"] {
            assert_eq!(from_base64(&base64(t.as_bytes())).unwrap(), t.as_bytes());
            assert_eq!(from_percent(&percent(t)).unwrap(), t);
            assert_eq!(from_html(&html(t)), t);
            assert_eq!(from_hex(&hex(t.as_bytes())).unwrap(), t.as_bytes());
        }
        assert_eq!(base64(b"Hello!!"), "SGVsbG8hIQ==");
        assert!(from_base64("a").is_none() && from_base64("a$bc").is_none() && from_percent("%4").is_none() && from_hex("abc").is_none() && from_percent("%é1").is_none());
        assert_eq!(from_html("&unknown; &é; & &#x41;"), "&unknown; &é; & A");
        assert_eq!(morse("SOS now"), "... --- ... / -. --- .--");
        assert_eq!(from_morse("... --- ... / -. --- .-- ......."), "SOS NOW□");
        for n in 1..4000 {
            assert_eq!(from_roman(&roman(n).unwrap()), Some(n));
        }
        assert_eq!((roman(0), from_roman("IIII"), from_roman("MCMXCIV")), (None, None, Some(1994)));
        assert_eq!((in_base(255, 16), in_base(0, 2), from_base("0xFF", 16), from_base("12", 2)), ("FF".into(), "0".into(), Some(255), None));
    }
    #[test]
    fn known_checksums() {
        let s = sums(b"abc");
        assert_eq!(s[0].1, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!((s[2].1.as_str(), s[3].1.as_str()), ("a9993e364706816aba3e25717850c26c9cd0d89d", "900150983cd24fb0d6963f7d28e17f72"));
        assert_eq!(sums(b"123456789")[4].1, "cbf43926");
        assert_eq!(json(r#"{"b":1,"a":[1,2]}"#, false).unwrap(), r#"{"b":1,"a":[1,2]}"#);
        assert!(json("{\n\"a\":}", true).unwrap_err().contains("line 2"));
    }
}
