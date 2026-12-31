//! Days, clocks and other time.

use chrono::{DateTime, Datelike, Duration, Local, Months, NaiveDate, TimeZone, Utc, Weekday};
use chrono_tz::Tz;

pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

/// Years, months and days between two dates, the earlier one first.
pub fn apart(a: NaiveDate, b: NaiveDate) -> (u32, u32, u32) {
    let (a, b) = (a.min(b), a.max(b));
    let mut months = (b.year() - a.year()) * 12 + b.month() as i32 - a.month() as i32;
    let at = |m: i32| a.checked_add_months(Months::new(m.max(0) as u32)).unwrap_or(a);
    if at(months) > b {
        months -= 1;
    }
    (months as u32 / 12, months as u32 % 12, (b - at(months)).num_days() as u32)
}
/// Days from Monday to Friday, both ends included.
pub fn working_days(a: NaiveDate, b: NaiveDate) -> i64 {
    let (a, b) = (a.min(b), a.max(b));
    let days = (b - a).num_days() + 1;
    let first = a.weekday().num_days_from_monday() as i64;
    days / 7 * 5 + (0..days % 7).filter(|i| (first + i) % 7 < 5).count() as i64
}
pub fn add(a: NaiveDate, days: i64, months: i32) -> Option<NaiveDate> {
    let m = Months::new(months.unsigned_abs());
    let a = if months < 0 { a.checked_sub_months(m) } else { a.checked_add_months(m) }?;
    a.checked_add_signed(Duration::try_days(days)?)
}
pub fn long(d: NaiveDate) -> String {
    d.format("%A, %-d %B %Y").to_string()
}
/// The next time that a birthday comes round, and which one it is.
pub fn birthday(born: NaiveDate, now: NaiveDate) -> Option<(NaiveDate, i32)> {
    (now.year()..now.year() + 2).filter_map(|y| {
        // Somebody born on 29 February celebrates on 1 March in other years.
        let d = NaiveDate::from_ymd_opt(y, born.month(), born.day()).or_else(|| NaiveDate::from_ymd_opt(y, 3, 1))?;
        (d >= now).then_some((d, y - born.year()))
    }).next()
}
pub fn week(d: NaiveDate) -> u32 {
    d.iso_week().week()
}

/// Cities for the world clock. Any other name of a time zone works as well.
pub const CITIES: [(&str, &str); 40] = [
    ("Honolulu", "Pacific/Honolulu"), ("Anchorage", "America/Anchorage"), ("Los Angeles", "America/Los_Angeles"), ("Vancouver", "America/Vancouver"), ("Denver", "America/Denver"), ("Mexico City", "America/Mexico_City"),
    ("Chicago", "America/Chicago"), ("New York", "America/New_York"), ("Toronto", "America/Toronto"), ("Montreal", "America/Toronto"), ("Halifax", "America/Halifax"), ("São Paulo", "America/Sao_Paulo"), ("Buenos Aires", "America/Argentina/Buenos_Aires"),
    ("Reykjavik", "Atlantic/Reykjavik"), ("London", "Europe/London"), ("Lisbon", "Europe/Lisbon"), ("Paris", "Europe/Paris"), ("Madrid", "Europe/Madrid"), ("Berlin", "Europe/Berlin"), ("Zurich", "Europe/Zurich"), ("Rome", "Europe/Rome"),
    ("Stockholm", "Europe/Stockholm"), ("Athens", "Europe/Athens"), ("Kyiv", "Europe/Kyiv"), ("Istanbul", "Europe/Istanbul"), ("Cairo", "Africa/Cairo"), ("Lagos", "Africa/Lagos"), ("Johannesburg", "Africa/Johannesburg"), ("Nairobi", "Africa/Nairobi"),
    ("Dubai", "Asia/Dubai"), ("Karachi", "Asia/Karachi"), ("Mumbai", "Asia/Kolkata"), ("Bangkok", "Asia/Bangkok"), ("Singapore", "Asia/Singapore"), ("Hong Kong", "Asia/Hong_Kong"), ("Shanghai", "Asia/Shanghai"), ("Seoul", "Asia/Seoul"),
    ("Tokyo", "Asia/Tokyo"), ("Sydney", "Australia/Sydney"), ("Auckland", "Pacific/Auckland"),
];
pub struct Clock {
    pub time: String,
    pub day: String,
    /// Hours ahead of here.
    pub ahead: f64,
    pub night: bool,
}
pub fn clock(zone: &str, at: DateTime<Utc>) -> Option<Clock> {
    use chrono::{Offset, Timelike};
    let z: Tz = zone.parse().ok()?;
    let t = at.with_timezone(&z);
    let here = at.with_timezone(&Local);
    let ahead = (t.offset().fix().local_minus_utc() - here.offset().fix().local_minus_utc()) as f64 / 3600.0;
    let day = match (t.date_naive() - here.date_naive()).num_days() { 0 => "today", 1 => "tomorrow", -1 => "yesterday", _ => "" };
    Some(Clock { time: t.format("%H:%M:%S").to_string(), day: format!("{}{}{day}", t.format("%a %-d %b"), if day.is_empty() { "" } else { ", " }), ahead, night: !(7..20).contains(&t.hour()) })
}

/// Seconds since 1970, or thousandths of them, as a date here.
pub fn from_unix(n: i64) -> Option<(String, String)> {
    let secs = if n.abs() > 100_000_000_000 { n / 1000 } else { n };
    let t = Utc.timestamp_opt(secs, 0).single()?;
    Some((t.with_timezone(&Local).format("%Y-%m-%d %H:%M:%S").to_string(), t.format("%Y-%m-%d %H:%M:%S").to_string()))
}

/// 3725 is 1:02:05.
pub fn span(secs: f64) -> String {
    let s = secs.max(0.0).floor() as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{:02}:{:02}", s / 60, s % 60) }
}

/// The days of a month in rows from Monday to Sunday, with the days around it.
pub fn month(y: i32, m: u32) -> Vec<NaiveDate> {
    let Some(first) = NaiveDate::from_ymd_opt(y, m, 1) else { return vec![] };
    let start = first.week(Weekday::Mon).first_day();
    (0..42).map(|i| start + Duration::days(i)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn d(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }
    #[test]
    fn dates() {
        assert_eq!(apart(d(2024, 1, 31), d(2024, 3, 1)), (0, 1, 1));
        assert_eq!(apart(d(2000, 2, 29), d(2025, 2, 28)), (25, 0, 0));
        assert_eq!(apart(d(2025, 5, 5), d(2024, 5, 4)), (1, 0, 1));
        assert_eq!((working_days(d(2024, 6, 3), d(2024, 6, 9)), working_days(d(2024, 6, 8), d(2024, 6, 9)), working_days(d(2024, 6, 7), d(2024, 6, 17))), (5, 0, 7));
        assert_eq!(add(d(2024, 1, 31), 1, 1), Some(d(2024, 3, 1)));
        assert_eq!(add(d(2024, 3, 31), 0, -1), Some(d(2024, 2, 29)));
        assert_eq!(birthday(d(2000, 2, 29), d(2025, 1, 1)), Some((d(2025, 3, 1), 25)));
        assert_eq!(birthday(d(2000, 1, 1), d(2025, 6, 1)), Some((d(2026, 1, 1), 26)));
        assert_eq!((week(d(2024, 12, 30)), week(d(2021, 1, 1))), (1, 53));
        assert_eq!((span(3725.9), span(59.0)), ("1:02:05".into(), "00:59".into()));
        assert_eq!(from_unix(86400).unwrap().1, "1970-01-02 00:00:00");
        assert_eq!(from_unix(1_700_000_000_000).unwrap().1, "2023-11-14 22:13:20");
        assert!(from_unix(i64::MAX).is_none() || from_unix(i64::MIN).is_none());
        assert_eq!(month(2024, 6)[0], d(2024, 5, 27));
    }
    #[test]
    fn every_city_has_a_clock() {
        let at = Utc.with_ymd_and_hms(2024, 7, 1, 12, 0, 0).unwrap();
        CITIES.iter().for_each(|c| assert!(clock(c.1, at).is_some(), "{}", c.0));
        assert_eq!(clock("Asia/Kolkata", at).unwrap().time, "17:30:00");
        assert_eq!(clock("Europe/London", at).unwrap().time, "13:00:00");
        assert!(clock("Nowhere", at).is_none());
    }
}
