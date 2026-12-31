//! Habits: on which days each was kept.

use chrono::{Datelike, Duration, NaiveDate};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Habit {
    pub name: String,
    pub days: BTreeSet<NaiveDate>,
}
impl Habit {
    pub fn flip(&mut self, d: NaiveDate) {
        if !self.days.remove(&d) {
            self.days.insert(d);
        }
    }
    /// Days in a row until now. Today does not break the row before it is over.
    pub fn row(&self, today: NaiveDate) -> usize {
        let mut d = if self.days.contains(&today) { today } else { today - Duration::days(1) };
        let mut n = 0;
        while self.days.contains(&d) {
            n += 1;
            d -= Duration::days(1);
        }
        n
    }
    pub fn best(&self) -> usize {
        let (mut best, mut n, mut last) = (0, 0, None);
        for d in &self.days {
            n = if last == Some(*d - Duration::days(1)) { n + 1 } else { 1 };
            best = best.max(n);
            last = Some(*d);
        }
        best
    }
}
/// The seven days from Monday on.
pub fn week(of: NaiveDate) -> [NaiveDate; 7] {
    let first = of - Duration::days(of.weekday().num_days_from_monday() as i64);
    std::array::from_fn(|i| first + Duration::days(i as i64))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_in_a_row() {
        let d = |n| NaiveDate::from_ymd_opt(2026, 12, 25).unwrap() + Duration::days(n);
        let mut h = Habit { name: "Read".into(), days: [0, 1, 2, 5, 6].map(d).into() };
        // Today is not over yet, but a missed yesterday counts.
        assert_eq!((h.row(d(6)), h.row(d(7)), h.row(d(8)), h.best()), (2, 2, 0, 3));
        h.flip(d(3));
        h.flip(d(4));
        assert_eq!((h.row(d(6)), h.best()), (7, 7));
        h.flip(d(4));
        assert_eq!(h.best(), 4);
        assert_eq!(week(d(6))[0], NaiveDate::from_ymd_opt(2026, 12, 28).unwrap());
    }
}
