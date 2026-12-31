//! Words, lines and letters.

pub struct Count {
    pub letters: usize,
    pub without_spaces: usize,
    pub words: usize,
    pub sentences: usize,
    pub lines: usize,
    pub paragraphs: usize,
    /// Seconds to read it silently and aloud.
    pub read: usize,
    pub speak: usize,
}

pub fn count(t: &str) -> Count {
    let words = t.split_whitespace().filter(|w| w.chars().any(char::is_alphanumeric)).count();
    let ends: Vec<char> = t.chars().collect();
    let sentences = (0..ends.len()).filter(|i| ".!?…。".contains(ends[*i]) && ends.get(i + 1).is_none_or(|c| c.is_whitespace() || "\"'”’)".contains(*c))).count();
    let lines = if t.is_empty() { 0 } else { t.split('\n').count() };
    let paragraphs = t.replace('\r', "").split("\n\n").filter(|p| !p.trim().is_empty()).count();
    let tail = t.trim_end().chars().last().is_some_and(|c| c.is_alphanumeric()) as usize;
    Count {
        letters: t.chars().filter(|c| !"\r\n".contains(*c)).count(),
        without_spaces: t.chars().filter(|c| !c.is_whitespace()).count(),
        words,
        sentences: sentences + tail,
        lines,
        paragraphs,
        read: words * 60 / 230,
        speak: words * 60 / 140,
    }
}

/// The words used most, longest first among equals.
pub fn frequent(t: &str, top: usize) -> Vec<(String, usize)> {
    let mut m = std::collections::HashMap::new();
    for w in t.split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '’')).filter(|w| w.chars().count() > 3) {
        *m.entry(w.to_lowercase()).or_insert(0) += 1;
    }
    let mut v: Vec<_> = m.into_iter().filter(|x| x.1 > 1).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v.truncate(top);
    v
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Case {
    Upper, Lower, Title, Sentence, Swap, Camel, Pascal, Snake, Kebab,
}
pub const CASES: [(Case, &str); 9] = [
    (Case::Upper, "UPPER CASE"), (Case::Lower, "lower case"), (Case::Title, "Every Word"), (Case::Sentence, "First word of a sentence"), (Case::Swap, "sWAP"),
    (Case::Camel, "camelCase"), (Case::Pascal, "PascalCase"), (Case::Snake, "snake_case"), (Case::Kebab, "kebab-case"),
];

fn capital(w: &str) -> String {
    let mut c = w.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase())
}
/// The words of a name, also of one like `someOtherName`.
fn parts(line: &str) -> Vec<String> {
    let c: Vec<char> = line.chars().collect();
    let mut out = vec![String::new()];
    for (i, k) in c.iter().enumerate() {
        if !k.is_alphanumeric() {
            if *k != '\'' && *k != '’' {
                out.push(String::new());
            }
            continue;
        }
        let new = k.is_uppercase() && i > 0 && (c[i - 1].is_lowercase() || c[i - 1].is_numeric() || c[i - 1].is_uppercase() && c.get(i + 1).is_some_and(|n| n.is_lowercase()));
        if new {
            out.push(String::new());
        }
        out.last_mut().unwrap().push(*k);
    }
    out.retain(|w| !w.is_empty());
    out
}

pub fn case(t: &str, to: Case) -> String {
    let join = |f: &dyn Fn(Vec<String>) -> String| t.split('\n').map(|l| f(parts(l))).collect::<Vec<_>>().join("\n");
    let low = |w: Vec<String>, by: &str| w.iter().map(|w| w.to_lowercase()).collect::<Vec<_>>().join(by);
    let pascal = |w: Vec<String>| w.iter().map(|w| capital(w)).collect::<String>();
    match to {
        Case::Upper => t.to_uppercase(),
        Case::Lower => t.to_lowercase(),
        Case::Swap => t.chars().flat_map(|c| if c.is_uppercase() { c.to_lowercase().collect::<Vec<_>>() } else { c.to_uppercase().collect() }).collect(),
        Case::Title => {
            let mut inside = false;
            t.chars().flat_map(|c| {
                let start = !inside;
                inside = c.is_alphanumeric() || inside && (c == '\'' || c == '’');
                if start { c.to_uppercase().collect::<Vec<_>>() } else { c.to_lowercase().collect() }
            }).collect()
        }
        Case::Sentence => {
            let mut start = true;
            t.chars().flat_map(|c| {
                let up = start && c.is_alphabetic();
                if c.is_alphanumeric() {
                    start = false;
                } else if ".!?\n".contains(c) {
                    start = true;
                }
                if up { c.to_uppercase().collect::<Vec<_>>() } else { c.to_lowercase().collect() }
            }).collect()
        }
        Case::Camel => join(&|mut w| {
            let first = if w.is_empty() { String::new() } else { w.remove(0).to_lowercase() };
            first + &pascal(w)
        }),
        Case::Pascal => join(&pascal),
        Case::Snake => join(&|w| low(w, "_")),
        Case::Kebab => join(&|w| low(w, "-")),
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lines {
    Sort, Down, ByNumber, ByLength, Reverse, Unique, Trim, NoEmpty, Number, Join, Shuffle,
}
pub const LINES: [(Lines, &str); 11] = [
    (Lines::Sort, "Sort A to Z"), (Lines::Down, "Sort Z to A"), (Lines::ByNumber, "Sort by number"), (Lines::ByLength, "Sort by length"), (Lines::Reverse, "Turn the order around"), (Lines::Shuffle, "Shuffle"),
    (Lines::Unique, "Remove doubles"), (Lines::NoEmpty, "Remove empty lines"), (Lines::Trim, "Tidy spaces"), (Lines::Number, "Number them"), (Lines::Join, "Join into one line"),
];

/// Sorts words as people do: case does not matter, and 2 comes before 10.
pub fn natural(a: &str, b: &str) -> std::cmp::Ordering {
    let key = |t: &str| {
        let mut out: Vec<(bool, u128, String)> = vec![];
        for c in t.to_lowercase().chars() {
            match (c.to_digit(10), out.last_mut()) {
                (Some(d), Some(l)) if !l.0 && l.1 < u128::MAX / 100 => l.1 = l.1 * 10 + d as u128,
                (Some(d), _) => out.push((false, d as u128, String::new())),
                (None, Some(l)) if l.0 => l.2.push(c),
                _ => out.push((true, 0, c.into())),
            }
        }
        out
    };
    key(a).cmp(&key(b)).then_with(|| a.cmp(b))
}

pub fn lines(t: &str, what: Lines) -> String {
    let t = t.replace('\r', "");
    let end = if t.ends_with('\n') { "\n" } else { "" };
    let mut l: Vec<String> = t.strip_suffix('\n').unwrap_or(&t).split('\n').map(String::from).collect();
    match what {
        Lines::Sort => l.sort_by(|a, b| natural(a, b)),
        Lines::Down => l.sort_by(|a, b| natural(b, a)),
        Lines::ByNumber => {
            let n = |t: &String| t.split(|c: char| !(c.is_ascii_digit() || ".-,".contains(c))).find_map(super::number).unwrap_or(f64::MAX);
            l.sort_by(|a, b| n(a).total_cmp(&n(b)));
        }
        Lines::ByLength => l.sort_by_key(|x| x.chars().count()),
        Lines::Reverse => l.reverse(),
        Lines::Shuffle => super::chance::shuffle(&mut l),
        Lines::Unique => {
            let mut seen = std::collections::HashSet::new();
            l.retain(|x| seen.insert(x.clone()));
        }
        Lines::Trim => l.iter_mut().for_each(|x| *x = x.split_whitespace().collect::<Vec<_>>().join(" ")),
        Lines::NoEmpty => l.retain(|x| !x.trim().is_empty()),
        Lines::Number => l.iter_mut().enumerate().for_each(|(i, x)| *x = format!("{}. {x}", i + 1)),
        Lines::Join => return l.iter().map(|x| x.trim()).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" "),
    }
    l.join("\n") + end
}

/// Finds or replaces; the plain way or with a pattern.
pub struct Hunt {
    pub count: usize,
    pub result: String,
    /// Where the finds are, in bytes.
    pub places: Vec<(usize, usize)>,
}
pub fn hunt(t: &str, what: &str, with: &str, pattern: bool, same_case: bool) -> Result<Hunt, String> {
    if what.is_empty() {
        return Ok(Hunt { count: 0, result: t.into(), places: vec![] });
    }
    let p = if pattern { what.to_string() } else { regex::escape(what) };
    let r = regex::RegexBuilder::new(&p).case_insensitive(!same_case).multi_line(true).size_limit(1 << 22).build()
        .map_err(|e| format!("This pattern has a mistake: {}", e.to_string().lines().last().unwrap_or_default().trim_start_matches("error: ")))?;
    let places: Vec<_> = r.find_iter(t).map(|m| (m.start(), m.end())).collect();
    let result = if pattern { r.replace_all(t, with) } else { r.replace_all(t, regex::NoExpand(with)) }.into_owned();
    Ok(Hunt { count: places.len(), result, places })
}

const LOREM: &str = "lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor incididunt ut labore et dolore magna aliqua ut enim ad minim veniam quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur excepteur sint occaecat cupidatat non proident sunt in culpa qui officia deserunt mollit anim id est laborum";
/// Text without meaning, to fill a page.
pub fn lorem(paragraphs: usize, sentences: usize) -> String {
    let words: Vec<&str> = LOREM.split(' ').collect();
    let mut at = 0;
    let mut next = |n: usize| {
        let s: Vec<&str> = (0..n).map(|i| words[(at + i) % words.len()]).collect();
        at += n;
        capital(&s.join(" ")) + "."
    };
    (0..paragraphs).map(|p| (0..sentences).map(|s| next(if p + s == 0 { 19 } else { 7 + (p * 5 + s * 3) % 9 })).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn words_and_letters() {
        let c = count("Hello, world! It's 3.5 km.\n\nNew one");
        assert_eq!((c.words, c.sentences, c.lines, c.paragraphs), (7, 3, 3, 2));
        assert_eq!(count("").words + count("").lines + count("").sentences, 0);
        for (to, want) in [(Case::Title, "It's My Http Server 2"), (Case::Sentence, "It's my http server 2"), (Case::Camel, "itsMyHttpServer2"), (Case::Snake, "its_my_http_server_2"), (Case::Kebab, "its-my-http-server-2"), (Case::Swap, "IT'S MY http sERVER 2")] {
            assert_eq!(case("it's my HTTP Server 2", to), want);
        }
        assert_eq!(case("someHTTPServer", Case::Snake), "some_http_server");
        assert_eq!(case("one. two", Case::Sentence), "One. Two");
        assert_eq!(frequent("apple pear Apple banana pear apple", 2), [("apple".to_string(), 3), ("pear".to_string(), 2)]);
    }
    #[test]
    fn lines_in_order() {
        assert_eq!(lines("file10\nFile2\nfile1\n", Lines::Sort), "file1\nFile2\nfile10\n");
        assert_eq!(lines("a 10\nb 9.5\nc", Lines::ByNumber), "b 9.5\na 10\nc");
        assert_eq!(lines("x\ny\nx", Lines::Unique), "x\ny");
        assert_eq!(lines("  a   b \n\n c", Lines::Join), "a   b c");
        assert_eq!(lines(" a   b ", Lines::Trim), "a b");
        let s = lines("1\n2\n3\n4", Lines::Shuffle);
        assert_eq!(lines(&s, Lines::Sort), "1\n2\n3\n4");
    }
    #[test]
    fn finding() {
        let h = hunt("A.b a.B axb", "a.b", "$1", false, false).unwrap();
        assert_eq!((h.count, h.result.as_str()), (2, "$1 $1 axb"));
        assert_eq!(hunt("2024-05", r"(\d+)-(\d+)", "$2/$1", true, true).unwrap().result, "05/2024");
        assert!(hunt("x", "(", "", true, true).is_err());
        assert!(lorem(2, 3).starts_with("Lorem ipsum dolor sit amet") && lorem(2, 3).split("\n\n").count() == 2);
    }
}
