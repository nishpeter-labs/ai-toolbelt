//! API models: which are current, and which replaced which.
use facts::{DATES, MODELS, Model, ModelKind, Price};

/// A name as it appears in an address and in a file's name: "GPT-6.3 Astra" is "gpt-6-3-astra".
pub fn slug(name: &str) -> String {
    name.to_ascii_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}
pub fn retired(m: &Model, on: &str) -> bool {
    m.retired.is_some_and(|day| day.0 <= on)
}
pub fn active() -> impl Iterator<Item = &'static Model> {
    MODELS.iter().filter(|m| !retired(m, DATES.updated.0))
}
/// The price on a day. Before the first listed day it's the first price. None while the price is on hold.
pub fn price_at(m: &Model, day: &str) -> Option<&'static Price> {
    if crate::review::held(|| crate::say!("rate/", m.id.0)).is_some() {
        return None;
    }
    let all = m.prices?.0;
    all.iter().rev().find(|p| p.from.0 <= day).or(all.first())
}
/// A model's score on the current index. Scores from different versions can't be compared, so an older one is never
/// ranked: only the model's own page shows it, through `aa`.
pub fn score(m: &Model) -> Option<facts::Score> {
    m.aa.filter(|_| m.score_version.is_none())
}
/// Has a score and a price, so it can stand beside others.
pub fn comparable(m: &Model) -> bool {
    m.kind == ModelKind::General && score(m).is_some() && m.prices.is_some()
}

/// The newest model that replaced one you can still call, and the model it replaced.
pub fn newest_upgrade() -> Option<(&'static Model, &'static Model)> {
    let mut all: Vec<_> = active().filter(|m| comparable(m)).collect();
    crate::sort(&mut all, |a, b| b.released.map(|d| d.0).cmp(&a.released.map(|d| d.0)));
    all.into_iter().find_map(|now| {
        active()
            .find(|was| was.superseded == Some(now.id) && was.prices.is_some())
            .map(|was| (now, was))
    })
}
/// "GPT-6.3 Astra vs 6.2": the older name keeps only what differs, when the names line up.
pub fn versus(now: &Model, was: &Model) -> String {
    let split = |m: &Model| m.name.0.split([' ', '-']).collect::<Vec<_>>();
    let (a, b) = (split(now), split(was));
    let differ: Vec<&str> = if a.len() == b.len() {
        b.iter().zip(&a).filter(|(x, y)| x != y).map(|(x, _)| *x).collect()
    } else {
        vec![]
    };
    let old = match differ[..] {
        [one] if one.contains(|c: char| c.is_ascii_digit()) => one,
        _ => was.name.0,
    };
    crate::say!(now.name.0, " vs ", old)
}

/// What reading 75,000 words and writing 7,500 costs: 100K tokens in and 10K out. None when the model can't do it in
/// one go.
pub fn sample_cost(m: &Model, day: &str) -> Option<f64> {
    const IN: f64 = 100_000.0;
    const OUT: f64 = 10_000.0;
    let below = |cap: Option<u32>, n: f64| cap.is_none_or(|c| n <= f64::from(c));
    if !below(m.max_input, IN) || !below(m.context, IN + OUT) || !below(m.max_output, OUT) {
        return None;
    }
    let p = price_at(m, day)?;
    let (mut i, mut o) = (p.input, p.output);
    if let Some(t) = m.tier
        && (IN > t.over.into() || t.at_least && IN == f64::from(t.over))
    {
        (i, o) = (t.input, t.output);
    }
    if let Some(l) = m.long_context
        && IN > l.over.into()
    {
        i *= l.input_mult;
        o *= l.output_mult;
    }
    Some((IN * i + OUT * o) / 1e6)
}
const ORDER: [&str; 6] = ["non-reasoning", "low", "medium", "high", "xhigh", "max"];
/// A model's effort settings, from least to most.
pub fn efforts(m: &Model) -> Vec<&'static facts::Effort> {
    ORDER
        .iter()
        .filter_map(|l| m.efforts.0.iter().find(|e| e.level == *l))
        .collect()
}
pub fn effort_name(level: &str) -> &str {
    match level {
        "non-reasoning" => "Non-reasoning",
        "low" => "Low",
        "medium" => "Medium",
        "high" => "High",
        "xhigh" => "Xhigh",
        "max" => "Max",
        other => other,
    }
}
/// The cheapest setting within two points of the best score, and what it saves.
pub fn best_effort(m: &Model) -> Option<(&'static facts::Effort, String)> {
    let all = efforts(m);
    if all.len() < 2 {
        return None;
    }
    let top = all.iter().map(|e| e.index).fold(0.0, f64::max);
    let best = *all
        .iter()
        .filter(|e| e.index >= top - 2.0)
        .min_by(|a, b| a.task_cost.total_cmp(&b.task_cost))?;
    let dearest = *all
        .iter()
        .filter(|e| e.index == top)
        .max_by(|a, b| a.task_cost.total_cmp(&b.task_cost))?;
    let saving = crate::words::fixed((1.0 - best.task_cost / dearest.task_cost) * 100.0, 0);
    let why = if std::ptr::eq(best, dearest) {
        "The top setting is also the best value here.".into()
    } else if best.index == top {
        crate::say!("It matches the top score for ", saving, "% less per benchmark task.")
    } else {
        crate::say!(
            "It scores ",
            crate::words::fixed(best.index, 0),
            " against ",
            crate::words::trim(top),
            " at the top setting, for ",
            saving,
            "% less per benchmark task."
        )
    };
    Some((best, why))
}
/// One sentence that places a model by score and by what the sample costs.
pub fn in_plain(score: f64, others: &[f64], cost: Option<f64>, costs: &[f64]) -> String {
    let share = |n: usize, of: usize| if of > 0 { n as f64 / of as f64 } else { 0.0 };
    let below = share(others.iter().filter(|s| **s < score).count(), others.len());
    let smart = if below >= 1.0 {
        "The smartest model we track"
    } else if below >= 0.85 {
        "One of the smartest models we track"
    } else if below >= 0.5 {
        "Smarter than most models we track"
    } else if below >= 0.2 {
        "Less capable than most models we track"
    } else {
        "One of the simplest models we track"
    };
    let Some(cost) = cost else {
        return crate::say!(smart, ".");
    };
    let dearer = share(costs.iter().filter(|c| **c > cost).count(), costs.len() - 1);
    let price = if dearer >= 0.85 {
        "it’s one of the cheapest"
    } else if dearer >= 0.5 {
        "it costs less than most"
    } else if dearer > 0.1 {
        "it costs more than most"
    } else {
        "it’s one of the most expensive"
    };
    crate::say!(
        smart,
        ", ",
        if (below >= 0.5) == (dearer >= 0.5) {
            "and "
        } else {
            "but "
        },
        price,
        "."
    )
}

/// A score at one effort setting: the default run when no setting is named.
#[derive(Clone, Copy)]
pub struct At {
    pub level: &'static str,
    pub index: f64,
    pub task_cost: f64,
    pub task_minutes: Option<f64>,
}
pub fn eff_at(m: &'static Model, level: &str) -> Option<At> {
    let aa = score(m)?;
    if level.is_empty() || level == "best" {
        let first = aa.effort.0.split('·').next().unwrap_or("").trim();
        let lower: &'static str = String::from(first).to_ascii_lowercase().leak();
        return Some(At {
            level: lower,
            index: aa.index,
            task_cost: aa.task_cost,
            task_minutes: aa.task_minutes,
        });
    }
    m.efforts.iter().find(|e| e.level == *level).map(|e| At {
        level: e.level.0,
        index: e.index,
        task_cost: e.task_cost,
        task_minutes: e.task_minutes,
    })
}
/// The best score you can get at each price, cheapest first.
pub fn frontier<T: Copy>(points: &[T], cost: impl Fn(&T) -> f64, score: impl Fn(&T) -> f64) -> Vec<T> {
    let mut all = points.to_vec();
    crate::sort(&mut all, |a, b| {
        cost(a).total_cmp(&cost(b)).then(score(b).total_cmp(&score(a)))
    });
    let mut best = -1.0;
    all.into_iter()
        .filter(|p| {
            let keep = score(p) > best;
            if keep {
                best = score(p);
            }
            keep
        })
        .collect()
}
/// The days prices are worked out for: today, then every announced change.
pub fn price_days() -> Vec<&'static str> {
    let now = crate::today();
    let mut later: Vec<&'static str> = active()
        .flat_map(|m| m.prices.map_or(&[][..], |p| p.0))
        .map(|p| p.from.0)
        .filter(|d| *d > now)
        .collect();
    crate::sort(&mut later, std::cmp::Ord::cmp);
    later.dedup();
    std::iter::once(now).chain(later).collect()
}
/// A lab's colour on charts.
pub fn lab_color(lab: &str) -> &'static str {
    match lab {
        "OpenAI" => "var(--lab-openai)",
        "Anthropic" => "var(--lab-anthropic)",
        "Google" => "var(--lab-google)",
        "xAI" => "var(--lab-xai)",
        "Microsoft" => "var(--lab-microsoft)",
        "Alibaba" => "var(--lab-alibaba)",
        "Moonshot AI" => "var(--lab-moonshot)",
        "DeepSeek" => "var(--lab-deepseek)",
        "MiniMax" => "var(--lab-minimax)",
        "Z.ai" => "var(--lab-zai)",
        "Amazon" => "var(--lab-amazon)",
        "Meta" => "var(--lab-meta)",
        "StepFun" => "var(--lab-stepfun)",
        _ => "var(--ink)",
    }
}
/// Released in the last week.
pub fn is_new(m: &Model) -> bool {
    m.released.is_some_and(|d| {
        let gap = facts::Day::of(crate::today()) - facts::Day::of(&d);
        (0..=7).contains(&gap)
    })
}
/// The score each word starts at, best first. Anything lower is "Basic". Artificial Analysis's v5.1 scores run about 3
/// points below v5.0.2's, so these moved down 3 with them.
pub const RATINGS: [(u32, &str); 3] = [(57, "Top tier"), (47, "Strong"), (37, "Capable")];
/// A plain word for a score.
pub fn rating(m: &Model) -> &'static str {
    if m.kind != ModelKind::General {
        return "Specialist";
    }
    match score(m) {
        None if m.aa.is_some() => "Not yet rescored",
        None => "Not yet scored",
        Some(a) => RATINGS
            .iter()
            .find(|(from, _)| a.index >= f64::from(*from))
            .map_or("Basic", |r| r.1),
    }
}

/// Scored, priced general models, newest first.
fn ready() -> Vec<&'static Model> {
    let mut all: Vec<&'static Model> = active()
        .filter(|m| m.kind == ModelKind::General && !m.restricted)
        .filter(|m| eff_at(m, "").is_some() && sample_cost(m, crate::today()).is_some())
        .collect();
    crate::sort(&mut all, |a, b| b.released.map(|d| d.0).cmp(&a.released.map(|d| d.0)));
    all
}
/// The first model from each lab, keeping the order given.
fn one_per_lab(list: Vec<&'static Model>) -> Vec<&'static Model> {
    let mut seen: Vec<&str> = vec![];
    list.into_iter()
        .filter(|m| {
            let fresh = !seen.contains(&m.lab.0);
            if fresh {
                seen.push(m.lab.0);
            }
            fresh
        })
        .collect()
}
/// "GPT-6.3 Astra" is an Astra, and "Claude Fable 6" is a Fable.
fn family(m: &Model) -> &str {
    m.name
        .0
        .split(' ')
        .rfind(|w| !w.chars().any(|c| c.is_ascii_digit()))
        .unwrap_or(m.name.0)
}
/// The best-scoring model from each of the three leading labs.
pub fn flagships() -> Vec<&'static Model> {
    let mut all = ready();
    crate::sort(&mut all, |a, b| {
        eff_at(b, "")
            .map_or(0.0, |e| e.index)
            .total_cmp(&eff_at(a, "").map_or(0.0, |e| e.index))
    });
    one_per_lab(all).into_iter().take(3).collect()
}
/// A few ready-made comparisons: id, label, the models' short names, their ids.
pub fn comparisons() -> Vec<(&'static str, String, String, Vec<&'static str>)> {
    let from = |list: &str| -> Vec<&'static Model> {
        let r = ready();
        one_per_lab(facts::SHORTLISTS.iter().find(|s| s.id == *list).map_or(vec![], |s| {
            s.models
                .iter()
                .filter_map(|id| r.iter().find(|m| m.id == *id).copied())
                .collect()
        }))
    };
    let short = |m: &Model| m.name.0.strip_prefix("Claude ").unwrap_or(m.name.0).to_string();
    let make = |id: &'static str, label: String, models: Vec<&'static Model>| {
        (
            id,
            label,
            models.iter().map(|m| short(m)).collect::<Vec<_>>().join(", "),
            models.iter().map(|m| m.id.0).collect::<Vec<_>>(),
        )
    };
    let mut all = vec![make("top", "The best of the top three labs".into(), flagships())];
    if let Some((now, was)) = newest_upgrade().filter(|(_, was)| comparable(was)) {
        all.push(make(
            "upgrade",
            crate::say!("The new ", family(now), " or the last one"),
            vec![now, was],
        ));
    }
    all.push(make(
        "everyday",
        "Everyday work".into(),
        from("everyday").into_iter().take(3).collect(),
    ));
    all.push(make(
        "budget",
        "On a budget".into(),
        from("volume").into_iter().take(3).collect(),
    ));
    all.push(make(
        "new",
        "The newest models".into(),
        ready().into_iter().take(4).collect(),
    ));
    all.into_iter().filter(|c| c.3.len() > 1).collect()
}
/// Where the map opens: the top model that costs least to run.
pub fn map_start() -> &'static str {
    let mut f = flagships();
    crate::sort(&mut f, |a, b| {
        sample_cost(a, crate::today())
            .unwrap_or(0.0)
            .total_cmp(&sample_cost(b, crate::today()).unwrap_or(0.0))
    });
    f.first().map_or(MODELS[0].id.0, |m| m.id.0)
}
/// A speed tier's multiplier on a day: its later rate once its offer ends.
pub fn tier_mult(t: &facts::SpeedTier, day: &str) -> f64 {
    match (t.then, t.until) {
        (Some(then), Some(until)) if day > until.0 => then,
        _ => t.mult,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{review::holding, today};

    #[test]
    fn suggested_comparisons_only_use_models_you_can_call_and_compare() {
        let all = comparisons();
        assert!(all.len() >= 3);
        let by_id = |id: &str| MODELS.iter().find(|m| m.id == id).unwrap();
        for (id, _, _, ids) in &all {
            for m in ids.iter().map(|i| by_id(i)) {
                assert!(
                    !retired(m, today()) && eff_at(m, "").is_some() && m.prices.is_some(),
                    "{id}: {}",
                    m.id
                );
            }
        }
        let top: Vec<&Model> = all
            .iter()
            .find(|c| c.0 == "top")
            .unwrap()
            .3
            .iter()
            .map(|i| by_id(i))
            .collect();
        let best = active()
            .filter_map(|m| eff_at(m, ""))
            .map(|e| e.index)
            .fold(0.0, f64::max);
        assert_eq!(eff_at(top[0], "").unwrap().index, best);
        let mut labs: Vec<&str> = top.iter().map(|m| m.lab.0).collect();
        labs.dedup();
        assert_eq!(labs.len(), 3, "one model from each of three labs");
        assert!(top.iter().any(|m| m.id == map_start()));
    }

    #[test]
    fn models_only_approved_partners_can_use_stay_out_of_every_suggestion() {
        let closed: Vec<&Model> = MODELS.iter().filter(|m| m.restricted).collect();
        assert!(!closed.is_empty());
        let suggested: Vec<&str> = comparisons()
            .into_iter()
            .flat_map(|c| c.3)
            .chain(facts::SHORTLISTS.iter().flat_map(|s| s.models.iter().map(|m| m.0)))
            .chain([map_start()])
            .collect();
        for m in closed {
            assert!(!suggested.contains(&m.id.0), "{}", m.name);
        }
    }

    #[test]
    fn a_word_starts_exactly_at_its_score() {
        assert!(RATINGS.windows(2).all(|w| w[0].0 > w[1].0), "best first");
        let any = *MODELS.iter().find(|m| comparable(m)).unwrap();
        let word = |index| {
            let aa = any.aa.map(|a| facts::Score { index, ..a });
            rating(&Model { aa, ..any })
        };
        for (i, (from, name)) in RATINGS.iter().enumerate() {
            assert_eq!(word(f64::from(*from)), *name);
            assert_eq!(
                word(f64::from(*from) - 0.1),
                RATINGS.get(i + 1).map_or("Basic", |r| r.1)
            );
        }
    }

    #[test]
    fn a_score_from_an_older_index_is_never_ranked() {
        let old: Vec<&Model> = MODELS.iter().filter(|m| m.score_version.is_some()).collect();
        for m in &old {
            assert!(m.aa.is_some(), "{}: a version needs a score", m.name);
            assert!(!comparable(m) && eff_at(m, "").is_none() && eff_at(m, "max").is_none());
            assert_eq!(rating(m), "Not yet rescored");
        }
        let top = flagships();
        assert!(top.iter().all(|m| !old.iter().any(|o| o.id == m.id)));
    }

    #[test]
    fn the_newest_upgrade_replaced_a_model_you_can_still_call() {
        let (now, was) = newest_upgrade().unwrap();
        assert_eq!(was.superseded, Some(now.id));
        assert!(!retired(was, today()) && comparable(now) && was.prices.is_some());
        let newer = active()
            .filter(|m| comparable(m) && m.released > now.released)
            .find(|m| active().any(|w| w.superseded == Some(m.id)));
        assert!(
            newer.is_none(),
            "{} is newer and also replaced a model",
            newer.map_or("", |m| m.name.0)
        );
    }

    #[test]
    fn every_summary_agrees_with_its_score_and_price() {
        let live: Vec<&Model> = MODELS.iter().filter(|m| !retired(m, today())).collect();
        let costs: Vec<f64> = live
            .iter()
            .filter(|m| m.kind == ModelKind::General)
            .filter_map(|m| sample_cost(m, today()))
            .collect();
        let scored: Vec<&&Model> = live
            .iter()
            .filter(|m| eff_at(m, "").is_some() && sample_cost(m, today()).is_some())
            .collect();
        assert!(scored.len() > 15);
        for m in scored {
            let (score, cost) = (eff_at(m, "").unwrap().index, sample_cost(m, today()).unwrap());
            let others: Vec<f64> = live
                .iter()
                .filter(|x| x.id != m.id)
                .filter_map(|x| eff_at(x, ""))
                .map(|e| e.index)
                .collect();
            let words = in_plain(score, &others, Some(cost), &costs);
            let beats = others.iter().filter(|s| **s < score).count() as f64 / others.len() as f64;
            let dearer = costs.iter().filter(|c| **c > cost).count() as f64 / (costs.len() - 1) as f64;
            assert_eq!(
                words.contains("smartest") || words.contains("Smarter"),
                beats >= 0.5,
                "{}: {words}",
                m.name
            );
            assert_eq!(
                words.contains("cheapest") || words.ends_with("less than most."),
                dearer >= 0.5,
                "{}: {words}",
                m.name
            );
        }
    }

    #[test]
    fn a_price_on_hold_leaves_every_estimate() {
        let astra = MODELS.iter().find(|m| m.id == "astra63").unwrap();
        assert!((sample_cost(astra, today()).unwrap() - 1.2).abs() < 0.01);
        holding(&[("rate/astra63", "We’re checking a change in the terms.")], || {
            assert!(price_at(astra, today()).is_none() && sample_cost(astra, today()).is_none());
            assert!(
                crate::cost::estimate(
                    astra,
                    &crate::cost::Work {
                        input: 1000.0,
                        output: 100.0,
                        req: 1.0,
                        day: today(),
                        cache: 0.0,
                        batch: false,
                        fast: false,
                        long: false
                    }
                )
                .is_err()
            );
            assert_eq!(eff_at(astra, "low").unwrap().index, 38.6, "the score stays");
        });
    }
}
