//! Colours in all the ways people write them.

pub type Rgb = [u8; 3];

pub fn hex(c: Rgb) -> String {
    format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}
/// `#FA0`, `ffaa00`, `rgb(255, 170, 0)`, `hsl(40, 100%, 50%)` or a simple name.
pub fn read(t: &str) -> Option<Rgb> {
    let t = t.trim().to_lowercase();
    if let Some((_, c)) = NAMES.iter().find(|n| n.0 == t) {
        return Some([(c >> 16) as u8, (c >> 8) as u8, *c as u8]);
    }
    let nums: Vec<f64> = t.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).filter_map(|n| n.parse().ok()).collect();
    if t.starts_with("hsl") && nums.len() >= 3 {
        return Some(from_hsl(nums[0], nums[1] / 100.0, nums[2] / 100.0));
    }
    if (t.starts_with("rgb") || t.contains(',')) && nums.len() >= 3 {
        return nums[..3].iter().all(|n| (0.0..=255.0).contains(n)).then(|| [nums[0] as u8, nums[1] as u8, nums[2] as u8]);
    }
    let h = t.trim_start_matches('#');
    let n = u32::from_str_radix(h, 16).ok()?;
    match h.len() {
        3 => Some([(n >> 8 & 15) as u8 * 17, (n >> 4 & 15) as u8 * 17, (n & 15) as u8 * 17]),
        6 => Some([(n >> 16) as u8, (n >> 8) as u8, n as u8]),
        _ => None,
    }
}
pub const NAMES: [(&str, u32); 20] = [
    ("black", 0), ("white", 0xffffff), ("red", 0xff0000), ("green", 0x008000), ("lime", 0x00ff00), ("blue", 0x0000ff), ("yellow", 0xffff00), ("orange", 0xffa500), ("purple", 0x800080), ("pink", 0xffc0cb),
    ("brown", 0xa52a2a), ("grey", 0x808080), ("gray", 0x808080), ("silver", 0xc0c0c0), ("gold", 0xffd700), ("navy", 0x000080), ("teal", 0x008080), ("cyan", 0x00ffff), ("magenta", 0xff00ff), ("beige", 0xf5f5dc),
];

/// Hue in degrees, saturation and lightness from 0 to 1.
pub fn hsl(c: Rgb) -> [f64; 3] {
    let [h, s, v] = hsv(c);
    let l = v * (1.0 - s / 2.0);
    [h, if l <= 0.0 || l >= 1.0 { 0.0 } else { (v - l) / l.min(1.0 - l) }, l]
}
pub fn hsv(c: Rgb) -> [f64; 3] {
    let [r, g, b] = c.map(|x| x as f64 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    let h = if d == 0.0 { 0.0 } else if max == r { ((g - b) / d).rem_euclid(6.0) } else if max == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    [h * 60.0, if max == 0.0 { 0.0 } else { d / max }, max]
}
pub fn from_hsl(h: f64, s: f64, l: f64) -> Rgb {
    let (s, l) = (s.clamp(0.0, 1.0), l.clamp(0.0, 1.0));
    let f = |n: f64| {
        let k = (n + h.rem_euclid(360.0) / 30.0) % 12.0;
        ((l - s * l.min(1.0 - l) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)) * 255.0).round() as u8
    };
    [f(0.0), f(8.0), f(4.0)]
}
pub fn cmyk(c: Rgb) -> [f64; 4] {
    let [r, g, b] = c.map(|x| x as f64 / 255.0);
    let k = 1.0 - r.max(g).max(b);
    if k >= 1.0 { [0.0, 0.0, 0.0, 1.0] } else { [(1.0 - r - k) / (1.0 - k), (1.0 - g - k) / (1.0 - k), (1.0 - b - k) / (1.0 - k), k] }
}

/// How well one colour can be read on another: from 1 (not at all) to 21.
pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let light = |c: Rgb| {
        let [r, g, b] = c.map(|x| {
            let x = x as f64 / 255.0;
            if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05
    };
    let (a, b) = (light(a), light(b));
    a.max(b) / a.min(b)
}

/// Colours that go with one: opposite, neighbours, three around, and lighter to darker.
pub fn matching(c: Rgb) -> Vec<(&'static str, Vec<Rgb>)> {
    let [h, s, l] = hsl(c);
    let turn = |d: f64| from_hsl(h + d, s, l);
    vec![
        ("Opposite", vec![c, turn(180.0)]),
        ("Neighbours", vec![turn(-30.0), c, turn(30.0)]),
        ("Three around", vec![c, turn(120.0), turn(240.0)]),
        ("Light to dark", [0.9, 0.75, 0.6, 0.45, 0.3, 0.15].map(|l| from_hsl(h, s, l)).to_vec()),
    ]
}

/// The main colours of a picture, the most frequent first.
pub fn main_colours(rgba: &[u8], n: usize) -> Vec<Rgb> {
    let step = (rgba.len() / 4 / 40_000).max(1);
    let px: Vec<Rgb> = rgba.chunks_exact(4).step_by(step).filter(|p| p[3] > 127).map(|p| [p[0], p[1], p[2]]).collect();
    if px.is_empty() {
        return vec![];
    }
    // Cuts the largest group in two, again and again, along the channel in which it differs most.
    let mut groups = vec![px];
    while groups.len() < n {
        let wide = |g: &Vec<Rgb>| (0..3).map(|c| (g.iter().map(|p| p[c]).max().unwrap_or(0) - g.iter().map(|p| p[c]).min().unwrap_or(0), c)).max().unwrap_or((0, 0));
        let Some((i, (_, c))) = groups.iter().enumerate().map(|(i, g)| (i, wide(g))).filter(|(_, w)| w.0 > 12).max_by_key(|(i, w)| w.0 as usize * groups[*i].len()) else { break };
        let mut g = groups.swap_remove(i);
        g.sort_unstable_by_key(|p| p[c]);
        // At the middle of the range, so that equal colours stay together.
        let mid = (g[0][c] as u32 + g[g.len() - 1][c] as u32) / 2;
        let at = g.partition_point(|p| p[c] as u32 <= mid);
        groups.push(g.split_off(at));
        groups.push(g);
    }
    groups.sort_by_key(|g| std::cmp::Reverse(g.len()));
    groups.iter().map(|g| std::array::from_fn(|c| (g.iter().map(|p| p[c] as usize).sum::<usize>() / g.len()) as u8)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ways_to_write_colours() {
        for t in ["#FFAA00", "fa0", "rgb(255, 170, 0)", "255,170,0", "hsl(40, 100%, 50%)"] {
            assert_eq!(read(t), Some([255, 170, 0]), "{t}");
        }
        assert_eq!((read("orange"), read("nope"), read("rgb(300,0,0)")), (Some([255, 165, 0]), None, None));
        for n in (0..0xffffffu32).step_by(4999) {
            let c = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
            let [h, s, l] = hsl(c);
            assert_eq!(from_hsl(h, s, l), c);
        }
        assert!((contrast([0; 3], [255; 3]) - 21.0).abs() < 1e-9 && (contrast([0x77; 3], [255; 3]) - 4.478).abs() < 0.01);
        assert_eq!(cmyk([255, 0, 0]), [0.0, 1.0, 1.0, 0.0]);
        let mut px = [255u8, 0, 0, 255].repeat(300);
        px.extend([0u8, 0, 255, 255].repeat(100));
        assert_eq!(main_colours(&px, 5), [[255, 0, 0], [0, 0, 255]]);
    }
}
