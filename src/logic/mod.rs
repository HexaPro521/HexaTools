//! What the tools work out, without any screen.

pub mod calc;
pub mod chance;
pub mod codes;
pub mod colour;
pub mod dates;
#[cfg(not(target_arch = "wasm32"))]
pub mod files;
pub mod more;
pub mod picture;
pub mod bars;
pub mod habits;
pub mod qr;
pub mod text;
pub mod units;

/// A number as people write it: no long tails, no needless zeros.
pub fn show(x: f64) -> String {
    if x.is_nan() {
        return "not a number".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "too large".into() } else { "too small".into() };
    }
    if x == 0.0 {
        return "0".into();
    }
    let a = x.abs();
    if !(1e-6..1e15).contains(&a) {
        let t = format!("{x:.9e}");
        let (m, e) = t.split_once('e').unwrap_or((&t, "0"));
        return format!("{}e{e}", trim(m));
    }
    let digits = (11 - a.log10().floor() as i32).clamp(0, 15) as usize;
    trim(&format!("{x:.digits$}")).to_string()
}
fn trim(t: &str) -> &str {
    let t = if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.') } else { t };
    if t == "-0" { "0" } else { t }
}

/// An amount of money: always two digits after the point.
pub fn money(x: f64) -> String {
    if x.is_finite() { group(&format!("{x:.2}")) } else { "-".into() }
}
/// Spaces between thousands.
pub fn group(t: &str) -> String {
    let (sign, t) = t.strip_prefix('-').map_or(("", t), |t| ("-", t));
    let (whole, rest) = t.split_once('.').map_or((t, String::new()), |(a, b)| (a, format!(".{b}")));
    if !whole.bytes().all(|b| b.is_ascii_digit()) {
        return format!("{sign}{t}");
    }
    let n = whole.len();
    let mut out = String::from(sign);
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (n - i) % 3 == 0 {
            out.push('\u{a0}');
        }
        out.push(c);
    }
    out + &rest
}

/// Reads a number, also with a comma for the point or spaces inside.
pub fn number(t: &str) -> Option<f64> {
    let t: String = t.chars().filter(|c| !c.is_whitespace() && *c != '\'').collect();
    let t = if t.contains('.') { t.replace(',', "") } else { t.replacen(',', ".", 1) };
    t.parse().ok().filter(|x: &f64| x.is_finite())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_are_easy_to_read() {
        for (x, t) in [(0.1 + 0.2, "0.3"), (1.0 / 3.0, "0.333333333333"), (1e20, "1e20"), (-2.50, "-2.5"), (123456789.0, "123456789"), (1.5e-9, "1.5e-9"), (100.0, "100"), (-0.0, "0")] {
            assert_eq!(show(x), t);
        }
        assert_eq!(money(-1234567.891), "-1\u{a0}234\u{a0}567.89");
        assert_eq!((number("1 234,5"), number("1,234.5"), number("x"), number("1e999")), (Some(1234.5), Some(1234.5), None, None));
    }
}
