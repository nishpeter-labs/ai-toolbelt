//! What a workload costs on one model, with every rule the labs publish.
use crate::{
    models::{price_at, tier_mult},
    review::on_hold,
    words::{date, fixed, grouped},
};
use facts::{Model, ModelKind};

/// One kind of request, made `req` times a month.
#[derive(Clone, Copy, PartialEq)]
pub struct Work {
    pub input: f64,
    pub output: f64,
    pub req: f64,
    pub day: &'static str,
    pub cache: f64,
    pub batch: bool,
    pub fast: bool,
    pub long: bool,
}
/// How a price was reached.
#[derive(Clone)]
pub struct Parts {
    pub i: f64,
    pub o: f64,
    pub h: f64,
    pub cache_read: Option<f64>,
    pub in_cost: f64,
    pub out_cost: f64,
    pub batch: f64,
    pub fast: String,
}
#[derive(Clone)]
pub struct Estimate {
    pub cost: f64,
    pub notes: Vec<String>,
    pub parts: Parts,
}

fn n(v: f64) -> String {
    if v.fract() == 0.0 {
        grouped(v as u64)
    } else {
        fixed(v, 3).trim_end_matches('0').trim_end_matches('.').into()
    }
}
fn percent(v: f64) -> String {
    fixed(v * 100.0, 0)
}

/// The cost of one request, or why it can't be priced.
pub fn estimate(m: &Model, w: &Work) -> Result<Estimate, String> {
    if let Some(why) = on_hold([say!("rate/", m.id.0).as_str()]) {
        return Err(why.into());
    }
    let Some(prices) = m.prices else {
        return Err((if m.kind == ModelKind::Specialist {
            "Priced per image, minute or product; no token rate"
        } else {
            "No published token price"
        })
        .into());
    };
    if let Some(cap) = m.max_input
        && w.input > f64::from(cap)
    {
        return Err(say!("Input above the ", grouped(cap.into()), "-token limit"));
    }
    if let Some(cap) = m.context
        && w.input + w.output > f64::from(cap)
    {
        return Err(say!("Over the ", grouped(cap.into()), "-token context window"));
    }
    let cap = if m.long_decode && w.long { None } else { m.max_output };
    if let Some(cap) = cap
        && w.output > f64::from(cap)
    {
        return Err(say!(
            "Output above the ",
            grouped(cap.into()),
            "-token limit",
            if m.long_decode { "; turn on long decode" } else { "" }
        ));
    }
    let Some(p) = price_at(m, w.day) else {
        return Err("Rate under review".into());
    };
    if p.from.0 > w.day {
        return Err("No published rate on this date".into());
    }
    let mut notes = vec![];
    let (mut i, mut o) = (p.input, p.output);
    if let Some(t) = m.tier
        && (w.input > f64::from(t.over) || t.at_least && w.input == f64::from(t.over))
    {
        (i, o) = (t.input, t.output);
        notes.push(say!(n(f64::from(t.over) / 1000.0), "K-prompt rate applied"));
    }
    if let Some(l) = m.long_context
        && w.input > f64::from(l.over)
    {
        i *= l.input_mult;
        o *= l.output_mult;
        notes.push("Long-context surcharge applied".into());
    }
    let tier = if w.fast { m.speed_tiers.first() } else { None };
    let k = tier.map_or(1.0, |t| tier_mult(t, w.day));
    if let Some(t) = tier {
        i *= k;
        o *= k;
        notes.push(say!(t.name.0, ": ", n(k), "× the token price"));
    } else if w.fast {
        notes.push("No faster tier offered".into());
    }
    if prices.len() > 1 && !std::ptr::eq(p, &raw const prices[0]) {
        notes.push(say!(
            "Rate from ",
            date(&p.from).rsplit_once(' ').map_or(String::new(), |(a, _)| a.into())
        ));
    }
    if m.max_output.is_none() {
        notes.push("Output cap not published".into());
    }
    let (cache_read, batch) = m.discounts.map_or((None, None), |d| (d.cache_read, d.batch));
    let h = w.cache.clamp(0.0, 100.0) / 100.0;
    let mut in_cost = w.input * i;
    if h > 0.0 {
        match cache_read {
            Some(c) => {
                in_cost = w.input * (1.0 - h) * i + w.input * h * i * c;
                notes.push(say!(
                    percent(h),
                    "% of input read from cache at ",
                    percent(c),
                    "% of the input rate"
                ));
            }
            None => notes.push("Cache price not published; all input billed at the full rate".into()),
        }
    }
    let mut cost = (in_cost + w.output * o) / 1e6;
    let parts = Parts {
        i,
        o,
        h,
        cache_read,
        in_cost: in_cost / 1e6,
        out_cost: w.output * o / 1e6,
        batch: if w.batch && tier.is_none() {
            batch.unwrap_or(0.0)
        } else {
            0.0
        },
        fast: tier.map_or(String::new(), |t| say!(t.name.0, " ", n(k), "×")),
    };
    if w.batch {
        if let Some(t) = tier {
            notes.push(say!("Batch not combined with ", t.name.0));
        } else if let Some(b) = batch {
            cost *= 1.0 - b;
            notes.push(say!("Batch: ", percent(b), "% off"));
        } else {
            notes.push("No published batch discount".into());
        }
    }
    Ok(Estimate { cost, notes, parts })
}

/// Tokens as words, at three-quarters of a word each, rounded to two figures because it's only a guide.
pub fn in_words(tokens: f64) -> String {
    let words = tokens * 0.75;
    if words < 1.0 {
        return "nothing".into();
    }
    let step = 10f64.powi((words.log10().floor() as i32 - 1).max(0));
    say!("about ", grouped(((words / step).round() * step) as u64), " words")
}
/// An amount in the chosen currency: "$0.30", "12.50 EUR".
pub fn money_in(v: f64, cur: &str) -> String {
    if cur == "USD" {
        return crate::words::price(v);
    }
    let text = fixed(v, if v < 1.0 { 4 } else { 2 });
    let (whole, part) = text.split_once('.').unwrap_or((&text, ""));
    let part = part.trim_end_matches('0');
    say!(whole, ".", part, &"00"[part.len().min(2)..], " ", cur)
}
/// A monthly amount: whole units from 100 up.
pub fn monthly_in(v: f64, cur: &str) -> String {
    if v >= 100.0 {
        let whole = grouped(v.round() as u64);
        return if cur == "USD" {
            say!("$", whole)
        } else {
            say!(whole, " ", cur)
        };
    }
    money_in(v, cur)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn astra_is_dearer_past_its_long_prompt_boundary() {
        let astra = facts::MODELS.iter().find(|m| m.id == "astra63").unwrap();
        let cost = |input: f64| {
            estimate(
                astra,
                &Work {
                    input,
                    output: 10_000.0,
                    req: 1.0,
                    day: "2026-12-12",
                    cache: 0.0,
                    batch: false,
                    fast: false,
                    long: false,
                },
            )
            .unwrap()
            .cost
        };
        for (input, want) in [(272_000.0, 2.576), (272_001.0, 4.952_016), (300_000.0, 5.4)] {
            assert!((cost(input) - want).abs() < 1e-6, "{input}: {}", cost(input));
        }
    }
    #[test]
    fn words_round_to_two_figures() {
        for (t, w) in [
            (150_000.0, "about 110,000 words"),
            (3000.0, "about 2,300 words"),
            (800.0, "about 600 words"),
            (20.0, "about 15 words"),
            (0.0, "nothing"),
        ] {
            assert_eq!(in_words(t), w);
        }
    }
    #[test]
    fn other_currencies_keep_two_places() {
        assert_eq!(money_in(0.12345, "EUR"), "0.1235 EUR");
        assert_eq!(money_in(0.5, "EUR"), "0.50 EUR");
        assert_eq!(money_in(12.0, "EUR"), "12.00 EUR");
        assert_eq!(monthly_in(1234.4, "USD"), "$1,234");
    }
}
