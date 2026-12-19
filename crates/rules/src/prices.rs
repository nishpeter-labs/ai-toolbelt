//! Prices that change on a known day, and the rules the calculator applies, in words.
use crate::{
    models::retired,
    words::{long_date, rate, trim},
};
use facts::{Day, MODELS, Model, ModelKind};

/// One price that changes on a known day. Input then output, in US dollars per 1M tokens.
pub struct Step {
    pub model: &'static Model,
    pub tier: Option<&'static str>,
    pub from: String,
    pub before: [f64; 2],
    pub after: [f64; 2],
}

/// Every price that changes on a known day: new base rates, and faster tiers whose offer ends.
pub fn steps() -> Vec<Step> {
    let mut all = vec![];
    for m in MODELS.iter().filter(|m| m.retired.is_none()) {
        let prices = m.prices.map_or(&[][..], |p| p.0);
        for (i, p) in prices.iter().enumerate().skip(1) {
            all.push(Step {
                model: m,
                tier: None,
                from: p.from.0.into(),
                before: [prices[i - 1].input, prices[i - 1].output],
                after: [p.input, p.output],
            });
        }
        if let Some(p) = prices.last() {
            for t in m.speed_tiers {
                if let (Some(until), Some(then)) = (t.until, t.then) {
                    all.push(Step {
                        model: m,
                        tier: Some(t.name.0),
                        from: Day::of(&until).next().iso(),
                        before: [p.input * t.mult, p.output * t.mult],
                        after: [p.input * then, p.output * then],
                    });
                }
            }
        }
    }
    crate::sort(&mut all, |a, b| a.from.cmp(&b.from));
    all
}
/// Past changes stay for two months, then make room.
pub fn recent_steps() -> Vec<Step> {
    steps()
        .into_iter()
        .filter(|s| Day::of(crate::today()) - Day::of(&s.from) < 60)
        .collect()
}

fn and(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => (*one).into(),
        [rest @ .., last] => say!(rest.join(", "), " and ", last),
    }
}
const LABS: [&str; 13] = [
    "OpenAI",
    "Anthropic",
    "Google",
    "xAI",
    "Meta",
    "Microsoft",
    "Amazon",
    "DeepSeek",
    "Alibaba",
    "Moonshot AI",
    "Z.ai",
    "MiniMax",
    "StepFun",
];
/// Models that share a rule, named by lab when every priced model from that lab has it.
fn shared<T: PartialEq>(get: impl Fn(&'static Model) -> Option<T>, words: impl Fn(&str, &T) -> String) -> Vec<String> {
    let priced: Vec<&'static Model> = MODELS
        .iter()
        .filter(|m| m.retired.is_none() && m.kind == ModelKind::General && m.prices.is_some())
        .collect();
    let mut groups: Vec<(T, Vec<&'static Model>)> = vec![];
    for m in &priced {
        let Some(rule) = get(m) else { continue };
        match groups.iter_mut().find(|(r, list)| *r == rule && list[0].lab == m.lab) {
            Some((_, list)) => list.push(m),
            None => groups.push((rule, vec![m])),
        }
    }
    let rank = |lab: &str| LABS.iter().position(|l| *l == lab).unwrap_or(LABS.len());
    crate::sort(&mut groups, |a, b| rank(&a.1[0].lab).cmp(&rank(&b.1[0].lab)));
    groups
        .iter()
        .map(|(rule, list)| {
            let whole_lab = list.len() > 1 && list.len() == priced.iter().filter(|m| m.lab == list[0].lab).count();
            let who = if whole_lab {
                list[0].lab.0.to_string()
            } else {
                and(&list.iter().map(|m| m.name.0).collect::<Vec<_>>())
            };
            words(&who, rule)
        })
        .collect()
}
fn k(n: u32) -> String {
    say!(crate::words::grouped(u64::from(n / 1000)), "K")
}

/// The rules the calculator applies, in words.
pub fn price_rules() -> Vec<String> {
    let mut all = shared(
        |m| {
            m.long_context
                .map(|l| (l.over, l.input_mult.to_bits(), l.output_mult.to_bits()))
        },
        |who, &(over, i, o)| {
            say!(
                who,
                ": requests over ",
                k(over),
                " input tokens pay ",
                trim(f64::from_bits(i)),
                "× input and ",
                trim(f64::from_bits(o)),
                "× output for the whole request."
            )
        },
    );
    all.extend(shared(
        |m| {
            let t = m.tier?;
            let now = m.prices?.0.last()?;
            Some((
                t.over,
                t.at_least,
                t.input.to_bits(),
                t.output.to_bits(),
                now.input.to_bits(),
                now.output.to_bits(),
            ))
        },
        |who, &(over, at_least, i, o, ni, no)| {
            say!(
                who,
                ": prompts ",
                if at_least {
                    say!("of ", k(over), " tokens or more")
                } else {
                    say!("over ", k(over), " tokens")
                },
                " pay ",
                rate(f64::from_bits(i)),
                " / ",
                rate(f64::from_bits(o)),
                " instead of ",
                rate(f64::from_bits(ni)),
                " / ",
                rate(f64::from_bits(no)),
                ", for the whole request."
            )
        },
    ));
    all.extend(shared(
        |m| (m.long_decode && m.max_output.is_some()).then(|| m.max_output.unwrap_or(0)),
        |who, out| {
            say!(
                who,
                ": ",
                crate::words::grouped(u64::from(*out)),
                " output tokens by default. Long decode lifts that, up to the whole context window."
            )
        },
    ));
    all
}
pub fn speed_rules() -> Vec<String> {
    shared(
        |m| {
            (!m.speed_tiers.is_empty()).then(|| {
                m.speed_tiers
                    .iter()
                    .map(|t| {
                        (
                            t.name.0,
                            t.mult.to_bits(),
                            t.until.map(|d| d.0),
                            t.then.map(f64::to_bits),
                        )
                    })
                    .collect::<Vec<_>>()
            })
        },
        |who, tiers| {
            let parts: Vec<String> = tiers
                .iter()
                .map(|(name, mult, until, then)| {
                    say!(
                        *name,
                        " is ",
                        trim(f64::from_bits(*mult)),
                        "×",
                        match (until, then) {
                            (Some(d), Some(t)) =>
                                say!(" until ", long_date(d), ", then ", trim(f64::from_bits(*t)), "×"),
                            _ => String::new(),
                        }
                    )
                })
                .collect();
            say!(
                who,
                ": ",
                and(&parts.iter().map(String::as_str).collect::<Vec<_>>()),
                " the token price."
            )
        },
    )
}
/// What turning effort down one step does to the newest upgraded model.
pub fn effort_example() -> Option<String> {
    let (now, _) = crate::models::newest_upgrade()?;
    let mut all: Vec<_> = now
        .efforts
        .iter()
        .filter(|e| e.task_cost > 0.0 && e.index > 0.0)
        .collect();
    crate::sort(&mut all, |a, b| b.index.total_cmp(&a.index));
    let part = |e: &facts::Effort| {
        say!(
            crate::words::fixed(e.index, 1),
            " at ",
            crate::models::effort_name(&e.level),
            " effort, for ",
            crate::words::price(e.task_cost),
            " per benchmark task"
        )
    };
    let (top, next) = (all.first()?, all.get(1)?);
    Some(say!(
        "For example, ",
        now.name.0,
        " scores ",
        part(top),
        ". It scores ",
        part(next),
        "."
    ))
}
/// Whether a model is gone by the build day.
pub fn gone(m: &Model) -> bool {
    retired(m, crate::today())
}
