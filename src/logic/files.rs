//! Helpers for the files of a computer: new names for many, doubles, and what takes up space.

use sha2::Digest;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

#[derive(Clone, Default, PartialEq)]
pub struct Rule {
    pub find: String,
    pub with: String,
    pub before: String,
    pub after: String,
    pub number: bool,
    pub start: u32,
    pub lower: bool,
}

/// New names for files, in their order. The ending stays as it is.
pub fn names(old: &[String], r: &Rule) -> Vec<String> {
    let width = (r.start as usize + old.len()).to_string().len().max(2);
    old.iter().enumerate().map(|(i, name)| {
        let (stem, ext) = match name.rfind('.') { Some(d) if d > 0 => name.split_at(d), _ => (name.as_str(), "") };
        let mut s = if r.find.is_empty() { stem.to_string() } else { stem.replace(&r.find, &r.with) };
        if r.lower {
            s = s.to_lowercase();
        }
        let n = if r.number { format!("{:0width$}", r.start as usize + i) } else { String::new() };
        format!("{}{s}{}{n}{ext}", r.before, r.after)
    }).collect()
}
/// Why these names cannot be given, if so.
pub fn problem(folder: &Path, old: &[String], new: &[String]) -> Option<String> {
    let low = |t: &String| t.to_lowercase();
    let mine: std::collections::HashSet<String> = old.iter().map(low).collect();
    let mut seen = std::collections::HashSet::new();
    for n in new {
        if n.trim().is_empty() || n.starts_with('.') && !old.contains(n) || n.ends_with([' ', '.']) {
            return Some(format!("“{n}” cannot be a name"));
        }
        if let Some(c) = n.chars().find(|c| "\\/:*?\"<>|".contains(*c) || c.is_control()) {
            return Some(format!("A name cannot have “{c}” in it"));
        }
        if !seen.insert(low(n)) {
            return Some(format!("Two files would be called “{n}”"));
        }
        if !mine.contains(&low(n)) && folder.join(n).exists() {
            return Some(format!("There already is a file called “{n}”"));
        }
    }
    None
}
/// Renames in two steps, so that files can also swap names. Undoes everything if one fails.
pub fn rename(folder: &Path, old: &[String], new: &[String]) -> Result<usize, String> {
    if let Some(p) = problem(folder, old, new) {
        return Err(p);
    }
    let pairs: Vec<_> = old.iter().zip(new).filter(|(a, b)| a != b).enumerate().map(|(i, (a, b))| (folder.join(a), folder.join(format!(".hexatools-{}-{i}", std::process::id())), folder.join(b))).collect();
    let mut done: Vec<(&Path, &Path)> = vec![];
    let steps = pairs.iter().map(|p| (&*p.0, &*p.1)).chain(pairs.iter().map(|p| (&*p.1, &*p.2)));
    for (a, b) in steps {
        let r = if b.exists() { Err("another file got in the way".to_string()) } else { std::fs::rename(a, b).map_err(|e| e.to_string()) };
        if let Err(e) = r {
            done.iter().rev().for_each(|(a, b)| _ = std::fs::rename(b, a));
            return Err(format!("Nothing was renamed: {e}"));
        }
        done.push((a, b));
    }
    Ok(pairs.len())
}

/// Goes through a folder and all inside it. Links are not followed.
fn walk(dir: &Path, stop: &AtomicBool, each: &mut dyn FnMut(PathBuf, u64, std::time::SystemTime)) {
    let mut left = vec![dir.to_path_buf()];
    while let Some(d) = left.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            if stop.load(Relaxed) {
                return;
            }
            let Ok(m) = std::fs::symlink_metadata(e.path()) else { continue };
            if is_link(&m) {
                continue;
            }
            if m.is_dir() { left.push(e.path()) } else if m.is_file() { each(e.path(), m.len(), m.modified().unwrap_or(std::time::UNIX_EPOCH)) }
        }
    }
}
fn is_link(m: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // Also junctions, and files of a cloud that are not here: reading those would download them.
        if m.file_attributes() & (0x400 | 0x1000 | 0x400000) != 0 {
            return true;
        }
    }
    m.file_type().is_symlink()
}

pub struct Same {
    pub size: u64,
    /// The oldest first.
    pub files: Vec<PathBuf>,
}
/// Files with exactly the same content, the largest first.
pub fn doubles(dir: &Path, stop: &AtomicBool, seen: &AtomicU64) -> Vec<Same> {
    let mut by_size: HashMap<u64, Vec<(PathBuf, std::time::SystemTime)>> = HashMap::new();
    walk(dir, stop, &mut |p, n, t| {
        seen.fetch_add(1, Relaxed);
        if n > 0 {
            by_size.entry(n).or_default().push((p, t));
        }
    });
    let mut out = vec![];
    for (size, files) in by_size.into_iter().filter(|x| x.1.len() > 1) {
        // The start tells most of them apart without reading everything.
        for few in [true, false].iter().try_fold(vec![files], |groups, start| {
            let mut next = vec![];
            for g in groups {
                let mut m: HashMap<Vec<u8>, Vec<_>> = HashMap::new();
                for f in g {
                    if stop.load(Relaxed) {
                        return None;
                    }
                    if let Some(h) = hash(&f.0, *start, stop) {
                        m.entry(h).or_default().push(f);
                    }
                }
                next.extend(m.into_values().filter(|g| g.len() > 1));
            }
            Some(next)
        }).unwrap_or_default() {
            let mut few = few;
            few.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
            out.push(Same { size, files: few.into_iter().map(|f| f.0).collect() });
        }
        if stop.load(Relaxed) {
            break;
        }
    }
    out.sort_by_key(|s| std::cmp::Reverse(s.size * (s.files.len() as u64 - 1)));
    out
}
pub fn hash(p: &Path, start: bool, stop: &AtomicBool) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut f = std::fs::File::open(p).ok()?;
    let mut h = sha2::Sha256::new();
    let mut b = vec![0; if start { 1 << 14 } else { 1 << 20 }];
    loop {
        let n = f.read(&mut b).ok()?;
        h.update(&b[..n]);
        if n == 0 || start {
            return Some(h.finalize().to_vec());
        }
        if stop.load(Relaxed) {
            return None;
        }
    }
}
/// Whether two files are the same right now, byte for byte.
pub fn equal(a: &Path, b: &Path) -> bool {
    let go = AtomicBool::new(false);
    a != b && matches!((hash(a, false, &go), hash(b, false, &go)), (Some(x), Some(y)) if x == y)
}

pub struct Part {
    pub path: PathBuf,
    pub size: u64,
    pub files: u64,
    pub folder: bool,
}
/// What is in a folder and how much space each part takes, the largest first.
pub fn sizes(dir: &Path, stop: &AtomicBool, seen: &AtomicU64) -> Result<Vec<Part>, String> {
    let rd = std::fs::read_dir(dir).map_err(|e| format!("This folder cannot be read ({e})"))?;
    let mut out = vec![];
    for e in rd.flatten() {
        let Ok(m) = std::fs::symlink_metadata(e.path()) else { continue };
        if is_link(&m) {
            continue;
        }
        let mut p = Part { path: e.path(), size: m.len(), files: 1, folder: m.is_dir() };
        if p.folder {
            (p.size, p.files) = (0, 0);
            walk(&p.path, stop, &mut |_, n, _| {
                p.size += n;
                p.files += 1;
                seen.fetch_add(1, Relaxed);
            });
        }
        out.push(p);
    }
    out.sort_by_key(|p| std::cmp::Reverse(p.size));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn folder(name: &str) -> PathBuf {
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/tmp").join(name);
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("sub")).unwrap();
        d
    }
    fn own(t: &[&str]) -> Vec<String> {
        t.iter().map(|x| x.to_string()).collect()
    }
    #[test]
    fn many_new_names() {
        let old = own(&["IMG_1.JPG", "IMG_2.JPG", ".hidden", "none"]);
        let r = Rule { find: "IMG_".into(), with: "Trip ".into(), after: "-".into(), number: true, start: 9, ..Default::default() };
        assert_eq!(names(&old, &r), ["Trip 1-09.JPG", "Trip 2-10.JPG", ".hidden-11", "none-12"]);
        let d = folder("rename");
        ["a.txt", "b.txt", "c.txt"].iter().for_each(|n| std::fs::write(d.join(n), n).unwrap());
        assert!(rename(&d, &own(&["a.txt"]), &own(&["c.txt"])).unwrap_err().contains("already"));
        assert!(rename(&d, &own(&["a.txt", "b.txt"]), &own(&["x", "X"])).is_err());
        assert!(rename(&d, &own(&["a.txt"]), &own(&["../x"])).is_err());
        assert_eq!(rename(&d, &own(&["a.txt", "b.txt"]), &own(&["b.txt", "a.txt"])), Ok(2));
        assert_eq!(std::fs::read_to_string(d.join("a.txt")).unwrap(), "b.txt");
        // One that is gone: the other one keeps its name.
        assert!(rename(&d, &own(&["a.txt", "gone"]), &own(&["new", "new2"])).is_err());
        assert!(d.join("a.txt").exists() && !d.join("new").exists());
    }
    #[test]
    fn doubles_and_sizes() {
        let d = folder("doubles");
        let big = vec![7u8; 50_000];
        let mut other = big.clone();
        other[49_999] = 8;
        std::fs::write(d.join("one"), &big).unwrap();
        std::fs::write(d.join("sub/two"), &big).unwrap();
        std::fs::write(d.join("three"), &other).unwrap();
        std::fs::write(d.join("empty1"), "").unwrap();
        std::fs::write(d.join("empty2"), "").unwrap();
        let (stop, seen) = (AtomicBool::new(false), AtomicU64::new(0));
        let s = doubles(&d, &stop, &seen);
        assert_eq!((s.len(), s[0].files.len(), s[0].size, seen.load(Relaxed)), (1, 2, 50_000, 5));
        assert!(equal(&d.join("one"), &d.join("sub/two")) && !equal(&d.join("one"), &d.join("three")) && !equal(&d.join("one"), &d.join("one")));
        let z = sizes(&d, &stop, &seen).unwrap();
        assert_eq!(z.len(), 5);
        assert!(z.iter().any(|p| p.folder && p.size == 50_000 && p.files == 1));
        assert!(sizes(&d.join("no"), &stop, &seen).is_err());
    }
}
