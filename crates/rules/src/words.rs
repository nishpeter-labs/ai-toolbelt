//! Numbers and dates as people read them. Written out by hand because Rust's own number printing would add
//! several kilobytes to every page that uses it.
use facts::{Day, Text, day::month_name};

/// Two names in the order a reader expects, ignoring capitals, so "inclusionAI" sits among the I's and not after Z.
pub fn by_name(a: &str, b: &str) -> std::cmp::Ordering {
    a.bytes()
        .map(|c| c.to_ascii_lowercase())
        .cmp(b.bytes().map(|c| c.to_ascii_lowercase()))
}

/// "1234567" as "1,234,567".
pub fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A number with a fixed count of decimals, rounded half up: (4.986, 2) is "4.99".
pub fn fixed(n: f64, decimals: u32) -> String {
    let scale = 10u64.pow(decimals);
    let whole = (n.abs() * scale as f64 + 0.5 + 1e-9) as u64;
    let mut out = String::new();
    if n < 0.0 && whole > 0 {
        out.push('-');
    }
    out += &grouped(whole / scale);
    if decimals > 0 {
        let rest = (whole % scale).to_string();
        out.push('.');
        for _ in rest.len()..decimals as usize {
            out.push('0');
        }
        out += &rest;
    }
    out
}

/// US dollars: "$8", "$4.99", "$1,000".
pub fn money(n: f64) -> String {
    let cents = (n * 100.0 + 0.5) as u64;
    String::from("$")
        + &if cents.is_multiple_of(100) {
            grouped(cents / 100)
        } else {
            fixed(n, 2)
        }
}

/// A number with only the decimals it needs, up to three: "64", "2.5", "0.285".
pub fn trim(n: f64) -> String {
    let text = fixed(n, 3);
    text.trim_end_matches('0').trim_end_matches('.').into()
}
/// A small price: "$0.60", "$0.011", "$0.0042".
pub fn price(n: f64) -> String {
    let text = fixed(
        n,
        if n < 0.01 {
            4
        } else if n < 0.1 {
            3
        } else {
            2
        },
    );
    let keep = text.find('.').map_or(text.len(), |at| at + 3);
    say_dollars(&text[..keep], text[keep..].trim_end_matches('0'))
}
/// A price per million tokens: "$4.00", "$0.075".
pub fn rate(n: f64) -> String {
    let text = fixed(n, 3);
    let keep = text.len() - 1;
    say_dollars(&text[..keep], text[keep..].trim_end_matches('0'))
}
fn say_dollars(a: &str, b: &str) -> String {
    ["$", a, b].concat()
}
/// Tokens in thousands: "39K", "4.1K", "950".
pub fn thousands(n: f64) -> String {
    if n >= 99500.0 {
        fixed(n / 1000.0, 0) + "K"
    } else if n >= 1000.0 {
        fixed(n / 1000.0, 1).trim_end_matches(".0").to_string() + "K"
    } else {
        trim(n)
    }
}

/// "17 December 2026"
pub fn long_date(iso: &str) -> String {
    Day::of(iso).long()
}
/// "17 Dec 2026". September keeps its fourth letter, as British English writes it.
pub fn date(iso: &str) -> String {
    Day::of(iso).short()
}
/// "December 2026"
pub fn month(iso: &str) -> String {
    Day::of(iso).month()
}

/// The months from one day to another: "June to December 2026", or "Jun–Dec 2026" when short.
pub fn month_span(first: &str, last: &str, long: bool) -> String {
    let ((y1, m1, _), (y2, m2, _)) = (Day::of(first).ymd(), Day::of(last).ymd());
    let (to, year1) = (
        if long { " to " } else { "–" },
        if y1 == y2 {
            String::new()
        } else {
            [" ", &y1.to_string()].concat()
        },
    );
    [
        month_name(m1, long),
        &year1,
        to,
        month_name(m2, long),
        " ",
        &y2.to_string(),
    ]
    .concat()
}

/// Days next to each other as runs, first and last: 22, 23, 24 and 29 November are 22–24 and 29–29.
pub fn runs(days: &[Text]) -> Vec<(Day, Day)> {
    let mut out: Vec<(Day, Day)> = vec![];
    for day in days.iter().map(|d| Day::of(d)) {
        match out.last_mut() {
            Some((_, last)) if last.next() == day => *last = day,
            _ => out.push((day, day)),
        }
    }
    out
}

/// "22–24 November, 29 November, and 9 December 2026": the year after the last run of each year.
pub fn day_runs(days: &[Text]) -> String {
    let all = runs(days);
    let words: Vec<String> = all
        .iter()
        .enumerate()
        .map(|(i, &(first, last))| {
            let ((y1, m1, d1), (y2, m2, d2)) = (first.ymd(), last.ymd());
            let mut run = if first == last {
                [d1.to_string(), " ".into(), month_name(m1, true).into()].concat()
            } else if (y1, m1) == (y2, m2) {
                [
                    d1.to_string(),
                    "–".into(),
                    d2.to_string(),
                    " ".into(),
                    month_name(m2, true).into(),
                ]
                .concat()
            } else {
                [
                    first.long(),
                    "–".into(),
                    d2.to_string(),
                    " ".into(),
                    month_name(m2, true).into(),
                ]
                .concat()
            };
            if all.get(i + 1).is_none_or(|next| next.0.ymd().0 != y2) {
                run = [run, " ".into(), y2.to_string()].concat();
            }
            run
        })
        .collect();
    match words.as_slice() {
        [] => String::new(),
        [one] => one.clone(),
        [a, b] => [a.as_str(), " and ", b].concat(),
        [rest @ .., last] => [rest.join(", ").as_str(), ", and ", last].concat(),
    }
}

/// A context window: "128K", "1M", "1.05M".
pub fn ctx(n: Option<u32>) -> String {
    match n {
        None | Some(0) => "—".into(),
        Some(n) if n >= 1_000_000 => {
            let m = f64::from(n) / 1e6;
            (if n % 1_000_000 == 0 { fixed(m, 0) } else { fixed(m, 2) }) + "M"
        }
        Some(n) => fixed(f64::from(n) / 1000.0, 0) + "K",
    }
}
/// "17 Dec 2026", with a warning when it was a while ago.
pub fn reviewed_on(iso: &str) -> String {
    let old = Day::of(crate::today()) - Day::of(iso) > 45;
    [
        date(iso).as_str(),
        if old {
            ", over six weeks ago, so confirm with the maker"
        } else {
            ""
        },
    ]
    .concat()
}
pub const LABS: [&str; 13] = [
    "OpenAI",
    "Anthropic",
    "Google",
    "xAI",
    "Microsoft",
    "Alibaba",
    "Moonshot AI",
    "DeepSeek",
    "MiniMax",
    "Z.ai",
    "Amazon",
    "Meta",
    "StepFun",
];
/// The lab a maker belongs to: "xAI (`SpaceXSI`)" is xAI.
pub fn lab_of(maker: &str) -> &str {
    LABS.iter().find(|l| maker.contains(*l)).copied().unwrap_or(maker)
}

/// Reads a plain decimal number such as "1500", "0.92" or "-3.5". Much smaller in the browser than Rust's own
/// parser, which handles every form a float can take.
pub trait ParseNumber {
    fn parse_number(&self) -> Option<f64>;
}
impl ParseNumber for str {
    fn parse_number(&self) -> Option<f64> {
        let t = self.trim();
        let (neg, t) = match t.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, t),
        };
        let (whole, part) = t.split_once('.').unwrap_or((t, ""));
        if whole.is_empty() && part.is_empty()
            || !whole.bytes().chain(part.bytes()).all(|b| b.is_ascii_digit())
            || whole.len() > 15
        {
            return None;
        }
        let part = &part[..part.len().min(12)];
        let mut digits = 0u64;
        for b in whole.bytes().chain(part.bytes()) {
            digits = digits * 10 + u64::from(b - b'0');
        }
        let v = digits as f64 / 10f64.powi(part.len() as i32);
        Some(if neg { -v } else { v })
    }
}
impl ParseNumber for String {
    fn parse_number(&self) -> Option<f64> {
        self.as_str().parse_number()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_ignore_capitals() {
        let mut labs = ["Z.ai", "inclusionAI", "Google", "xAI", "Xiaomi"];
        labs.sort_by(|a, b| by_name(a, b));
        assert_eq!(labs, ["Google", "inclusionAI", "xAI", "Xiaomi", "Z.ai"]);
    }

    #[test]
    fn money_reads_like_a_price() {
        for (n, text) in [
            (0.0, "$0"),
            (8.0, "$8"),
            (4.99, "$4.99"),
            (1000.0, "$1,000"),
            (19.9, "$19.90"),
            (0.065, "$0.07"),
        ] {
            assert_eq!(money(n), text);
        }
    }
    #[test]
    fn research_days_read_as_runs() {
        let days = [
            Text("2026-11-22"),
            Text("2026-11-23"),
            Text("2026-11-24"),
            Text("2026-11-29"),
            Text("2026-12-09"),
        ];
        assert_eq!(day_runs(&days), "22–24 November, 29 November, and 9 December 2026");
        assert_eq!(day_runs(&days[3..]), "29 November and 9 December 2026");
        assert_eq!(
            day_runs(&[Text("2026-12-31"), Text("2027-01-01")]),
            "31 December 2026–1 January 2027"
        );
    }
    #[test]
    fn month_spans_read_both_ways() {
        assert_eq!(month_span("2026-06-03", "2026-12-17", true), "June to December 2026");
        assert_eq!(month_span("2026-06-03", "2026-12-17", false), "Jun–Dec 2026");
        assert_eq!(month_span("2025-12-03", "2026-06-17", false), "Dec 2025–Jun 2026");
    }
    #[test]
    fn dates_read_like_dates() {
        assert_eq!(date("2026-09-22"), "22 Sept 2026");
        assert_eq!(long_date("2026-12-07"), "7 December 2026");
        assert_eq!(month("2026-12-17"), "December 2026");
    }
    #[test]
    fn small_prices_keep_what_matters() {
        for (n, text) in [
            (0.6, "$0.60"),
            (0.011, "$0.011"),
            (0.0042, "$0.0042"),
            (6.13, "$6.13"),
            (0.0713, "$0.071"),
            (0.05, "$0.05"),
        ] {
            assert_eq!(price(n), text);
        }
        for (n, text) in [(4.0, "$4.00"), (0.075, "$0.075"), (0.4, "$0.40"), (40.0, "$40.00")] {
            assert_eq!(rate(n), text);
        }
        for (n, text) in [
            (39362.0, "39.4K"),
            (4055.0, "4.1K"),
            (950.0, "950"),
            (120_000.0, "120K"),
            (4000.0, "4K"),
        ] {
            assert_eq!(thousands(n), text);
        }
    }
    #[test]
    fn decimals_round_half_up() {
        for (n, d, text) in [
            (64.8, 1, "64.8"),
            (64.0, 1, "64.0"),
            (-1.25, 1, "-1.3"),
            (1234.5, 0, "1,235"),
            (0.004, 2, "0.00"),
        ] {
            assert_eq!(fixed(n, d), text);
        }
    }
}
