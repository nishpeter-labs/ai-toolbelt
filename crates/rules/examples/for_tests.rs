//! The rules' answers the browser tests check pages against, as JSON: `cargo run -q -p rules --example for_tests`.
//! tests/rules.ts reads it, so a page and these rules can't quietly disagree.
use facts::{Band, MODELS, ModelKind};
use rules::{
    apps::{ANY_BUDGET, Feature, Need, Picks, pick, task},
    models::{active, comparable, comparisons, map_start, newest_upgrade, sample_cost, score},
    prices::steps,
};

fn text(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out += "\\\"",
            '\\' => out += "\\\\",
            '\n' => out += "\\n",
            c => out.push(c),
        }
    }
    out + "\""
}
fn list(items: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", items.into_iter().collect::<Vec<_>>().join(","))
}
fn num(n: f64) -> String {
    if n.is_finite() { format!("{n}") } else { "null".into() }
}
fn picks(p: &Picks) -> String {
    let row = |r: &rules::apps::Row| {
        format!(
            "{{\"app\":{},\"name\":{},\"plan\":{},\"price\":{}}}",
            text(&r.app.id),
            text(&r.app.name),
            text(&r.plan.name),
            num(r.plan.price)
        )
    };
    let start = p.start().map_or("null".into(), |s| {
        format!("{{\"app\":{},\"why\":{}}}", text(&s.first[0].app.id), text(&s.why))
    });
    let equals = p.equals().map_or("null".into(), |s| {
        format!(
            "{{\"apps\":{},\"why\":{}}}",
            list(s.first.iter().map(|r| text(&r.app.id))),
            text(&s.why)
        )
    });
    format!(
        "{{\"fit\":{},\"close\":{},\"start\":{start},\"equals\":{equals}}}",
        list(p.fit.iter().map(row)),
        list(p.close.iter().map(row))
    )
}

fn main() {
    // Today, as the site build counts it: TODAY when set, otherwise the clock.
    rules::set_today(&std::env::var("TODAY").unwrap_or_else(|_| facts::Day::today().iso()));
    let need = |id: &str, extra: Vec<Feature>| Need {
        task: task(id).unwrap(),
        extra,
        usage: Band::Occasional,
        reports: None,
    };
    let mut out = vec![];
    out.push(format!("\"today\":{}", text(rules::today())));
    // Free plans for each task, and for writing with file uploads: Home and the finder count them in words.
    let tasks = facts::JOBS
        .iter()
        .map(|j| format!("{}:{}", text(&j.id), picks(&pick(&need(&j.id, vec![]), 0.0))))
        .collect::<Vec<_>>()
        .join(",");
    out.push(format!("\"free\":{{{tasks}}}"));
    out.push(format!(
        "\"freeWithUploads\":{}",
        picks(&pick(&need("writing", vec![Feature::Uploads]), 0.0))
    ));
    let any = facts::JOBS
        .iter()
        .map(|j| format!("{}:{}", text(&j.id), picks(&pick(&need(&j.id, vec![]), ANY_BUDGET))))
        .collect::<Vec<_>>()
        .join(",");
    out.push(format!("\"anyBudget\":{{{any}}}"));
    out.push(format!(
        "\"comparisons\":{}",
        list(comparisons().into_iter().map(|(id, label, names, ids)| format!(
            "{{\"id\":{},\"label\":{},\"names\":{},\"ids\":{}}}",
            text(id),
            text(&label),
            text(&names),
            list(ids.into_iter().map(text))
        )))
    ));
    out.push(format!("\"mapStart\":{}", text(map_start())));
    out.push(format!(
        "\"upgrade\":{}",
        newest_upgrade().map_or("null".into(), |(now, was)| list([text(&now.id), text(&was.id)]))
    ));
    // Home's score chart: every model with a score and a price, lowest first.
    let mut scored: Vec<(&str, &str, f64)> = active()
        .filter(|m| comparable(m))
        .filter_map(|m| score(m).map(|s| (m.id.0, m.name.0, s.index)))
        .collect();
    scored.sort_by(|a, b| a.2.total_cmp(&b.2));
    out.push(format!(
        "\"scored\":{}",
        list(scored.into_iter().map(|(id, name, s)| format!(
            "{{\"id\":{},\"name\":{},\"score\":{}}}",
            text(id),
            text(name),
            num(s)
        )))
    ));
    out.push(format!(
        "\"priceSteps\":{}",
        list(steps().into_iter().map(|s| format!(
            "{{\"model\":{},\"name\":{},\"page\":{},\"from\":{},\"tier\":{},\"input\":[{},{}]}}",
            text(&s.model.id),
            text(&s.model.name),
            text(&format!("/models/{}", rules::models::slug(&s.model.name))),
            text(&s.from),
            s.tier.map_or("null".into(), text),
            text(&rules::words::rate(s.before[0])),
            text(&rules::words::rate(s.after[0]))
        )))
    ));
    // What reading 75,000 words and writing 7,500 costs today, for every model you can call.
    let sample = active()
        .filter(|m| m.kind == ModelKind::General)
        .filter_map(|m| sample_cost(m, rules::today()).map(|c| format!("{}:{}", text(&m.id), num(c))))
        .collect::<Vec<_>>()
        .join(",");
    out.push(format!("\"sampleCost\":{{{sample}}}"));
    out.push(format!(
        "\"retired\":{}",
        list(
            MODELS
                .iter()
                .filter(|m| rules::models::retired(m, rules::today()))
                .map(|m| text(&m.id))
        )
    ));
    println!("{{{}}}", out.join(","));
}
