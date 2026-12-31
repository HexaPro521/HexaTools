//! Reads and works out a calculation such as `2(3+4)^2 + sin 30 - 10%`.

pub struct Calc<'a> {
    text: Vec<char>,
    at: usize,
    depth: u32,
    degrees: bool,
    /// The last result.
    ans: f64,
    names: &'a [(String, f64)],
}

type Out<T = f64> = Result<T, String>;

pub fn run(text: &str, degrees: bool, ans: f64, names: &[(String, f64)]) -> Out {
    let mut c = Calc { text: text.chars().collect(), at: 0, depth: 0, degrees, ans, names };
    let x = c.sum()?;
    match c.peek() {
        None => Ok(x),
        Some(')') => Err("There is one ) too many".into()),
        Some(k) => Err(format!("“{k}” does not belong here")),
    }
}

/// `rate = 1.2` gives a name to a value.
pub fn line(text: &str, degrees: bool, ans: f64, names: &mut Vec<(String, f64)>) -> Out {
    if let Some((name, rest)) = text.split_once('=') {
        let name = name.trim().to_lowercase();
        if name.is_empty() || !name.chars().all(|c| c.is_alphabetic() || c == '_') {
            return Err("A name has only letters".into());
        }
        if constant(&name).is_some() || function(&name, 1.0, true).is_some() || name == "ans" || name == "mod" {
            return Err(format!("“{name}” already means something"));
        }
        let x = run(rest, degrees, ans, names)?;
        names.retain(|n| n.0 != name);
        names.push((name, x));
        return Ok(x);
    }
    run(text, degrees, ans, names)
}

fn constant(n: &str) -> Option<f64> {
    Some(match n {
        "pi" | "π" => std::f64::consts::PI,
        "tau" => std::f64::consts::TAU,
        "e" => std::f64::consts::E,
        "phi" => 1.618_033_988_749_895,
        _ => return None,
    })
}

pub const FUNCTIONS: [&str; 20] = ["sqrt", "cbrt", "abs", "round", "floor", "ceil", "sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "ln", "log", "log2", "exp", "sign"];

fn function(n: &str, x: f64, degrees: bool) -> Option<f64> {
    let to = |x: f64| if degrees { x.to_radians() } else { x };
    let from = |x: f64| if degrees { x.to_degrees() } else { x };
    // Half a turn has to give exactly 0, which rounding would spoil.
    let clean = |x: f64| if x.abs() < 1e-15 { 0.0 } else { x };
    Some(match n {
        "sqrt" | "√" => x.sqrt(),
        "cbrt" => x.cbrt(),
        "abs" => x.abs(),
        "round" => x.round(),
        "floor" => x.floor(),
        "ceil" => x.ceil(),
        "sin" => clean(to(x).sin()),
        "cos" => clean(to(x).cos()),
        "tan" => {
            let c = clean(to(x).cos());
            if c == 0.0 { f64::NAN } else { clean(to(x).sin()) / c }
        }
        "asin" => from(x.asin()),
        "acos" => from(x.acos()),
        "atan" => from(x.atan()),
        "sinh" => x.sinh(),
        "cosh" => x.cosh(),
        "tanh" => x.tanh(),
        "ln" => x.ln(),
        "log" => x.log10(),
        "log2" => x.log2(),
        "exp" => x.exp(),
        "sign" => if x == 0.0 { 0.0 } else { x.signum() },
        _ => return None,
    })
}

fn factorial(x: f64) -> Out {
    if x < 0.0 || x.fract() != 0.0 {
        return Err("! needs a whole number".into());
    }
    if x > 170.0 { Ok(f64::INFINITY) } else { Ok((1..=x as u32).map(f64::from).product()) }
}

impl Calc<'_> {
    fn peek(&mut self) -> Option<char> {
        while self.text.get(self.at).is_some_and(|c| c.is_whitespace()) {
            self.at += 1;
        }
        self.text.get(self.at).copied()
    }
    fn eat(&mut self, any: &str) -> Option<char> {
        let c = self.peek().filter(|c| any.contains(*c))?;
        self.at += 1;
        Some(c)
    }
    fn sum(&mut self) -> Out {
        self.depth += 1;
        if self.depth > 200 {
            return Err("Too many brackets".into());
        }
        let mut x = self.product()?.0;
        while let Some(c) = self.eat("+-−") {
            let (y, percent) = self.product()?;
            // 200 + 10% is 220, as on a pocket calculator.
            let y = if percent { x * y } else { y };
            x = if c == '+' { x + y } else { x - y };
        }
        self.depth -= 1;
        Ok(x)
    }
    /// Also says whether it was nothing but a percentage.
    fn product(&mut self) -> Out<(f64, bool)> {
        let (mut x, mut percent) = self.sign()?;
        loop {
            let c = match self.eat("*×·/÷:") {
                Some(c) => c,
                None if self.word("mod") => 'm',
                // 2(3) and 2pi: the sign may be left out.
                None if self.peek().is_some_and(|c| c == '(' || c == '√' || c.is_alphabetic()) => '*',
                None => return Ok((x, percent)),
            };
            percent = false;
            let y = self.sign()?.0;
            x = match c {
                '/' | '÷' | ':' | 'm' if y == 0.0 => return Err("Nothing can be divided by 0".into()),
                '/' | '÷' | ':' => x / y,
                'm' => x.rem_euclid(y),
                _ => x * y,
            };
        }
    }
    fn word(&mut self, w: &str) -> bool {
        self.peek();
        let end = self.at + w.len();
        let hit = self.text.get(self.at..end).is_some_and(|t| t.iter().collect::<String>().eq_ignore_ascii_case(w)) && !self.text.get(end).is_some_and(|c| c.is_alphanumeric());
        if hit {
            self.at = end;
        }
        hit
    }
    fn sign(&mut self) -> Out<(f64, bool)> {
        let mut minus = false;
        while let Some(c) = self.eat("+-−") {
            minus ^= c != '+';
        }
        let (x, p) = self.power()?;
        Ok((if minus { -x } else { x }, p))
    }
    fn power(&mut self) -> Out<(f64, bool)> {
        let (x, p) = self.after()?;
        if self.eat("^").is_some() || self.text.get(self.at..self.at + 2) == Some(&['*', '*']) && { self.at += 2; true } {
            self.depth += 1;
            if self.depth > 200 {
                return Err("Too many powers".into());
            }
            let y = self.sign()?.0;
            self.depth -= 1;
            return Ok((x.powf(y), false));
        }
        Ok((x, p))
    }
    fn after(&mut self) -> Out<(f64, bool)> {
        let (mut x, mut p) = (self.atom()?, false);
        while let Some(c) = self.eat("!%²³") {
            (x, p) = match c {
                '!' => (factorial(x)?, false),
                '²' => (x * x, false),
                '³' => (x * x * x, false),
                _ => (x / 100.0, true),
            };
        }
        Ok((x, p))
    }
    fn atom(&mut self) -> Out {
        let Some(c) = self.peek() else { return Err("Something is missing at the end".into()) };
        if c == '(' {
            self.at += 1;
            let x = self.sum()?;
            // The last bracket may be left open.
            if self.eat(")").is_none() && self.peek().is_some() {
                return Err("A ) is missing".into());
            }
            return Ok(x);
        }
        let from = self.at;
        if c.is_ascii_digit() || c == '.' || c == ',' {
            if c == '0' && self.text.get(from + 1).is_some_and(|c| "xXbB".contains(*c)) {
                let base = if self.text[from + 1].eq_ignore_ascii_case(&'x') { 16 } else { 2 };
                self.at += 2;
                while self.text.get(self.at).is_some_and(|c| c.is_digit(base)) {
                    self.at += 1;
                }
                let t: String = self.text[from + 2..self.at].iter().collect();
                return u64::from_str_radix(&t, base).map(|n| n as f64).map_err(|_| "This number is not complete".into());
            }
            while self.text.get(self.at).is_some_and(|c| c.is_ascii_digit() || *c == '.' || *c == ',') {
                self.at += 1;
            }
            // 3e5, but not 3e, which is 3 times e.
            let e = self.at;
            if self.text.get(e).is_some_and(|c| *c == 'e' || *c == 'E') {
                let sign = self.text.get(e + 1).is_some_and(|c| "+-".contains(*c)) as usize;
                if self.text.get(e + 1 + sign).is_some_and(|c| c.is_ascii_digit()) {
                    self.at = e + 1 + sign;
                    while self.text.get(self.at).is_some_and(|c| c.is_ascii_digit()) {
                        self.at += 1;
                    }
                }
            }
            let t: String = self.text[from..self.at].iter().collect::<String>().replace(',', ".");
            return t.parse().map_err(|_| format!("“{t}” is not a number"));
        }
        if c == '√' {
            self.at += 1;
            return Ok(self.power()?.0.sqrt());
        }
        if c.is_alphabetic() {
            while self.text.get(self.at).is_some_and(|c| c.is_alphabetic() || *c == '_') {
                self.at += 1;
            }
            let mut name: String = self.text[from..self.at].iter().collect::<String>().to_lowercase();
            if name == "log" && self.text.get(self.at) == Some(&'2') && self.text.get(self.at + 1).is_none_or(|c| !c.is_ascii_digit()) {
                self.at += 1;
                name.push('2');
            }
            if name == "ans" {
                return Ok(self.ans);
            }
            if let Some((_, x)) = self.names.iter().find(|n| n.0 == name) {
                return Ok(*x);
            }
            if let Some(x) = constant(&name) {
                return Ok(x);
            }
            if function(&name, 1.0, true).is_none() {
                return Err(format!("“{name}” is not known"));
            }
            self.depth += 1;
            if self.depth > 200 {
                return Err("Too many brackets".into());
            }
            let x = if self.peek() == Some('(') { self.atom()? } else { self.sign()?.0 };
            self.depth -= 1;
            return Ok(function(&name, x, self.degrees).unwrap_or(f64::NAN));
        }
        Err(if self.at == 0 || c != ')' { format!("“{c}” does not belong here") } else { "Something is missing before )".into() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calculations() {
        for (t, x) in [
            ("1+2*3", 7.0), ("(1+2)*3", 9.0), ("2^3^2", 512.0), ("-2^2", -4.0), ("2(3+4)", 14.0), ("200+10%", 220.0), ("200-10%", 180.0), ("50%", 0.5), ("200*10%", 20.0),
            ("5!", 120.0), ("sin 30", 0.5), ("cos(90)", 0.0), ("sin(180)", 0.0), ("sqrt(16)+1", 5.0), ("√16", 4.0), ("1,5+1.5", 3.0), ("3e2", 300.0), ("0xff", 255.0), ("0b101", 5.0),
            ("17 mod 5", 2.0), ("-7 mod 3", 2.0), ("3²", 9.0), ("log(1000)", 3.0), ("log2(8)", 3.0), ("ans+1", 43.0), ("10-4-3", 3.0), ("2**3", 8.0), ("6÷3×2", 4.0), ("abs(-3)", 3.0), ("2^-1", 0.5), ("(2+3", 5.0),
        ] {
            let got = run(t, true, 42.0, &[]).unwrap_or_else(|e| panic!("{t}: {e}"));
            assert!((got - x).abs() < 1e-9, "{t} gave {got}");
        }
        assert!((run("2pi", false, 0.0, &[]).unwrap() - std::f64::consts::TAU).abs() < 1e-12);
        for t in ["", "1+", "1/0", "foo", "(", ")", "1)", "2..3", "1 2", "(-1)!", "5 $", "0x", &"(".repeat(5000), &"2^".repeat(5000), &"sin ".repeat(5000)] {
            assert!(run(t, true, 0.0, &[]).is_err(), "{t:.20} worked");
        }
        assert!(run("tan 90", true, 0.0, &[]).unwrap().is_nan());
    }
    #[test]
    fn names_keep_values() {
        let mut n = vec![];
        assert_eq!(line("Rate = 1.5", true, 0.0, &mut n), Ok(1.5));
        assert_eq!(line("rate*2", true, 0.0, &mut n), Ok(3.0));
        assert!(line("pi = 3", true, 0.0, &mut n).is_err());
        assert!(line("2x = 3", true, 0.0, &mut n).is_err());
    }
}
