//! Up to four API models side by side (`/compare`).
use crate::{
    bits::{Tile, address, credit, encode, icon, icon_with, raw, settings, term},
    directory::{EFFORTS, effort_label},
    frame::{Page, Section},
    icon::Icon,
    model::{lab_tile, path},
};
use facts::{DATES, MODELS, Model, TABLE_IDS};
use maud::{Html, html};
use rules::{
    models::{At, active, comparisons, eff_at, price_at, retired, sample_cost, tier_mult},
    say, today,
    words::{date, fixed, grouped, price, rate, trim},
};

#[derive(Clone)]
pub struct Compare {
    pub ids: Vec<&'static str>,
    pub effort: &'static str,
    pub diff: bool,
    missing: bool,
}
impl Compare {
    pub fn read(query: &str) -> Compare {
        let set = settings(query);
        let get = |k: &str| set.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str());
        let asked: Vec<&str> = get("m").unwrap_or("").split(',').filter(|s| !s.is_empty()).collect();
        let mut ids: Vec<&'static str> = vec![];
        for a in &asked {
            if let Some(m) = MODELS.iter().find(|m| m.id == *a)
                && !ids.contains(&m.id.0)
                && ids.len() < 4
            {
                ids.push(m.id.0);
            }
        }
        Compare {
            missing: asked.iter().any(|a| !MODELS.iter().any(|m| m.id == *a)),
            ids,
            effort: EFFORTS
                .iter()
                .copied()
                .find(|e| Some(*e) == get("effort"))
                .unwrap_or(""),
            diff: get("diff") == Some("1"),
        }
    }
    pub fn query(&self) -> String {
        let mut q = String::new();
        if !self.ids.is_empty() {
            q += &say!("m=", encode(&self.ids.join(",")));
        }
        if !self.effort.is_empty() {
            if !q.is_empty() {
                q.push('&');
            }
            q += &say!("effort=", self.effort);
        }
        if self.diff {
            if !q.is_empty() {
                q.push('&');
            }
            q += "diff=1";
        }
        q
    }
    pub fn address(&self) -> String {
        address("/compare", &self.query())
    }
    pub fn change(&mut self, k: &str, v: &str) -> bool {
        match k {
            "add" => {
                if let Some(m) = MODELS.iter().find(|m| m.id == *v)
                    && !self.ids.contains(&m.id.0)
                    && self.ids.len() < 4
                {
                    self.ids.push(m.id.0);
                }
            }
            "remove" => self.ids.retain(|id| *id != v),
            "clear" => self.ids.clear(),
            "pick" => {
                self.ids = v
                    .split(',')
                    .filter_map(|id| MODELS.iter().find(|m| m.id == *id).map(|m| m.id.0))
                    .take(4)
                    .collect();
            }
            "effort" => self.effort = EFFORTS.iter().copied().find(|e| *e == v).unwrap_or(""),
            "diff" => self.diff = !self.diff,
            _ => return false,
        }
        self.missing = false;
        true
    }
    fn models(&self) -> Vec<&'static Model> {
        self.ids
            .iter()
            .filter_map(|id| MODELS.iter().find(|m| m.id == *id))
            .collect()
    }
}

/// What a whole selection shows, said only when every model has the measurement.
fn notes(models: &[&'static Model], effort: &str) -> Vec<String> {
    if models.len() < 2 {
        return vec![];
    }
    let pair = models.len() == 2;
    let mut out = vec![];
    let scores: Vec<Option<At>> = models.iter().map(|m| eff_at(m, effort)).collect();
    if scores.iter().all(Option::is_some) {
        // Whole points, as Artificial Analysis shows them.
        let idx: Vec<f64> = scores.iter().map(|s| s.map_or(0.0, |s| s.index.round())).collect();
        let top = idx.iter().copied().fold(f64::MIN, f64::max);
        let low = idx.iter().copied().fold(f64::MAX, f64::min);
        let delta = fixed(top - low, 0);
        let leader = models[idx.iter().position(|v| *v == top).unwrap_or(0)].name.0;
        if delta == "0" {
            out.push(say!("The Intelligence Index scores are tied at ", fixed(top, 0), "."));
        } else if pair {
            out.push(say!(
                leader,
                " scores ",
                delta,
                if delta == "1" { " point" } else { " points" },
                " higher on the Intelligence Index."
            ));
        } else if idx.iter().filter(|v| **v == top).count() == 1 {
            out.push(say!(
                leader,
                " has the highest Intelligence Index score (",
                fixed(top, 0),
                ")."
            ));
        }
    }
    let prices: Vec<Option<f64>> = models.iter().map(|m| sample_cost(m, today())).collect();
    if prices.iter().all(Option::is_some) {
        let p: Vec<f64> = prices.iter().map(|v| v.unwrap_or(0.0)).collect();
        let (low, high) = (
            p.iter().copied().fold(f64::MAX, f64::min),
            p.iter().copied().fold(f64::MIN, f64::max),
        );
        let cheapest = models[p.iter().position(|v| *v == low).unwrap_or(0)].name.0;
        if (high - low).abs() < 1e-9 {
            out.push(say!(
                if pair { "Both cost " } else { "All cost " },
                price(low),
                " per sample request."
            ));
        } else if pair && price(low) != price(high) {
            out.push(say!(
                cheapest,
                " costs ",
                price(high - low),
                " less per sample request."
            ));
        } else if !pair && p.iter().filter(|v| price(**v) == price(low)).count() == 1 {
            out.push(say!(cheapest, " has the lowest sample cost (", price(low), ")."));
        }
    }
    let closed: Vec<&str> = models.iter().filter(|m| m.restricted).map(|m| m.name.0).collect();
    if let [rest @ .., last] = &closed[..] {
        out.push(say!(
            "Only approved partners can use ",
            if rest.is_empty() {
                String::new()
            } else {
                say!(rest.join(", "), " and ")
            },
            *last,
            "."
        ));
    }
    if pair
        && let (Some(a), Some(b)) = (scores[0], scores[1])
        && price(a.task_cost) != price(b.task_cost)
    {
        out.push(say!(
            models[usize::from(a.task_cost >= b.task_cost)].name.0,
            " costs ",
            price((a.task_cost - b.task_cost).abs()),
            " less per benchmark task."
        ));
    }
    out
}

/// The chosen models on four plain questions. Bars start at zero, and the best answer is lit.
/// One row of the head-to-head: the question, what's measured, each model's value, and how to show it.
struct Measure<'a> {
    ask: &'a str,
    name: &'a str,
    values: Vec<Option<f64>>,
    /// Whether more is better.
    more: bool,
    /// Measured by Artificial Analysis, so a gap means it wasn't tested.
    tested: bool,
    show: &'a dyn Fn(f64) -> String,
}

fn head_to_head(models: &[&'static Model], effort: &str) -> Html {
    let ctx = |v: f64| {
        if v >= 1e6 {
            say!(trim((v / 1e6 * 100.0).round() / 100.0), "M")
        } else {
            say!(fixed(v / 1e3, 0), "K")
        }
    };
    let measures = [
        Measure {
            ask: "How smart is it?",
            name: "Intelligence Index",
            values: models.iter().map(|m| eff_at(m, effort).map(|e| e.index)).collect(),
            more: true,
            tested: true,
            show: &|v| fixed(v, 0),
        },
        Measure {
            ask: "What does it cost?",
            name: "To read 75,000 words and write 7,500",
            values: models.iter().map(|m| sample_cost(m, today())).collect(),
            more: false,
            tested: false,
            show: &price,
        },
        Measure {
            ask: "How fast does it write?",
            name: "Tokens a second",
            values: models.iter().map(|m| m.speed.and_then(|s| s.tps)).collect(),
            more: true,
            tested: false,
            show: &|v| trim(v),
        },
        Measure {
            ask: "How much can it read at once?",
            name: "Context window, in tokens",
            values: models.iter().map(|m| m.context.map(f64::from)).collect(),
            more: true,
            tested: false,
            show: &ctx,
        },
    ];
    html! {
        section.h2h-grid aria-label="Selected models on each measure" {
            @for Measure {ask, name, values, more, tested, show} in &measures {
                @let known: Vec<f64> = values.iter().flatten().copied().collect();
                @let top = known.iter().copied().fold(f64::MIN, f64::max);
                @let distinct = known.iter().any(|v| *v != known[0]);
                @let best = (known.len() > 1 && distinct).then(|| {
                    if *more {
                        top
                    } else {
                        known.iter().copied().fold(f64::MAX, f64::min)
                    }
                });
                div.h2h-card {
                    h2 {
                        (ask)
                        small {
                            (name)
                            @if best.is_some() { (if *more {". Longer is better."} else {". Shorter is better."}) }
                        }
                    }
                    ul {
                        @for (m, v) in models.iter().zip(values) {
                            li class=[(v.is_some() && *v == best).then_some("is-best")] {
                                (lab_tile(&m.lab, Tile::Small))
                                span { (m.name.0) }
                                @match v {
                                    Some(v) => strong { (show(*v)) },
                                    None => small { (if *tested {"Not tested"} else {"Not published"}) },
                                }
                                i aria-hidden="true" {
                                    b
                                        style={
                                            "width:"
                                            (v.map_or("0".into(), |v| say!(fixed((v / top * 100.0).max(1.5), 1), "%")))
                                        } {}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

struct Row {
    label: Html,
    plain: &'static str,
    values: Vec<Option<(f64, String)>>,
    more: i8,
    untested: bool,
}
fn rows(models: &[&'static Model], effort: &str) -> Vec<(&'static str, Vec<Row>)> {
    let day = today();
    let num = |get: &dyn Fn(&'static Model) -> Option<f64>, show: &dyn Fn(f64, &'static Model) -> String| {
        models
            .iter()
            .map(|m| get(m).map(|v| (v, show(v, m))))
            .collect::<Vec<_>>()
    };
    let text = |get: &dyn Fn(&'static Model) -> Option<String>| {
        models.iter().map(|m| get(m).map(|t| (f64::NAN, t))).collect::<Vec<_>>()
    };
    let row = |label: Html, plain, values, more, untested| Row {
        label,
        plain,
        values,
        more,
        untested,
    };
    vec![
        (
            "Capability",
            vec![
                row(
                    term("intelligence-index", "Intelligence Index"),
                    "Intelligence Index",
                    num(&|m| eff_at(m, effort).map(|e| e.index), &|v, _| fixed(v, 0)),
                    1,
                    true,
                ),
                row(
                    html! { "Benchmark minutes / task" },
                    "Benchmark minutes / task",
                    num(&|m| eff_at(m, effort).and_then(|e| e.task_minutes), &|v, _| {
                        say!(trim(v), " min")
                    }),
                    -1,
                    true,
                ),
                row(
                    html! { "Inputs → output" },
                    "Inputs → output",
                    text(&|m| Some(m.modalities.0.into())),
                    0,
                    false,
                ),
            ],
        ),
        (
            "Pricing",
            vec![
                row(
                    html! { "Input / 1M tokens" },
                    "Input / 1M tokens",
                    num(&|m| price_at(m, day).map(|p| p.input), &|v, _| rate(v)),
                    -1,
                    false,
                ),
                row(
                    html! { "Cached input / 1M" },
                    "Cached input / 1M",
                    num(&|m| price_at(m, day).and_then(|p| p.cached), &|v, _| rate(v)),
                    -1,
                    false,
                ),
                row(
                    html! { "Output / 1M tokens" },
                    "Output / 1M tokens",
                    num(&|m| price_at(m, day).map(|p| p.output), &|v, _| rate(v)),
                    -1,
                    false,
                ),
                row(
                    html! { "Batch output / 1M" },
                    "Batch output / 1M",
                    num(&|m| price_at(m, day).and_then(|p| p.batch_out), &|v, _| rate(v)),
                    -1,
                    false,
                ),
                row(
                    html! { "Faster tiers" },
                    "Faster tiers",
                    text(&|m| {
                        if !m.speed_tiers.is_empty() {
                            Some(
                                m.speed_tiers
                                    .iter()
                                    .map(|t| say!(t.name.0, " ", trim(tier_mult(t, day)), "×"))
                                    .collect::<Vec<_>>()
                                    .join(", "),
                            )
                        } else if m.prices.is_some() {
                            Some("None offered".into())
                        } else {
                            None
                        }
                    }),
                    0,
                    false,
                ),
                row(
                    html! { "Sample request" },
                    "Sample request (100K in, 10K out)",
                    num(&|m| sample_cost(m, day), &|v, _| price(v)),
                    -1,
                    false,
                ),
                row(
                    html! { "Benchmark cost / task" },
                    "Benchmark cost / task",
                    num(&|m| eff_at(m, effort).map(|e| e.task_cost), &|v, _| price(v)),
                    -1,
                    true,
                ),
            ],
        ),
        (
            "Cost per benchmark task, by effort",
            ["low", "medium", "high", "xhigh", "max"]
                .into_iter()
                .map(|lv| {
                    row(
                        html! { (effort_label(lv)) },
                        ["Effort: ", effort_label(lv)].concat().leak(),
                        num(&|m| eff_at(m, lv).map(|e| e.task_cost), &|v, m| {
                            say!(
                                price(v),
                                " · ",
                                eff_at(m, lv).map_or("—".into(), |e| fixed(e.index, 0)),
                                " pts"
                            )
                        }),
                        -1,
                        true,
                    )
                })
                .collect(),
        ),
        (
            "Limits & caveats",
            vec![
                row(
                    term("context-window", "Context window"),
                    "Context window",
                    num(&|m| m.context.map(f64::from), &|v, _| {
                        say!(grouped(v as u64), " tokens")
                    }),
                    1,
                    false,
                ),
                row(
                    html! { "Max output" },
                    "Max output",
                    num(&|m| m.max_output.map(f64::from), &|v, _| {
                        say!(grouped(v as u64), " tokens")
                    }),
                    1,
                    false,
                ),
                row(
                    html! { "Access" },
                    "Access",
                    text(&|m| Some(m.access.0.into())),
                    0,
                    false,
                ),
                row(
                    html! { "Watch for" },
                    "Watch for",
                    text(&|m| Some(m.caution.0.into())),
                    0,
                    false,
                ),
            ],
        ),
    ]
}
fn same(r: &Row) -> bool {
    let s: Vec<&str> = r
        .values
        .iter()
        .map(|v| v.as_ref().map_or("", |v| v.1.as_str()))
        .collect();
    s.iter().all(|x| *x == s[0])
}

/// The comparison as Markdown, cells separated by tabs.
pub fn markdown(c: &Compare) -> String {
    let models = c.models();
    let mut out = vec![
        [if c.effort.is_empty() {
            "Metric".to_string()
        } else {
            say!("Metric (", effort_label(c.effort), " effort)")
        }]
        .into_iter()
        .chain(models.iter().map(|m| m.name.0.to_string()))
        .collect::<Vec<_>>()
        .join("\t"),
    ];
    for (_, group) in rows(&models, c.effort) {
        for r in group {
            if c.diff && models.len() >= 2 && same(&r) {
                continue;
            }
            out.push(
                std::iter::once(r.plain.to_string())
                    .chain(r.values.iter().map(|v| {
                        v.as_ref().map_or_else(
                            || (if r.untested { "Not tested" } else { "Not published" }).into(),
                            |v| v.1.clone(),
                        )
                    }))
                    .collect::<Vec<_>>()
                    .join("\t"),
            );
        }
    }
    out.join("\n")
}

pub fn view(c: &Compare) -> Html {
    let models = c.models();
    let said = notes(&models, c.effort);
    // The calculator opens on the same sample request this page prices, so the numbers match.
    let estimate = say!(
        "/cost?m=",
        encode(&c.ids.join(",")),
        "&in=100000&out=10000&req=1&example=1"
    );
    html! {
        section.page-hero {
            div.container {
                h1.page-title { "Compare models" }
                p class=(if said.is_empty() {"page-lead"} else {"compare-verdict"}) aria-live="polite" {
                    @if said.is_empty() {
                        "Put up to four models side by side on score, cost and speed."
                    } @else {
                        (said.join(" "))
                    }
                }
                div.compare-picks {
                    @for m in &models {
                        span.compare-pick data-key=(m.id.0) {
                            (lab_tile(&m.lab, Tile::Medium))
                            strong { (m.name.0) }
                            button
                                type="button"
                                data-set={ "remove=" (m.id.0) }
                                aria-label={ "Take out " (m.name.0) } {
                                (icon(Icon::X, 16))
                            }
                        }
                    }
                    @if models.len() < 4 {
                        select.select-pill data-set="add" aria-label="Add a model to compare" {
                            option value="" selected { "Add a model" }
                            @for m in active().filter(|m| !c.ids.contains(&m.id.0)) {
                                option value=(m.id.0) { (m.name.0) " · " (m.lab.0) }
                            }
                        }
                    }
                }
                @if !models.is_empty() {
                    div.comparison-actions {
                        a.btn.btn-primary href=(estimate) { (icon(Icon::Calculator, 15)) " Estimate these models" }
                        button.btn type="button" data-do="copy" data-copy=(c.address()) {
                            (icon(Icon::Share2, 15))
                            " Share selection"
                        }
                        button.btn type="button" data-do="export" data-kind="md" { (icon(Icon::Copy, 15)) " Markdown" }
                        button.btn.btn-ghost type="button" data-set="clear=" { "Clear all" }
                    }
                }
            }
        }
        div.container.compare-page {
            @for m in models.iter().filter(|m| retired(m, today())) {
                @if let Some(next) = m.superseded.and_then(|s| MODELS.iter().find(|x| x.id == s)) {
                    p role="status" {
                        (m.name.0)
                        " was retired on "
                        (date(m.retired.map_or("", |d| d.0)))
                        ". Its replacement is "
                        a.text-link href=(path(next)) { (next.name.0) }
                        "."
                    }
                }
            }
            @if c.missing {
                p role="status" { "A model in this link is no longer listed. You can add another model above." }
            }
            @let untested: Vec<&str> = models
                .iter()
                .filter(|m| m.score_version.is_none() && eff_at(m, c.effort).is_none())
                .map(|m| m.name.0)
                .collect();
            @let older: Vec<&str> = models
                .iter()
                .filter(|m| m.score_version.is_some())
                .map(|m| m.name.0)
                .collect();
            @if !older.is_empty() {
                p role="status" {
                    "Artificial Analysis hasn’t rescored "
                    (older.join(" or "))
                    " on "
                    (DATES.score_version.0)
                    ". Older scores can’t be compared, so they’re left out."
                }
            }
            @if !c.effort.is_empty() && !untested.is_empty() {
                p role="status" {
                    "No score "
                    (if c.effort == "non-reasoning" {
                        "without reasoning".into()
                    } else {
                        say!("at ", effort_label(c.effort), " effort")
                    })
                    " for "
                    (untested.join(", "))
                    ". Change effort to see other results."
                }
            }
            @if models.is_empty() {
                section aria-labelledby="start-heading" {
                    div.section-head {
                        div {
                            h2 #start-heading { "Choose models to compare" }
                            p {
                                "Add one above, tick them in the "
                                a.text-link href="/models" { "model directory" }
                                ", or start with one of these."
                            }
                        }
                    }
                    div.compare-quick {
                        @for (_, label, names, ids) in comparisons() {
                            button type="button" data-set={ "pick=" (ids.join(",")) } {
                                span.quick-logos { @for lab in labs_of(&ids) { (lab_tile(lab, Tile::Medium)) } }
                                strong.display { (label) }
                                span { (names) }
                            }
                        }
                    }
                }
            } @else {
                @if models.len() >= 2 { (head_to_head(&models, c.effort)) }
                div.section-head.compare-tools {
                    div {
                        h2 { "Every detail, side by side" }
                        p {
                            "A green tick marks the best value in a row: lower for prices and time, higher for scores "
                            "and limits."
                        }
                    }
                    div {
                        select.select-pill aria-label="Comparison effort" data-set="effort" {
                            @for e in EFFORTS {
                                option value=(e) selected[e == c.effort] {
                                    @if e.is_empty() { "Each model’s main score" } @else { (effort_label(e)) " effort" }
                                }
                            }
                        }
                        label.compare-diff {
                            input type="checkbox" checked[c.diff] data-set="diff=";
                            " Show differences only"
                        }
                    }
                }
                @if models.len() > 2 { p.comparison-hint { "Scroll sideways to see all " (models.len()) " models" } }
                div.table-shell tabindex="0" role="region" aria-label="Model comparison" {
                    table class={ "data-table compare-table" @if models.len() == 2 { " is-pair" } } {
                        thead {
                            tr {
                                th scope="col" { "Metric" }
                                @for m in &models {
                                    th scope="col" {
                                        div.compare-heading {
                                            div {
                                                span.compare-lab { (lab_dot(&m.lab)) }
                                                a.display.compare-model
                                                    href={
                                                        (path(m))
                                                        @if !c.effort.is_empty() { "?effort=" (c.effort) }
                                                    } {
                                                    (m.name.0)
                                                }
                                                span.compare-role {
                                                    (m.role.0)
                                                    @if m.restricted { ", approved partners only" }
                                                }
                                                @if let Some(t) = m.benchmark_table.filter(|t| TABLE_IDS.contains(&t.0))
                                                {
                                                    a.text-link.compare-evidence href={ "/benchmarks#" (t.0) } {
                                                        (icon(Icon::ChartColumn, 13))
                                                        " Benchmarks"
                                                    }
                                                }
                                            }
                                            button.compare-remove
                                                type="button"
                                                data-set={ "remove=" (m.id.0) }
                                                aria-label={ "Remove " (m.name.0) } {
                                                (icon(Icon::X, 15))
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        tbody {
                            @for (title, group) in rows(&models, c.effort) {
                                @let shown: Vec<&Row> = group
                                    .iter()
                                    .filter(|r| !c.diff || models.len() < 2 || !same(r))
                                    .collect();
                                @if !shown.is_empty() {
                                    tr { td.compare-group colspan=(models.len() + 1) { (title) } }
                                    @for r in shown {
                                        @let nums: Vec<f64> = r
                                            .values
                                            .iter()
                                            .flatten()
                                            .map(|v| v.0)
                                            .filter(|v| !v.is_nan())
                                            .collect();
                                        @let best = (r.more != 0 && nums.len() > 1).then(|| {
                                            if r.more > 0 {
                                                nums.iter().copied().fold(f64::MIN, f64::max)
                                            } else {
                                                nums.iter().copied().fold(f64::MAX, f64::min)
                                            }
                                        });
                                        @let all_best = nums.len() > 1 && nums.iter().all(|v| Some(*v) == best);
                                        tr {
                                            td { (r.label) }
                                            @for v in &r.values {
                                                @let is_best = !all_best
                                                    && best.is_some()
                                                    && v.as_ref().is_some_and(|v| Some(v.0) == best);
                                                td class=[is_best.then_some("compare-best")] {
                                                    @match v {
                                                        None => {
                                                            span.compare-none {
                                                                (if r.untested {"Not tested"} else {"Not published"})
                                                            }
                                                        },
                                                        Some((_, shown)) => {
                                                            span.compare-value {
                                                                @if is_best { (icon_with(Icon::Check, 13, "", "2.5")) }
                                                                (shown)
                                                            }
                                                        },
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                p.compare-basis {
                    "A sample request is 100K input and 10K output tokens, about 75,000 words read and 7,500 written. "
                    "Benchmark tasks use different inputs. "
                    (credit())
                    ". "
                    a.text-link href="/methods" { "How scores work" }
                }
            }
        }
    }
}
/// A lab's logo, small, beside its name.
pub fn lab_dot(lab: &str) -> Html {
    let (name, color) = crate::model::lab_logo(lab);
    html! {
        span.lab-inline {
            svg
                viewBox="0 0 24 24"
                fill="currentColor"
                fill-rule="evenodd"
                style={ "color:" (if lab == "xAI" {"var(--lab-xai)"} else {color}) }
                aria-hidden="true" {
                (raw(crate::logo::logo(name)))
            }
            span { (lab) }
        }
    }
}
fn labs_of(ids: &[&str]) -> Vec<&'static str> {
    let mut labs: Vec<&'static str> = vec![];
    for m in ids.iter().filter_map(|id| MODELS.iter().find(|m| m.id == *id)) {
        if !labs.contains(&m.lab.0) {
            labs.push(m.lab.0);
        }
    }
    labs
}

pub fn page() -> Page {
    Page {
        path: "/compare".into(),
        title: "Compare AI models side by side".into(),
        description: "Compare up to four API models across intelligence, token prices, cached input, per-effort task \
            cost and context limits."
            .into(),
        section: Section::Models,
        active: "",
        styles: &["compare"],
        terms: &["intelligence-index", "context-window"],
        tool: Some("compare"),
        body: html! { div data-tool="compare" data-saved="models" { (view(&Compare::read(""))) } },
    }
}
