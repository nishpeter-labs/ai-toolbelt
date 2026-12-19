//! Calendar days, written as data/ writes them: "2026-12-18". Every date the site reads, counts or prints goes
//! through here.
use std::fmt;

/// A day, counted from 1 January 1970.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Day(i64);

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

impl Day {
    /// Reads "YYYY-MM-DD", or nothing for anything else, including days a month doesn't have.
    pub fn parse(iso: &str) -> Option<Self> {
        let b = iso.as_bytes();
        let digits = |r: std::ops::Range<usize>| b[r].iter().all(u8::is_ascii_digit);
        if b.len() != 10 || b[4] != b'-' || b[7] != b'-' || !digits(0..4) || !digits(5..7) || !digits(8..10) {
            return None;
        }
        let (y, m, d) = (
            iso[..4].parse().ok()?,
            iso[5..7].parse().ok()?,
            iso[8..10].parse().ok()?,
        );
        ((1..=12).contains(&m) && (1..=month_length(y, m)).contains(&d)).then(|| Self::from_ymd(y, m, d))
    }

    /// For dates data/ has already checked: reads what it can, as 1970-01-01 at worst, and never stops.
    pub fn of(iso: &str) -> Self {
        let part = |r: std::ops::Range<usize>, or: i64| iso.get(r).and_then(|t| t.parse().ok()).unwrap_or(or);
        Self::from_ymd(part(0..4, 1970), part(5..7, 1) as u32, part(8..10, 1) as u32)
    }

    /// Today, from this computer's clock (UTC). Builds and tests only: the browser's tools are given the day.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn today() -> Self {
        let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        Self(since.map_or(0, |d| d.as_secs() / 86_400) as i64)
    }

    pub const fn from_days(n: i64) -> Self {
        Self(n)
    }

    /// Days since 1 January 1970.
    pub const fn days(self) -> i64 {
        self.0
    }

    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0 + 1)
    }

    /// Howard Hinnant's `days_from_civil`: exact for every date in the proleptic Gregorian calendar.
    fn from_ymd(y: i64, m: u32, d: u32) -> Self {
        let (y, m) = if m <= 2 {
            (y - 1, i64::from(m) + 9)
        } else {
            (y, i64::from(m) - 3)
        };
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        Self(era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + (153 * m + 2) / 5 + i64::from(d) - 1 - 719_468)
    }

    /// Year, month and day: the reverse of `from_ymd`.
    pub fn ymd(self) -> (i64, u32, u32) {
        let z = self.0 + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
        (yoe + era * 400 + i64::from(m <= 2), m as u32, d as u32)
    }

    /// "2026-12-18"
    pub fn iso(self) -> String {
        self.to_string()
    }

    /// "18 December 2026"
    pub fn long(self) -> String {
        let (y, m, d) = self.ymd();
        [&d.to_string(), " ", month_name(m, true), " ", &y.to_string()].concat()
    }

    /// "18 Dec 2026"
    pub fn short(self) -> String {
        let (y, m, d) = self.ymd();
        [&d.to_string(), " ", month_name(m, false), " ", &y.to_string()].concat()
    }

    /// "December 2026"
    pub fn month(self) -> String {
        let (y, m, _) = self.ymd();
        [month_name(m, true), " ", &y.to_string()].concat()
    }
}

/// `n` with zeros in front, to `width` digits. Written out because format!'s padding adds to every browser tool.
fn padded(n: i64, width: usize) -> String {
    let digits = n.to_string();
    "0".repeat(width.saturating_sub(digits.len())) + &digits
}

/// Days between two days: later - earlier.
impl std::ops::Sub for Day {
    type Output = i64;
    fn sub(self, earlier: Self) -> i64 {
        self.0 - earlier.0
    }
}

impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (y, m, d) = self.ymd();
        f.write_str(&[padded(y, 4), padded(m.into(), 2), padded(d.into(), 2)].join("-"))
    }
}

/// "December", or "Dec" when short. September keeps its fourth letter, as British English writes it: "Sept".
pub fn month_name(m: u32, long: bool) -> &'static str {
    let name = MONTHS[(m.clamp(1, 12) - 1) as usize];
    match (long, m) {
        (true, _) => name,
        (false, 9) => "Sept",
        (false, _) => &name[..3],
    }
}

const fn month_length(y: i64, m: u32) -> u32 {
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    match m {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_real_days_only() {
        assert_eq!(Day::parse("1970-01-01"), Some(Day(0)));
        assert_eq!(Day::parse("2026-12-18").map(Day::days), Some(20_805));
        assert_eq!(Day::parse("2024-02-29").map(Day::iso).as_deref(), Some("2024-02-29"));
        for wrong in [
            "2026-02-29",
            "2026-13-01",
            "2026-12-32",
            "26-12-18",
            "2026-12-1x",
            "2026/12/18",
            "",
        ] {
            assert_eq!(Day::parse(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn counts_both_ways_across_four_centuries() {
        for n in (-150_000..150_000).step_by(37) {
            let day = Day(n);
            assert_eq!(Day::parse(&day.iso()), Some(day));
        }
    }

    #[test]
    fn turns_the_month_and_the_year() {
        assert_eq!(Day::of("2026-01-31").next().iso(), "2026-02-01");
        assert_eq!(Day::of("2024-02-28").next().iso(), "2024-02-29");
        assert_eq!(Day::of("2026-12-31").next().iso(), "2027-01-01");
    }

    #[test]
    fn reads_like_a_date() {
        assert_eq!(Day::of("2026-12-07").long(), "7 December 2026");
        assert_eq!(Day::of("2026-09-22").short(), "22 Sept 2026");
        assert_eq!(Day::of("2026-12-17").short(), "17 Dec 2026");
        assert_eq!(Day::of("2026-12-17").month(), "December 2026");
    }
}
