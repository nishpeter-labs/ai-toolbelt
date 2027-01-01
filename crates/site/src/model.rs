//! A page for each API model. The effort settings need no code: every answer is in the page already.
use crate::{
    bits::{Tile, encode, icon, report, term, tile},
    frame::{Page, Section},
    icon::Icon,
};
use facts::{CHANGES, Change, DATES, Effort, MODELS, Model, ModelKind, SHORTLISTS, source};
use maud::{Html, html};
use rules::{
    models::{active, best_effort, effort_name, efforts, in_plain, price_at, retired, sample_cost, score},
    say,
    words::{date, fixed, grouped, price, rate, thousands, trim},
};

/// The changes What's new lists for a model, newest first, each linked to its entry there.
fn changes(m: &Model) -> Html {
    let mut list: Vec<&Change> = CHANGES.iter().filter(|c| c.models.contains(&m.id)).collect();
    if list.is_empty() {
        return html! {};
    }
    list.sort_by(|a, b| b.date.0.cmp(a.date.0));
    html! {
        section.band aria-labelledby="h-changes" {
            div.section-head { div { h2 #h-changes { "What changed" } } }
            ol.model-changes {
                @for c in list.iter().take(5) {
                    li {
                        time datetime=(c.date.0) { (date(c.date.0)) }
                        span {
                            a href={ "/changelog#" (crate::info::change_id(c)) } {
                                (c.title.0.replace(" (sources disagree)", ""))
                            }
                            @if c.date.0 > rules::today() { " " span.pill.pill-amber { "Coming up" } }
                        }
                    }
                }
            }
        }
    }
}

pub fn slug(m: &Model) -> String {
    rules::models::slug(&m.name)
}
pub fn path(m: &Model) -> String {
    if m.kind == ModelKind::Specialist {
        say!(crate::frame::SPECIALISTS, "#", m.id.0)
    } else {
        say!("/models/", slug(m))
    }
}
pub fn lab_tile(lab: &str, size: Tile) -> Html {
    let (name, color) = lab_logo(lab);
    tile(name, color, size)
}
/// A lab's logo and colour.
pub fn lab_logo(lab: &str) -> (&'static str, &'static str) {
    match lab {
        "OpenAI" => ("openai", "#0F8A6B"),
        "Anthropic" => ("claude", "#CC623F"),
        "Google" => ("gemini", "#2563EB"),
        "xAI" => ("grok", "currentColor"),
        "Microsoft" => ("microsoft", "#6355D8"),
        "Alibaba" => ("qwen", "#B4469A"),
        "Moonshot AI" => ("moonshot", "#0E7490"),
        "DeepSeek" => ("deepseek", "#3B5BDB"),
        "MiniMax" => ("minimax", "#D9480F"),
        "Z.ai" => ("zai", "#1C7ED6"),
        "Amazon" => ("amazon", "#B36B00"),
        "Meta" => ("meta", "#0866FF"),
        _ => ("stepfun", "#2F9E44"),
    }
}
fn percent(share: f64) -> String {
    say!(fixed(share.clamp(0.0, 1.0) * 100.0, 2), "%")
}
fn ordinal(n: usize) -> String {
    say!(
        n.to_string(),
        match (n % 100, n % 10) {
            (11..=13, _) => "th",
            (_, 1) => "st",
            (_, 2) => "nd",
            (_, 3) => "rd",
            _ => "th",
        }
    )
}

/// Every score as a bar, with this model's lit.
pub fn skyline(rows: &mut [(&'static Model, f64)], lit: &str) -> Html {
    rows.sort_by(|a, b| a.1.total_cmp(&b.1));
    let (low, top) = (rows[0], rows[rows.len() - 1]);
    let here = rows.iter().find(|r| r.0.id == *lit).unwrap_or(&top);
    html! {
        figure.skyline {
            div.sky-bars
                role="img"
                aria-label={
                    "Scores of "
                    (rows.len())
                    " models, from "
                    (low.0.name.0)
                    " at "
                    (fixed(low.1, 0))
                    " to "
                    (top.0.name.0)
                    " at "
                    (fixed(top.1, 0))
                    ". "
                    (here.0.name.0)
                    " scores "
                    (fixed(here.1, 0))
                    "."
                } {
                @for (m, score) in rows.iter() {
                    i.is-lit[m.id == *lit] style={ "height:" (fixed(score / top.1 * 100.0, 1)) "%" } {
                        b { (m.name.0) " " (fixed(*score, 0)) }
                    }
                }
            }
            figcaption.sky-ends {
                span { (low.0.name.0) " " (fixed(low.1, 0)) }
                span { (top.0.name.0) " " (fixed(top.1, 0)) }
            }
        }
    }
}

/// Score against cost for each effort setting.
fn curve(all: &[&Effort], pick: &str) -> Html {
    let mut points = all.to_vec();
    points.sort_by(|a, b| a.task_cost.total_cmp(&b.task_cost));
    let (least, most) = points
        .iter()
        .fold((f64::MAX, 0f64), |(l, h), p| (l.min(p.index), h.max(p.index)));
    let step = if most - least > 24.0 { 10.0 } else { 5.0 };
    let (low, high) = (
        ((least - 2.0) / step).floor() * step,
        ((most + 2.0) / step).ceil() * step,
    );
    let end = points[points.len() - 1].task_cost;
    let x = |c: f64| c / (end * 1.1);
    let y = |s: f64| (high - s) / (high - low);
    let line: String = points
        .iter()
        .enumerate()
        .map(|(i, p)| {
            format!(
                "{}{} {}",
                if i > 0 { "L" } else { "M" },
                fixed(x(p.task_cost) * 1000.0, 1).replace(',', ""),
                fixed(y(p.index) * 1000.0, 1).replace(',', "")
            )
        })
        .collect();
    html! {
        figure.curve {
            figcaption { span { "↑ Intelligence Index" } span { "Cost per benchmark task →" } }
            div.curve-field role="group" aria-label="Intelligence Index against cost per benchmark task, by effort" {
                @for i in 0..((high - low) / step).round() as u32 {
                    @let v = low + f64::from(i) * step;
                    span.curve-y style={ "top:" (percent(y(v))) } { (trim(v)) }
                }
                svg viewBox="0 0 1000 1000" preserveAspectRatio="none" aria-hidden="true" {
                    path.curve-area
                        d={
                            (line)
                            "L"
                            (fixed(x(end) * 1000.0, 1))
                            " 1000H"
                            (fixed(x(points[0].task_cost) * 1000.0, 1))
                            "Z"
                        } {}
                    path.curve-line d=(line) {}
                }
                @for (i, p) in points.iter().enumerate() {
                    @let crowded = points[i + 1..].iter().any(|q| {
                        (x(q.task_cost) - x(p.task_cost)).abs() < 0.1 && (y(q.index) - y(p.index)).abs() < 0.12
                    });
                    label
                        class={
                            "curve-point"
                            @if p.level == *pick { " is-pick" }
                            @if x(p.task_cost) < 0.32 { " is-early" }
                            @if crowded { " is-below" }
                        }
                        for={ "effort-" (p.level.0) }
                        style={ "left:" (percent(x(p.task_cost))) ";top:" (percent(y(p.index))) }
                        title={
                            (effort_name(&p.level))
                            " effort: index "
                            (fixed(p.index, 0))
                            ", "
                            (price(p.task_cost))
                            " per task"
                        } {
                        span { (effort_name(&p.level)) }
                    }
                }
                span.curve-x style="left:0" { "$0" }
                span.curve-x style={ "left:" (percent(x(end))) } { (price(end)) }
            }
        }
    }
}

fn efforts_section(m: &'static Model, day: &str) -> Html {
    let all = efforts(m);
    let Some((best, why)) = best_effort(m) else {
        return html! {};
    };
    let least = all
        .iter()
        .find(|e| e.level != "non-reasoning")
        .copied()
        .unwrap_or(all[0]);
    let tiers: Vec<(&str, f64)> = std::iter::once(("Standard", 1.0))
        .chain(m.speed_tiers.into_iter().map(|t| {
            (
                t.name.0,
                match (t.until, t.then) {
                    (Some(u), Some(then)) if day > u.0 => then,
                    _ => t.mult,
                },
            )
        }))
        .collect();
    let biggest = all.iter().filter_map(|e| e.output_tokens).fold(1.0, f64::max);
    let name = m.name.0.trim_start_matches("Claude ").trim_start_matches("Gemini 4 ");
    let times = |e: &Effort| e.task_cost / least.task_cost;
    html! {
        section.band aria-labelledby="h-effort" {
            div.section-head {
                div {
                    h2 #h-effort { "How long should it think?" }
                    p {
                        "This setting is called "
                        (term("effort", "reasoning effort"))
                        ". More can improve the answer, but you pay for the extra "
                        (term("thinking-tokens", "thinking tokens"))
                        "."
                    }
                }
                span.pill.pill-emerald { "Recommended start: " (effort_name(&best.level)) }
            }
            div.effort {
                @for e in &all {
                    input.sr-only
                        type="radio"
                        name="effort"
                        id={ "effort-" (e.level.0) }
                        value=(e.level.0)
                        checked[std::ptr::eq(*e, best)]
                        aria-label={ (effort_name(&e.level)) " effort" };
                }
                @for (i, (t, _)) in tiers.iter().enumerate() {
                    @if tiers.len() > 1 {
                        input.sr-only
                            type="radio"
                            name="tier"
                            id={ "tier-" (i) }
                            value=(i)
                            checked[i == 0]
                            aria-label={ (t) " speed" };
                    }
                }
                div.effort-panel {
                    div {
                        (curve(&all, &best.level))
                        p {
                            strong { "Start at " (effort_name(&best.level)) "." }
                            " "
                            (why)
                            " Rule: cheapest setting within 2 points of the model’s best score."
                        }
                    }
                    div.effort-side {
                        div.filter-group {
                            @for e in &all {
                                label.chip for={ "effort-" (e.level.0) } {
                                    (effort_name(&e.level))
                                    @if std::ptr::eq(*e, best) { " ★" }
                                }
                            }
                        }
                        @for e in &all {
                            @for (i, (tier, k)) in tiers.iter().enumerate() {
                                div.effort-at data-for={ (e.level.0) " " (i) } {
                                    div.cost-kpi-row {
                                        div.kpi-tile { b { (fixed(e.index, 0)) } span { "Index score" } }
                                        div.kpi-tile { b { (price(e.task_cost * k)) } span { "Per task" } }
                                        div.kpi-tile {
                                            b {
                                                @if std::ptr::eq(*e, least) { "1×" } @else { (fixed(times(e), 1)) "×" }
                                            }
                                            span { "vs " (effort_name(&least.level)) }
                                        }
                                    }
                                    @let think = e.reasoning_tokens;
                                    @let answer = think.and_then(|t| Some(e.output_tokens? - t));
                                    @let total = e.output_tokens;
                                    div {
                                        div.token-stack-bar aria-hidden="true" {
                                            div.token-think
                                                style={
                                                    "width:"
                                                    (fixed(think.or(total).unwrap_or(0.0) / biggest * 100.0, 1))
                                                    "%"
                                                } {}
                                            div.token-ans
                                                style={
                                                    "width:"
                                                    (fixed(answer.unwrap_or(0.0) / biggest * 100.0, 1))
                                                    "%"
                                                } {}
                                        }
                                        p.token-key {
                                            @if think.is_some() {
                                                span {
                                                    i.token-think {}
                                                    "Thinking "
                                                    strong { (think.map_or("—".into(), thousands)) }
                                                }
                                                span {
                                                    i.token-ans {}
                                                    "Answer "
                                                    strong { (answer.map_or("—".into(), thousands)) }
                                                }
                                            } @else {
                                                span {
                                                    i.token-think {}
                                                    "Thinking and answer "
                                                    strong { (total.map_or("—".into(), thousands)) }
                                                }
                                            }
                                            span { "tokens per task" }
                                        }
                                    }
                                    @let versus = html! {
                                        (price(e.task_cost))
                                        " per task"
                                        @if std::ptr::eq(*e, least) {
                                            ", the cheapest setting."
                                        } @else {
                                            ", "
                                            (fixed(times(e), 1))
                                            "× "
                                            (effort_name(&least.level))
                                            @let gap = e.index.round() - least.index.round();
                                            @if gap == 0.0 {
                                                ", for the same score."
                                            } @else {
                                                ", for "
                                                (if gap > 0.0 {"+"} else {"−"})
                                                (fixed(gap.abs(), 0))
                                                @if gap.abs() == 1.0 { " point." } @else { " points." }
                                            }
                                        }
                                    };
                                    p {
                                        "At "
                                        (effort_name(&e.level))
                                        ", "
                                        (name)
                                        @if let (Some(t), Some(a)) = (think, answer) {
                                            " thinks for about "
                                            (thousands(t))
                                            " tokens per task, then writes about "
                                            (thousands(a))
                                            " more as its answer: "
                                        } @else if let Some(t) = total {
                                            " writes about "
                                            (thousands(t))
                                            " tokens per task, thinking included: "
                                        } @else {
                                            " scores "
                                            (fixed(e.index, 0))
                                            " for "
                                        }
                                        (versus)
                                        @if i > 0 {
                                            " On "
                                            (tier)
                                            ", the same work costs "
                                            (price(e.task_cost * k))
                                            "."
                                        }
                                    }
                                    @if let Some(p) = price_at(m, day) {
                                        p.effort-fine {
                                            "Output rate: "
                                            (rate(p.output * k))
                                            "/1M"
                                            @if i > 0 { " on " (tier) }
                                            " at every effort level. Thinking tokens are billed as output."
                                        }
                                    }
                                }
                            }
                        }
                        @if tiers.len() > 1 {
                            div.filter-group {
                                span { (term("speed-tier", "Speed tier")) }
                                @for (i, (t, k)) in tiers.iter().enumerate() {
                                    label.chip for={ "tier-" (i) } { (t) @if i > 0 { " (" (trim(*k)) "×)" } }
                                }
                            }
                        }
                    }
                }
                details.full-details {
                    summary {
                        span {
                            strong { "Every setting in numbers" }
                            small { "Score, cost, tokens and time per benchmark task" }
                        }
                        (icon(Icon::ChevronDown, 20))
                    }
                    div {
                        div.table-shell {
                            table.data-table {
                                thead {
                                    tr {
                                        th { "Effort" }
                                        @for h in ["Index", "Per task", "Thinking", "All output"] { th.num { (h) } }
                                        th.num { "× " (effort_name(&least.level)) }
                                        th.num { "Time" }
                                    }
                                }
                                tbody {
                                    @for e in &all {
                                        tr {
                                            td {
                                                strong { (effort_name(&e.level)) }
                                                @if std::ptr::eq(*e, best) { span.pill.pill-emerald { "Start here" } }
                                            }
                                            td.num { (fixed(e.index, 0)) }
                                            td.num { (price(e.task_cost)) }
                                            td.num { (e.reasoning_tokens.map_or("—".into(), thousands)) }
                                            td.num { (e.output_tokens.map_or("—".into(), thousands)) }
                                            td.num {
                                                @if e.level == "non-reasoning" {
                                                    "—"
                                                } @else {
                                                    (fixed(times(e), 2))
                                                    "×"
                                                }
                                            }
                                            td.num {
                                                @if let Some(t) = e.task_minutes { (trim(t)) " min" } @else { "—" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        p.effort-fine {
                            "Per task of the Artificial Analysis Intelligence Index: the average over its nine "
                            "evaluations, counting input, cache, and output tokens at list prices. These are long, "
                            "agent-style benchmark tasks, much longer than a chat message."
                            @if let Some(n) = m.aa_note { " " (n.0) }
                        }
                    }
                }
            }
        }
    }
}
/// Shows the answer for the effort and speed that are picked.
pub fn effort_styles(m: &Model) -> String {
    let mut css = String::new();
    for e in efforts(m) {
        css += &format!(".effort:has(#effort-{0}:checked) [for=effort-{0}]{{--on:1}}", e.level);
        for i in 0..=m.speed_tiers.len() {
            css += &if m.speed_tiers.is_empty() {
                format!(
                    ".effort:has(#effort-{0}:checked) [data-for='{0} 0']{{display:contents}}",
                    e.level
                )
            } else {
                format!(
                    ".effort:has(#effort-{0}:checked):has(#tier-{i}:checked) [data-for='{0} {i}']{{display:contents}}",
                    e.level
                )
            }
        }
    }
    for i in 0..=m.speed_tiers.len() {
        css += &format!(".effort:has(#tier-{i}:checked) [for=tier-{i}]{{--on:1}}");
    }
    css
}

pub fn page(m: &'static Model) -> Page {
    let day = rules::today();
    let gone = retired(m, day);
    let cost = sample_cost(m, day);
    let costs: Vec<f64> = active()
        .filter(|x| x.kind == ModelKind::General)
        .filter_map(|x| sample_cost(x, day))
        .collect();
    let mut scored: Vec<(&'static Model, f64)> = active()
        .filter(|x| x.id != m.id)
        .chain([m])
        .filter_map(|x| score(x).map(|s| (x, s.index)))
        .collect();
    let others: Vec<f64> = scored.iter().filter(|x| x.0.id != m.id).map(|x| x.1).collect();
    let p = price_at(m, day);
    let next = m.superseded.and_then(|id| MODELS.iter().find(|x| x.id == id));
    let before = active().find(|x| x.superseded == Some(m.id));
    let (least, most) = costs.iter().fold((f64::MAX, 0f64), |(l, h), c| (l.min(*c), h.max(*c)));
    let mut near: Vec<(&Model, f64, f64, f64)> = match (score(m), cost) {
        (Some(s), Some(mine)) => active()
            .filter(|x| x.id != m.id)
            .filter_map(|x| {
                let (i, c) = (score(x)?.index, sample_cost(x, day)?);
                Some((x, i, c, (i - s.index).abs() / 10.0 + (c / mine).log10().abs()))
            })
            .collect(),
        _ => vec![],
    };
    near.sort_by(|a, b| a.3.total_cmp(&b.3));
    near.truncate(3);
    let lists: Vec<_> = SHORTLISTS.iter().filter(|s| s.models.contains(&m.id)).collect();
    let family: Vec<_> = MODELS
        .iter()
        .filter(|x| x.lab == m.lab && x.kind == ModelKind::General && (x.id == m.id || !retired(x, day)))
        .collect();
    let at = family.iter().position(|x| x.id == m.id).unwrap_or(0);
    let row = |k: Html, v: Html| html! { div.spec-row { span.k { (k) } span.v { (v) } } };
    let yes = |v: Option<bool>| html! { (match v {Some(true) => "Yes", Some(false) => "No", None => "Not published"}) };
    let tokens = |n: Option<u32>| n.map_or("Not published".into(), |n| say!(grouped(n.into()), " tokens"));
    let body = html! {
        section.page-hero {
            div.container {
                a.text-link.model-back href="/models" { (icon(Icon::ArrowLeft, 15)) " All models" }
                div.model-title {
                    (lab_tile(&m.lab, Tile::Large))
                    div {
                        h1.page-title { (m.name.0) }
                        div.model-meta {
                            a href={ "/models?labs=" (encode(&m.lab)) } aria-label={ "More from " (m.lab.0) } {
                                (m.lab.0)
                            }
                            @if let Some(d) = m.released { span { "Released " (date(&d)) } }
                            @if gone { span.pill.pill-amber { "Retired" } }
                        }
                    }
                }
                @if let (Some(s), false) = (score(m), gone) {
                    p.model-plain { (in_plain(s.index, &others, cost, &costs)) }
                }
                p.page-lead { strong { (m.role.0) "." } " " (m.summary.0) }
                @if let (Some(b), None) = (before, next) {
                    a.version-link href={ "/compare?m=" (m.id.0) "," (b.id.0) } {
                        (icon(Icon::GitCompareArrows, 15))
                        " Compare with "
                        (b.name.0)
                        " "
                        (icon(Icon::ArrowRight, 14))
                    }
                }
                div.model-facts {
                    section.plate.fact aria-labelledby="h-score" {
                        div.fact-head {
                            h2 #h-score {
                                "How smart is it?"
                                @if let (Some(s), false) = (score(m), gone) {
                                    small {
                                        (ordinal(others.iter().filter(|x| **x > s.index).count() + 1))
                                        " of "
                                        (others.len() + 1)
                                        " models"
                                    }
                                }
                            }
                            @if let Some(s) = m.aa { strong.display.score-card-num { (fixed(s.index, 0)) } }
                        }
                        @if let Some(s) = m.aa {
                            @if m.score_version.is_none() { (skyline(&mut scored, &m.id)) }
                            p.fact-note {
                                (term("intelligence-index", "Intelligence Index"))
                                " at "
                                (s.effort.0.split(" ·").next().unwrap_or("").to_lowercase())
                                " effort. "
                                @if let Some(v) = m.score_version {
                                    "From the older "
                                    (v.0)
                                    ", so it can’t be compared with scores on "
                                    (DATES.score_version.0)
                                    ". "
                                } @else { "Taller is smarter. " }
                                "Source: "
                                a href=(m.aa_url.map_or("https://artificialanalysis.ai", |u| u.0)) {
                                    "Artificial Analysis"
                                }
                            }
                        } @else {
                            p.fact-none { "No independent score yet." }
                        }
                    }
                    section.fact.fact-cost aria-labelledby="h-cost" {
                        div.fact-head {
                            h2 #h-cost { "What does it cost?" small { "To read 75,000 words and write 7,500" } }
                            strong.display { (cost.map_or("—".into(), price)) }
                        }
                        @if let (Some(c), false) = (cost, gone) {
                            div.cost-scale aria-hidden="true" {
                                i style={ "left:" (percent((c.ln() - least.ln()) / (most.ln() - least.ln()))) } {}
                            }
                            p.scale-ends { span { "Cheapest " (price(least)) } span { "Highest " (price(most)) } }
                        }
                        // Every price from today's on, each shown from its own day: the visitor's date picks one.
                        @if let Some(p) = p {
                            @let later: Vec<&facts::Price> = m.prices.map_or(vec![], |all| {
                                all.0.iter().filter(|x| x.from.0 > p.from.0).collect()
                            });
                            @for (i, q) in std::iter::once(p).chain(later.iter().copied()).enumerate() {
                                div.fact-rates
                                    data-from=[(i > 0).then_some(q.from.0)]
                                    data-until=[later.get(i).map(|n| n.from.0)]
                                    hidden[i > 0] {
                                    h3 { "For developers, per 1M " (term("tokens", "tokens")) }
                                    dl {
                                        div.stat-box { dt { "Input" } dd { (rate(q.input)) } }
                                        div.stat-box { dt { "Output" } dd { (rate(q.output)) } }
                                        @if let Some(c) = q.cached {
                                            div.stat-box { dt { "Cached input" } dd { (rate(c)) } }
                                        }
                                    }
                                }
                            }
                        } @else {
                            p.fact-none { "No public price." }
                        }
                    }
                }
                @if let Some(n) = next {
                    div.newer-box {
                        div {
                            strong { (if gone {"Use instead:"} else {"Newer version available:"}) }
                            " "
                            a.text-link.inline-wrap-link href=(path(n)) { (n.name.0) }
                            @if let Some(p) = price_at(n, day) {
                                " ("
                                (rate(p.input))
                                " / "
                                (rate(p.output))
                                " per 1M)"
                            }
                            "."
                        }
                        a.btn.btn-primary.btn-sm href={ "/compare?m=" (n.id.0) "," (m.id.0) } { "Compare the two" }
                    }
                }
                div.model-actions {
                    @if !gone {
                        a.btn.btn-primary href={ "/compare?m=" (m.id.0) } {
                            (icon(Icon::GitCompareArrows, 15))
                            " Compare it"
                        }
                        a.btn href={ "/cost?m=" (m.id.0) } { (icon(Icon::Calculator, 15)) " Estimate cost" }
                    }
                    @if let Some(t) = m.benchmark_table {
                        a.btn href={ "/benchmarks#" (t.0) } { (icon(Icon::ChartColumn, 15)) " Official benchmarks" }
                    }
                    button.btn.btn-ghost type="button" data-do="copy" data-copy=(path(m)) {
                        (icon(Icon::Share2, 14))
                        " Share"
                    }
                }
                p.model-note { strong { "Good to know." } " " (m.caution.0) }
            }
        }
        div.container {
            (efforts_section(m, day))
            @if let (Some(s), Some(mine), false, false) = (score(m), cost, gone, near.is_empty()) {
                section.band aria-labelledby="h-where" {
                    div.section-head {
                        div {
                            h2 #h-where { "Similar models" }
                            p {
                                "The closest to "
                                (m.name.0)
                                " by score and cost. Open one to compare them side by side."
                            }
                        }
                        a.text-link href={ "/pro?sel=" (m.id.0) } { "See it on the map " (icon(Icon::ArrowRight, 14)) }
                    }
                    div.model-peers {
                        @for (x, index, c, _) in &near {
                            @let (points, money) = (index.round() - s.index.round(), c - mine);
                            a href={ "/compare?m=" (m.id.0) "," (x.id.0) } {
                                (lab_tile(&x.lab, Tile::Medium))
                                strong.display { (x.name.0) }
                                span {
                                    @if points.abs() < 0.5 {
                                        "Same score"
                                    } @else {
                                        (fixed(points.abs(), 0))
                                        @if points.abs() < 1.5 { " point " } @else { " points " }
                                        (if points > 0.0 {"higher"} else {"lower"})
                                    }
                                    ", "
                                    @if money.abs() < 0.0005 {
                                        "same cost"
                                    } @else {
                                        (price(money.abs()))
                                        (if money > 0.0 {" more"} else {" less"})
                                    }
                                }
                                dl {
                                    div { dt { "Score" } dd { (fixed(*index, 0)) } }
                                    div { dt { "Sample request" } dd { (price(*c)) } }
                                }
                            }
                        }
                    }
                    @if !lists.is_empty() {
                        p.model-lists {
                            "On our shortlists for "
                            @for (i, l) in lists.iter().enumerate() {
                                @if i > 0 { (if i + 1 == lists.len() {" and "} else {", "}) }
                                a href={ "/best/" (l.id.0) } { (l.name.to_lowercase()) }
                            }
                            "."
                        }
                    }
                }
            }
            section.band aria-labelledby="h-specs" {
                div.section-head { div { h2 #h-specs { "Full specifications" } } }
                div.specs-grid {
                    div.spec-card {
                        h3 { "Pricing" }
                        (row(
                            html! {"Standard rates per 1M tokens"},
                            html! {
                                @if let Some(p) = p {
                                    (rate(p.input))
                                    " in"
                                    @if let Some(c) = p.cached { " · " (rate(c)) " cached" }
                                    " · "
                                    (rate(p.output))
                                    " out"
                                } @else {
                                    "Not published"
                                }
                            },
                        ))
                        (row(
                            html! {"Long-prompt threshold"},
                            html! {
                                @if let Some(t) = m.tier {
                                    (rate(t.input))
                                    " / "
                                    (rate(t.output))
                                    (if t.at_least {" at "} else {" over "})
                                    (grouped((t.over / 1000).into()))
                                    "K+ prompt tokens"
                                } @else if let Some(l) = m.long_context {
                                    (trim(l.input_mult))
                                    "× in, "
                                    (trim(l.output_mult))
                                    "× out over "
                                    (grouped((l.over / 1000).into()))
                                    "K input"
                                } @else {
                                    "Same rate across the window"
                                }
                            },
                        ))
                        @if let Some(all) = m.prices && all.iter().any(|x| x.from.0 > day) {
                            (row(
                                html! {"Scheduled price change"},
                                html! {
                                    @for (i, x) in all.iter().filter(|x| x.from.0 > day).enumerate() {
                                        @if i > 0 { " · " }
                                        (rate(x.input))
                                        " / "
                                        (rate(x.output))
                                        " from "
                                        (date(&x.from))
                                    }
                                },
                            ))
                        }
                        (row(
                            term("batch", "Batch API"),
                            html! {
                                @if let (Some(b), Some(p)) = (m.discounts.and_then(|d| d.batch), p) {
                                    (rate(p.input * (1.0 - b)))
                                    " in · "
                                    (rate(p.batch_out.unwrap_or(p.output * (1.0 - b))))
                                    " out ("
                                    (fixed(b * 100.0, 0))
                                    "% off)"
                                } @else {
                                    "Not published"
                                }
                            },
                        ))
                        (row(
                            term("speed-tier", "Faster tiers"),
                            html! {
                                @if let (false, Some(p)) = (m.speed_tiers.is_empty(), p) {
                                    @for (i, t) in m.speed_tiers.into_iter().enumerate() {
                                        @if i > 0 { "; " }
                                        (t.name.0)
                                        ": "
                                        (rate(p.input * t.mult))
                                        " / "
                                        (rate(p.output * t.mult))
                                        " ("
                                        (trim(t.mult))
                                        "×)"
                                    }
                                } @else {
                                    "None offered"
                                }
                            },
                        ))
                    }
                    div.spec-card {
                        h3 { "Limits & modalities" }
                        (row(term("context-window", "Context window"), html! {(tokens(m.context))}))
                        @if m.max_input.is_some() { (row(html! {"Max input"}, html! {(tokens(m.max_input))})) }
                        (row(
                            html! {"Max output"},
                            html! {(tokens(m.max_output)) @if m.long_decode {" (1M with long decode)"}},
                        ))
                        (row(html! {"Inputs → output"}, html! {(m.modalities.0)}))
                        (row(html! {"Access"}, html! {(m.access.0)}))
                    }
                    div.spec-card {
                        h3 { "Speed & capabilities" }
                        (row(
                            html! {"Output speed"},
                            html! {
                                @if let Some(t) = m.speed.and_then(|s| s.tps) {
                                    (trim(t))
                                    " tokens/s"
                                } @else {
                                    "Not measured"
                                }
                            },
                        ))
                        (row(
                            html! {"Time to first answer (incl. thinking)"},
                            html! {
                                @if let Some(t) = m.speed.and_then(|s| s.ttfa) {
                                    (fixed(t, 0))
                                    " s"
                                } @else {
                                    "Not measured"
                                }
                            },
                        ))
                        (row(html! {"Tool calling"}, yes(m.caps.and_then(|c| c.tools))))
                        (row(html! {"Structured output"}, yes(m.caps.and_then(|c| c.structured))))
                        (row(html! {"Computer use"}, yes(m.caps.and_then(|c| c.computer_use))))
                    }
                }
            }
            (changes(m))
            section.band {
                nav.model-turn aria-label="More models" {
                    @if at > 0 {
                        @let x = family[at - 1];
                        a href=(path(x)) { (icon(Icon::ArrowLeft, 16)) span { small { "Previous model" } (x.name.0) } }
                    } @else {
                        span {}
                    }
                    @if let Some(x) = family.get(at + 1) {
                        a href=(path(x)) { span { small { "Next model" } (x.name.0) } (icon(Icon::ArrowRight, 16)) }
                    }
                }
                p.page-sources {
                    "Sources: "
                    @for (i, s) in m.sources.into_iter().filter_map(|k| source(k)).enumerate() {
                        @if i > 0 { ", " }
                        a href=(s.url.0) target="_blank" rel="noopener noreferrer" { (s.title.0) }
                    }
                    ". Checked "
                    (date(m.verified.map_or(DATES.full_review.0, |v| v.0.max(DATES.full_review.0))))
                    ". "
                    (report(&path(m)))
                }
            }
        }
    };
    let rates = p.map_or("pricing not published".into(), |p| {
        say!(rate(p.input), " input / ", rate(p.output), " output per 1M tokens")
    });
    Page {
        path: path(m),
        title: say!(m.name.0, " API pricing and benchmarks"),
        description: if let (true, Some(n)) = (gone, next) {
            say!(
                m.name.0,
                " was retired on ",
                date(m.retired.map_or("", |d| d.0)),
                " and replaced by ",
                n.name.0,
                ".",
                m.aa.map_or(String::new(), |s| say!(
                    " Last Intelligence Index ",
                    fixed(s.index, 0),
                    "."
                ))
            )
        } else {
            say!(
                m.name.0,
                " by ",
                m.lab.0,
                ": ",
                rates,
                score(m).map_or(String::new(), |s| say!(", Intelligence Index ", fixed(s.index, 0))),
                ". ",
                m.summary.0
            )
        },
        section: Section::Models,
        active: "/models",
        styles: &["title", "model", "skyline", "cost-scale", "curve", "answer", "effort"],
        tool: None,
        terms: &[
            "effort",
            "thinking-tokens",
            "intelligence-index",
            "tokens",
            "batch",
            "speed-tier",
            "context-window",
        ],
        body,
    }
}

/// Models that each do one job. Intelligence scores don't cover them, so they stay out of rankings.
pub fn specialists() -> Page {
    use facts::source;
    const GROUPS: [(&str, &[&str]); 5] = [
        ("Cyber defense", &["Security"]),
        ("Images", &["Images"]),
        ("Voice", &["Voice"]),
        ("Coding", &["Coding"]),
        ("Office and workflow", &["Documents", "Routing"]),
    ];
    let specs: Vec<&'static Model> = MODELS
        .iter()
        .filter(|m| m.kind == ModelKind::Specialist && !rules::models::retired(m, rules::today()))
        .collect();
    let first = |m: &Model| m.tasks.first().map_or("", |t| t.0);
    let mut groups: Vec<(&str, Vec<&str>)> = GROUPS.iter().map(|(t, l)| (*t, l.to_vec())).collect();
    for m in &specs {
        let t = first(m);
        if !groups.iter().any(|(_, l)| l.contains(&t)) {
            groups.push((t, vec![t]));
        }
    }
    let body = html! {
        section.page-hero {
            div.container {
                a.text-link.model-back href="/models" { (icon(Icon::ArrowLeft, 14)) " All models" }
                h1.page-title { "Specialist models" }
                p.page-lead {
                    "These "
                    (specs.len())
                    " models each do one job, such as finding security holes or making images. General intelligence "
                    "scores don’t cover them, so they stay out of our rankings and suggestions."
                }
            }
        }
        div.container {
            @for (title, tasks) in &groups {
                @let list: Vec<_> = specs.iter().filter(|m| tasks.contains(&first(m))).collect();
                @if !list.is_empty() {
                    section.specialists aria-labelledby={ "spec-" (tasks[0]) } {
                        h2 id={ "spec-" (tasks[0]) } { (title) }
                        div {
                            @for m in list {
                                article id=(m.id.0) {
                                    header {
                                        (lab_tile(&m.lab, Tile::Medium))
                                        div {
                                            h3.display {
                                                (m.name.0)
                                                @if rules::models::is_new(m) { span.pill.pill-emerald { "New" } }
                                            }
                                            small { (m.lab.0) @if let Some(d) = m.released { ", " (date(&d)) } }
                                        }
                                    }
                                    p { (m.summary.0) }
                                    dl {
                                        div { dt { "What it costs" } dd { (m.cost.map_or("", |c| c.0)) } }
                                        div { dt { "Who can use it" } dd { (m.access.0) } }
                                        div { dt { "Good to know" } dd { (m.caution.0) } }
                                    }
                                    p.page-sources {
                                        "Sources: "
                                        @for (i, s) in m.sources.iter().filter_map(|k| source(k)).enumerate() {
                                            @if i > 0 { ", " }
                                            a href=(s.url.0) target="_blank" rel="noopener noreferrer" { (s.title.0) }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    Page {
        path: crate::frame::SPECIALISTS.into(),
        title: "Specialist AI models".into(),
        description: "AI models built for one job, such as cyber defense, images or speech: what each is for, what it \
            costs and who can use it."
            .into(),
        section: Section::Models,
        active: "/models",
        styles: &["title", "model"],
        terms: &[],
        tool: None,
        body,
    }
}

/// Old and short addresses, and where they went. The missing-page screen sends visitors on.
pub fn moved() -> Vec<(String, String)> {
    let mut all: Vec<(String, String)> = MODELS
        .iter()
        .filter(|m| m.kind == ModelKind::General && *m.id != slug(m))
        .map(|m| (say!("/models/", m.id.0), path(m)))
        .collect();
    all.push(("/map".into(), "/pro".into()));
    all
}
