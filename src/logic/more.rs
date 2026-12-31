//! Fractions, shapes, grades, the moon, and what differs between two texts.

use chrono::{NaiveDate, NaiveDateTime};
use std::f64::consts::PI;

/// A whole number, `3/4`, `1 3/4` or `0.75`, in lowest terms.
pub fn fraction(t: &str) -> Option<(i128, i128)> {
    let t = t.trim().replace(',', ".");
    let (sign, t) = t.strip_prefix(['-', '−']).map_or((1, t.as_str()), |r| (-1, r.trim()));
    let digits = |t: &str| (!t.is_empty() && t.len() <= 12 && t.bytes().all(|b| b.is_ascii_digit())).then(|| t.parse::<i128>().ok()).flatten();
    let (n, d) = if let Some((a, b)) = t.split_once('/') {
        let (whole, top) = a.trim().split_once(char::is_whitespace).unwrap_or(("0", a.trim()));
        let d = digits(b.trim())?;
        (digits(whole)? * d + digits(top.trim())?, d)
    } else if let Some((a, b)) = t.split_once('.') {
        let d = 10i128.pow(b.len().min(12) as u32);
        (digits(if a.is_empty() { "0" } else { a })? * d + digits(b)?, d)
    } else {
        (digits(t)?, 1)
    };
    lowest(sign * n, d)
}
fn lowest(n: i128, d: i128) -> Option<(i128, i128)> {
    let (mut a, mut b) = (n.abs(), d.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    (d != 0).then(|| (n * d.signum() / a, d.abs() / a))
}
pub fn work(a: (i128, i128), sign: char, b: (i128, i128)) -> Option<(i128, i128)> {
    match sign {
        '+' => lowest(a.0 * b.1 + b.0 * a.1, a.1 * b.1),
        '−' => lowest(a.0 * b.1 - b.0 * a.1, a.1 * b.1),
        '×' => lowest(a.0 * b.0, a.1 * b.1),
        _ => lowest(a.0 * b.1, a.1 * b.0),
    }
}
/// `7/4` and `1 3/4`.
pub fn written((n, d): (i128, i128)) -> (String, String) {
    if d == 1 {
        return (n.to_string(), n.to_string());
    }
    let top = format!("{n}/{d}");
    let (w, r) = (n.abs() / d, n.abs() % d);
    (top.clone(), if w == 0 { top } else { format!("{}{w} {r}/{d}", if n < 0 { "-" } else { "" }) })
}

/// Area, height on c and the angles of a triangle, from its sides.
pub fn triangle(a: f64, b: f64, c: f64) -> Option<(f64, f64, [f64; 3])> {
    if !(a > 0.0 && b > 0.0 && c > 0.0 && a + b > c && a + c > b && b + c > a) {
        return None;
    }
    let angle = |x: f64, y: f64, z: f64| ((y * y + z * z - x * x) / (2.0 * y * z)).clamp(-1.0, 1.0).acos().to_degrees();
    let s = (a + b + c) / 2.0;
    let area = (s * (s - a) * (s - b) * (s - c)).max(0.0).sqrt();
    Some((area, 2.0 * area / c, [angle(a, b, c), angle(b, a, c), angle(c, a, b)]))
}

/// Lines such as `Maths 85 2`: the number is the grade, a second one how much it counts.
pub fn grades(t: &str) -> (Option<f64>, Vec<usize>) {
    let (mut sum, mut weight, mut bad) = (0.0, 0.0, vec![]);
    for (i, l) in t.lines().enumerate().filter(|l| !l.1.trim().is_empty()) {
        let mut n: Vec<f64> = l.split_whitespace().rev().map_while(|w| w.replace(',', ".").parse::<f64>().ok().filter(|x| x.is_finite())).take(2).collect();
        n.reverse();
        match n[..] {
            [g, w] if w >= 0.0 => (sum, weight) = (sum + g * w, weight + w),
            [g] => (sum, weight) = (sum + g, weight + 1.0),
            _ => bad.push(i + 1),
        }
    }
    ((weight > 0.0).then(|| sum / weight), bad)
}

pub const MOONS: [&str; 8] = ["New moon", "Waxing crescent", "First quarter", "Waxing gibbous", "Full moon", "Waning gibbous", "Last quarter", "Waning crescent"];
const MONTH: f64 = 29.530588853;
/// How far through its month the moon is, 0 to 1. Right to within about half a day.
pub fn moon(t: NaiveDateTime) -> f64 {
    let first = NaiveDate::from_ymd_opt(2000, 1, 6).and_then(|d| d.and_hms_opt(18, 14, 0)).unwrap_or_default();
    ((t - first).num_minutes() as f64 / 1440.0 / MONTH).rem_euclid(1.0)
}
pub fn moon_name(p: f64) -> &'static str {
    MOONS[(p * 8.0).round() as usize % 8]
}
/// How much of it is lit, 0 to 1.
pub fn lit(p: f64) -> f64 {
    (1.0 - (2.0 * PI * p).cos()) / 2.0
}
/// Days until it has come this far.
pub fn until(p: f64, target: f64) -> f64 {
    (target - p).rem_euclid(1.0) * MONTH
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Change { Same, Gone, New }
/// The lines of both texts in order, each only in the first, only in the second, or in both. None: too long.
pub fn compare<'a>(a: &'a str, b: &'a str) -> Option<Vec<(Change, &'a str)>> {
    let (a, b): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
    let head = a.iter().zip(&b).take_while(|x| x.0 == x.1).count();
    let tail = a[head..].iter().rev().zip(b[head..].iter().rev()).take_while(|x| x.0 == x.1).count();
    let (x, y) = (&a[head..a.len() - tail], &b[head..b.len() - tail]);
    if x.len().saturating_mul(y.len()) > 9_000_000 {
        return None;
    }
    // The longest common part of what is left from each place on.
    let w = y.len() + 1;
    let mut t = vec![0u16; (x.len() + 1) * w];
    for i in (0..x.len()).rev() {
        for j in (0..y.len()).rev() {
            t[i * w + j] = if x[i] == y[j] { t[(i + 1) * w + j + 1].saturating_add(1) } else { t[(i + 1) * w + j].max(t[i * w + j + 1]) };
        }
    }
    let mut out: Vec<_> = a[..head].iter().map(|l| (Change::Same, *l)).collect();
    let (mut i, mut j) = (0, 0);
    while i < x.len() || j < y.len() {
        if i < x.len() && j < y.len() && x[i] == y[j] {
            out.push((Change::Same, x[i]));
            (i, j) = (i + 1, j + 1);
        } else if j == y.len() || i < x.len() && t[(i + 1) * w + j] >= t[i * w + j + 1] {
            out.push((Change::Gone, x[i]));
            i += 1;
        } else {
            out.push((Change::New, y[j]));
            j += 1;
        }
    }
    out.extend(a[a.len() - tail..].iter().map(|l| (Change::Same, *l)));
    Some(out)
}

/// Every letter with how often it stands there, the most frequent first.
pub fn letters(t: &str) -> Vec<(char, usize)> {
    let mut m = std::collections::BTreeMap::new();
    t.chars().filter(|c| c.is_alphabetic()).flat_map(char::to_lowercase).for_each(|c| *m.entry(c).or_insert(0) += 1);
    let mut v: Vec<_> = m.into_iter().collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1));
    v
}

/// Rows of a table: from a spreadsheet (tabs) or with commas or semicolons, also "in quotes".
pub fn cells(t: &str) -> Vec<Vec<String>> {
    let first = t.lines().next().unwrap_or("");
    let sep = ['\t', ';', ','].into_iter().max_by_key(|s| (first.matches(*s).count(), *s == '\t')).unwrap_or(',');
    let (mut rows, mut row, mut cell, mut quoted) = (vec![], vec![], String::new(), false);
    let mut c = t.chars().filter(|c| *c != '\r').peekable();
    while let Some(k) = c.next() {
        match k {
            '"' if quoted && c.peek() == Some(&'"') => cell.push(c.next().unwrap_or('"')),
            '"' if quoted || cell.is_empty() => quoted = !quoted,
            k if k == sep && !quoted => row.push(std::mem::take(&mut cell)),
            '\n' if !quoted => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            k => cell.push(k),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows.retain(|r| r.iter().any(|c| !c.trim().is_empty()));
    rows
}
/// The first row becomes the heading.
pub fn markdown(rows: &[Vec<String>]) -> String {
    let n = rows.iter().map(Vec::len).max().unwrap_or(0);
    let clean: Vec<Vec<String>> = rows.iter().map(|r| (0..n).map(|i| r.get(i).map_or("", |c| c.trim()).replace('|', "\\|").replace('\n', "<br>")).collect()).collect();
    let wide: Vec<usize> = (0..n).map(|i| clean.iter().map(|r| r[i].chars().count()).max().unwrap_or(0).max(3)).collect();
    let line = |r: &[String]| format!("| {} |\n", r.iter().zip(&wide).map(|(c, w)| format!("{c}{}", " ".repeat(w - c.chars().count()))).collect::<Vec<_>>().join(" | "));
    clean.iter().enumerate().map(|(i, r)| line(r) + &if i == 0 { line(&wide.iter().map(|w| "-".repeat(*w)).collect::<Vec<_>>()) } else { String::new() }).collect()
}

/// Words a minute (five letters are a word), and the share that is right.
pub fn typing(want: &str, got: &str, seconds: f64) -> (f64, f64) {
    let n = got.chars().count();
    let good = want.chars().zip(got.chars()).filter(|x| x.0 == x.1).count();
    if n == 0 || seconds <= 0.0 { (0.0, 0.0) } else { (good as f64 / 5.0 / (seconds / 60.0), good as f64 / n as f64) }
}
pub const SENTENCES: [&str; 8] = [
    "The old lighthouse keeper counted seven ships before the fog came in and hid the whole bay.",
    "Fresh bread tastes best when the kitchen window is open and nobody is in a hurry.",
    "A small dog with one brown ear waited at the station every evening for the blue train.",
    "Seventeen paper boats sailed down the stream until a curious duck sank five of them.",
    "My neighbour plays the trumpet so softly that even the cats on the roof come to listen.",
    "If the map is wrong, follow the river, and if the river is dry, ask the next farmer.",
    "She fixed the clock with a hairpin, a drop of oil and a great deal of patience.",
    "Quick jumps over six wooden boxes amazed the lively crowd at the village fair.",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractions() {
        let f = |t| fraction(t).unwrap();
        assert_eq!((f("6/8"), f("1 3/4"), f("0,75"), f("-2"), f("- 1 1/2")), ((3, 4), (7, 4), (3, 4), (-2, 1), (-3, 2)));
        assert!(["", "1/0", "a", "1/2/3", "1.2.3", "3/", "/4"].iter().all(|t| fraction(t).is_none()));
        assert_eq!(work(f("1/2"), '+', f("1/3")), Some((5, 6)));
        assert_eq!(work(f("1/2"), '−', f("3/4")), Some((-1, 4)));
        assert_eq!(work(f("2/3"), '×', f("3/4")), Some((1, 2)));
        assert_eq!(work(f("1/2"), '÷', f("-1/4")), Some((-2, 1)));
        assert_eq!(work(f("1/2"), '÷', f("0")), None);
        assert_eq!(written((-7, 4)), ("-7/4".into(), "-1 3/4".into()));
    }
    #[test]
    fn triangles_and_grades() {
        let (area, high, angles) = triangle(3.0, 4.0, 5.0).unwrap();
        assert!((area - 6.0).abs() < 1e-9 && (high - 2.4).abs() < 1e-9 && (angles[2] - 90.0).abs() < 1e-9 && (angles.iter().sum::<f64>() - 180.0).abs() < 1e-9);
        assert!(triangle(1.0, 2.0, 3.0).is_none());
        assert_eq!(grades("Maths 80 3\nArt 100\n\nfoo"), (Some(85.0), vec![4]));
        assert_eq!(grades("Sport 0,5 0").0, None);
        assert_eq!(grades("Year 9 history 70 1").0, Some(70.0));
    }
    #[test]
    fn the_moon() {
        let at = |y, m, d, h| moon(NaiveDate::from_ymd_opt(y, m, d).unwrap().and_hms_opt(h, 0, 0).unwrap());
        // Total eclipses: of the sun on 8 April 2024, of the moon on 14 March 2025.
        assert_eq!(moon_name(at(2024, 4, 8, 18)), "New moon");
        assert_eq!(moon_name(at(2025, 3, 14, 7)), "Full moon");
        assert!(lit(at(2025, 3, 14, 7)) > 0.98 && lit(0.0) < 0.01);
        assert!((until(0.75, 0.0) - MONTH / 4.0).abs() < 1e-9);
    }
    #[test]
    fn differences() {
        use Change::*;
        let c = compare("a\nb\nc\nd", "a\nx\nc\nd\ne").unwrap();
        assert_eq!(c, [(Same, "a"), (Gone, "b"), (New, "x"), (Same, "c"), (Same, "d"), (New, "e")]);
        assert_eq!(compare("", "").unwrap().len(), 0);
        let long: String = (0..4000).map(|i| format!("{i}\n")).collect();
        assert!(compare(&long, &long.replace('1', "q")).is_none() && compare(&long, &long).unwrap().len() == 4000);
    }
    #[test]
    fn tables_and_letters() {
        assert_eq!(cells("a;b\n\"x;\"\"1\"\"\";2,5\n"), [["a", "b"], ["x;\"1\"", "2,5"]]);
        assert_eq!(markdown(&cells("Name\tAge\nBo|b\t7\nAl")), "| Name  | Age |\n| ----- | --- |\n| Bo\\|b | 7   |\n| Al    |     |\n");
        assert_eq!(markdown(&[]), "");
        assert_eq!(letters("Anna, Bob!")[..2], [('a', 2), ('b', 2)]);
        let (speed, right) = typing("hello world", "hello worle", 6.0);
        assert!((speed - 20.0).abs() < 1e-9 && (right - 10.0 / 11.0).abs() < 1e-9);
    }
}
