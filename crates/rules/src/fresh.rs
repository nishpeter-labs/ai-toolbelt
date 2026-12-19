//! What needs re-reading, and why. `npm run fresh` prints it.
use crate::{
    models::retired,
    prices::steps,
    review::HOLDS,
    words::{date, rate},
};
use facts::{CHANGES, DATES, Day, MODELS, ModelKind, News, SHORTLISTS, source};

/// Days each kind of fact may go without being re-read. Prices move fastest.
pub struct Limits {
    pub prices: i64,
    pub local: i64,
    pub evidence: i64,
    pub score: i64,
    pub ahead: i64,
}
pub const LIMITS: Limits = Limits {
    prices: 14,
    local: 21,
    evidence: 21,
    score: 10,
    ahead: 10,
};

/// Something due now, or coming up soon.
#[derive(Debug, PartialEq)]
pub struct Check {
    pub due: bool,
    pub what: String,
    pub how: String,
}

pub fn checks(today: &str) -> Vec<Check> {
    let mut out = vec![];
    let mut add = |due: bool, what: String, how: String| out.push(Check { due, what, how });
    let age = |iso: &str| Day::of(today) - Day::of(iso);
    let soon = |iso: &str| iso > today && Day::of(iso) - Day::of(today) <= LIMITS.ahead;
    let page = |key: Option<&str>| {
        key.and_then(source)
            .map_or("the maker’s own page".to_string(), |s| s.url.0.to_string())
    };
    let name = |id: &str| {
        MODELS
            .iter()
            .find(|m| m.id == id)
            .map_or(id.to_string(), |m| m.name.0.to_string())
    };

    let reviewed = age(DATES.full_review.0);
    if reviewed >= LIMITS.prices {
        add(
            true,
            format!("API prices and app plans were last read {reviewed} days ago"),
            "Re-read each price and plan page, then set fullReview in data/dates.json. Run `npm run fresh -- --online` \
                to compare scores."
                .into(),
        );
    }
    let local = age(DATES.local.0);
    if local >= LIMITS.local {
        add(
            true,
            format!("Local AI models, builds and hardware prices were last read {local} days ago"),
            "Re-read them, then set local in data/dates.json.".into(),
        );
    }
    let evidence = age(DATES.evidence.0);
    if evidence >= LIMITS.evidence {
        add(
            true,
            format!("Benchmark tables and sources were last checked {evidence} days ago"),
            "Check for new release posts, then set evidence in data/dates.json.".into(),
        );
    }

    for s in steps() {
        if soon(&s.from) {
            let tier = s.tier.map_or(String::new(), |t| format!(" ({t})"));
            add(
                false,
                format!(
                    "{}{tier} changes to {} / {} on {}",
                    s.model.name,
                    rate(s.after[0]),
                    rate(s.after[1]),
                    date(&s.from)
                ),
                format!(
                    "The site switches by itself. Confirm the new price on {}",
                    page(s.model.price_source.map(|k| k.0))
                ),
            );
        }
    }
    for m in MODELS {
        if let Some(day) = m.retired
            && soon(day.0)
        {
            add(
                false,
                format!("{} retires on {}", m.name, date(day.0)),
                format!(
                    "It leaves the lists by itself. Confirm the date, and that {} replaces it.",
                    m.superseded.map_or(String::new(), |id| name(id.0))
                ),
            );
        }
    }
    for c in CHANGES {
        if c.kind == News::Upcoming && soon(c.date.0) && c.models.is_empty() {
            add(
                false,
                format!("{} ({})", c.title, date(c.date.0)),
                "Confirm it happened, and update the entry.".into(),
            );
        }
    }
    for (key, _) in HOLDS {
        add(
            true,
            format!("\"{key}\" is on hold"),
            "Check the fact, then remove it from HOLDS in crates/rules/src/review.rs.".into(),
        );
    }

    for m in MODELS.iter().filter(|m| !retired(m, today)) {
        if let Some(day) = m.released
            && m.kind == ModelKind::General
            && m.aa.is_none()
            && (LIMITS.score..90).contains(&age(day.0))
        {
            add(
                true,
                format!(
                    "{} still has no independent score, {} days after release",
                    m.name,
                    age(day.0)
                ),
                "Look for it on artificialanalysis.ai.".into(),
            );
        }
    }
    for s in SHORTLISTS {
        for id in s.models {
            let Some(m) = MODELS.iter().find(|m| m.id == *id) else {
                continue;
            };
            if let Some(next) = m.superseded
                && !retired(m, today)
            {
                add(
                    true,
                    format!(
                        "The {} shortlist still suggests {}, which {} replaced",
                        s.name.to_lowercase(),
                        m.name,
                        name(next.0)
                    ),
                    "Decide whether the newer model takes its place in data/shortlists.json.".into(),
                );
            }
        }
    }
    // What's due first, then what's coming.
    out.sort_by_key(|c| !c.due);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn later(iso: &str, n: i64) -> String {
        Day::from_days(Day::of(iso).days() + n).iso()
    }

    #[test]
    fn prices_fall_due_on_their_limit() {
        let due = |day: &str| checks(day).iter().any(|c| c.due && c.what.starts_with("API prices"));
        assert!(!due(&later(DATES.full_review.0, LIMITS.prices - 1)));
        assert!(due(&later(DATES.full_review.0, LIMITS.prices)));
    }
    #[test]
    fn coming_price_changes_and_retirements_are_announced() {
        for s in steps() {
            let soon = |day: &str| checks(day).iter().any(|c| !c.due && c.what.starts_with(s.model.name.0));
            assert!(soon(&later(&s.from, -LIMITS.ahead)), "{} {}", s.model.name, s.from);
            assert!(!soon(&s.from), "{} {}", s.model.name, s.from);
        }
        for m in MODELS {
            if let Some(day) = m.retired {
                assert!(
                    checks(&later(day.0, -2))
                        .iter()
                        .any(|c| c.what.starts_with(&format!("{} retires", m.name))),
                    "{}",
                    m.name
                );
            }
        }
    }
}
