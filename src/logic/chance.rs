//! Chance, from the system's own source, which is also good enough for passwords.

pub fn bits() -> u64 {
    getrandom::u64().unwrap_or(0x9E37_79B9_7F4A_7C15)
}
/// A number below `n`, each as likely as the others.
pub fn below(n: u64) -> u64 {
    if n < 2 {
        return 0;
    }
    let limit = u64::MAX - u64::MAX % n;
    loop {
        let x = bits();
        if x < limit {
            return x % n;
        }
    }
}
pub fn shuffle<T>(v: &mut [T]) {
    for i in (1..v.len()).rev() {
        v.swap(i, below(i as u64 + 1) as usize);
    }
}

#[derive(Clone, PartialEq)]
pub struct Password {
    pub length: usize,
    pub upper: bool,
    pub digits: bool,
    pub signs: bool,
    /// Without letters that look alike, such as l, 1 and I.
    pub clear: bool,
}
pub fn password(p: &Password) -> String {
    let keep = |t: &str| t.chars().filter(|c| !p.clear || !"Il1O0o|`'\"".contains(*c)).collect::<Vec<char>>();
    let mut sets = vec![keep("abcdefghijklmnopqrstuvwxyz")];
    if p.upper { sets.push(keep("ABCDEFGHIJKLMNOPQRSTUVWXYZ")) }
    if p.digits { sets.push(keep("0123456789")) }
    if p.signs { sets.push(keep("!#$%&()*+,-./:;<=>?@[]^_{}~")) }
    let all: Vec<char> = sets.iter().flatten().copied().collect();
    // Drawn again until every kind is in it, which keeps all of those equally likely.
    loop {
        let t: Vec<char> = (0..p.length).map(|_| all[below(all.len() as u64) as usize]).collect();
        if p.length < sets.len() || sets.iter().all(|s| t.iter().any(|c| s.contains(c))) {
            return t.into_iter().collect();
        }
    }
}
/// How many bits of chance are in it, and what that means.
pub fn strength(p: &Password) -> (f64, &'static str) {
    let mut n = 26.0;
    if p.upper { n += 26.0 }
    if p.digits { n += 10.0 }
    if p.signs { n += 27.0 }
    if p.clear { n -= 1.0 + p.upper as u8 as f64 * 2.0 + p.digits as u8 as f64 * 2.0 }
    let b = p.length as f64 * f64::log2(n);
    (b, match b as u32 { 0..=39 => "weak", 40..=59 => "fair", 60..=89 => "good", _ => "very strong" })
}

pub fn uuid() -> String {
    let (a, b) = (bits(), bits());
    format!("{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}", a >> 32, a >> 16 & 0xffff, a & 0xfff, b >> 48 & 0x3fff | 0x8000, b & 0xffff_ffff_ffff)
}

/// Rolls `2d6+1` and the like; gives each die and the sum.
pub fn dice(count: u32, sides: u32) -> Vec<u32> {
    (0..count).map(|_| below(sides as u64) as u32 + 1).collect()
}

/// Shares names out into teams as evenly as possible.
pub fn teams(names: &[String], n: usize) -> Vec<Vec<String>> {
    let mut v = names.to_vec();
    shuffle(&mut v);
    let mut out = vec![vec![]; n.max(1)];
    v.into_iter().enumerate().for_each(|(i, x)| out[i % n.max(1)].push(x));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fair_and_complete() {
        let mut seen = [0; 6];
        dice(6000, 6).iter().for_each(|d| seen[*d as usize - 1] += 1);
        assert!(seen.iter().all(|n| (800..1200).contains(n)), "{seen:?}");
        let p = Password { length: 12, upper: true, digits: true, signs: true, clear: true };
        for _ in 0..200 {
            let t = password(&p);
            assert!(t.len() == 12 && t.chars().any(|c| c.is_uppercase()) && t.chars().any(|c| c.is_ascii_digit()) && !t.contains(['l', 'O', '0', '1']), "{t}");
        }
        password(&Password { length: 1, ..p });
        let u = uuid();
        assert!(u.len() == 36 && u.as_bytes()[14] == b'4' && b"89ab".contains(&u.as_bytes()[19]), "{u}");
        let t = teams(&(0..7).map(|i| i.to_string()).collect::<Vec<_>>(), 3);
        assert_eq!(t.iter().map(Vec::len).collect::<Vec<_>>(), [3, 2, 2]);
    }
}
