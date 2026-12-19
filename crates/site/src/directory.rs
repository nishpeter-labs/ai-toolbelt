//! Every API model in one table (`/models`): search, filters, effort, sorting and exports.
use crate::{
    bits::{Tile, address, credit, encode, icon, icon_with, settings},
    frame::{Page, Section},
    icon::Icon,
    model::{lab_tile, path},
};
use facts::{DATES, Model, ModelKind, source};
use maud::{Html, html};
use rules::{
    models::{At, active, eff_at, effort_name, frontier, is_new, lab_color, price_at, sample_cost},
    say, today,
    words::{LABS, ctx, fixed, price, rate, reviewed_on},
};

#[derive(Clone, Copy, PartialEq)]
pub enum Col {
    Name,
    Index,
    Input,
    Cached,
    Output,
    Req,
    Task,
    Mins,
    Context,
    Role,
}
const COLS: [(Col, &str, &str, &str, bool, bool); 10] = [
    (Col::Name, "name", "Model", "", false, false),
    (Col::Index, "index", "Score", "Intelligence Index", true, false),
    (Col::Input, "input", "Input", "per 1M", true, false),
    (Col::Cached, "cached", "Cached", "input / 1M", true, true),
    (Col::Output, "output", "Output", "per 1M", true, false),
    (Col::Req, "req", "Cost", "sample request", true, false),
    (Col::Task, "task", "Benchmark cost", "per task", true, false),
    (Col::Mins, "mins", "Minutes", "per task", true, true),
    (Col::Context, "context", "Context", "tokens", true, true),
    (Col::Role, "role", "Best for", "", false, false),
];
fn col(key: &str) -> Option<Col> {
    COLS.iter().find(|c| c.1 == key).map(|c| c.0)
}
fn key(c: Col) -> &'static str {
    COLS.iter().find(|x| x.0 == c).map_or("", |x| x.1)
}
pub const EFFORTS: [&str; 7] = ["", "non-reasoning", "low", "medium", "high", "xhigh", "max"];

/// What the visitor has chosen. The address holds all of it except what's marked "on screen only".
#[derive(Clone)]
pub struct Dir {
    pub q: String,
    pub labs: Vec<&'static str>,
    pub kind: Option<ModelKind>,
    pub effort: &'static str,
    pub new_only: bool,
    pub frontier_only: bool,
    pub sort: Col,
    pub ascending: bool,
    /// On screen only.
    pub hidden: Vec<Col>,
    pub full: bool,
    pub filters: bool,
    pub columns: bool,
    pub exports: bool,
}
impl Dir {
    pub fn read(query: &str) -> Dir {
        let set = settings(query);
        let get = |k: &str| set.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str());
        let labs: Vec<&'static str> = get("labs")
            .map(|l| LABS.iter().copied().filter(|x| l.split(',').any(|y| y == *x)).collect())
            .unwrap_or_default();
        let sort = get("sort").and_then(col).unwrap_or(Col::Index);
        let mut d = Dir {
            q: get("q").unwrap_or("").into(),
            labs: if labs.len() == LABS.len() { vec![] } else { labs },
            kind: match get("kind") {
                Some("General") => Some(ModelKind::General),
                Some("Specialist") => Some(ModelKind::Specialist),
                _ => None,
            },
            effort: EFFORTS
                .iter()
                .copied()
                .find(|e| Some(*e) == get("effort"))
                .unwrap_or(""),
            new_only: get("new") == Some("1"),
            frontier_only: get("frontier") == Some("1"),
            sort,
            ascending: get("dir") == Some("asc"),
            hidden: COLS.iter().filter(|c| c.5).map(|c| c.0).collect(),
            full: !matches!(sort, Col::Name | Col::Index | Col::Req),
            filters: false,
            columns: false,
            exports: false,
        };
        d.filters = d.active() > 0 || !d.effort.is_empty();
        d
    }
    fn active(&self) -> usize {
        [
            self.new_only,
            self.frontier_only,
            self.kind.is_some(),
            !self.labs.is_empty(),
        ]
        .iter()
        .filter(|x| **x)
        .count()
    }
    pub fn query(&self) -> String {
        let mut q = String::new();
        let mut add = |k: &str, v: &str| {
            if !q.is_empty() {
                q.push('&');
            }
            q += k;
            q.push('=');
            q += &encode(v);
        };
        if !self.q.trim().is_empty() {
            add("q", self.q.trim());
        }
        if !self.labs.is_empty() {
            add(
                "labs",
                &LABS
                    .iter()
                    .filter(|l| self.labs.contains(l))
                    .copied()
                    .collect::<Vec<_>>()
                    .join(","),
            );
        }
        if let Some(k) = self.kind {
            add("kind", k.word());
        }
        if !self.effort.is_empty() {
            add("effort", self.effort);
        }
        if self.new_only {
            add("new", "1");
        }
        if self.frontier_only {
            add("frontier", "1");
        }
        if self.sort != Col::Index {
            add("sort", key(self.sort));
        }
        if self.sort != Col::Index || self.ascending {
            add("dir", if self.ascending { "asc" } else { "desc" });
        }
        q
    }
    pub fn address(&self) -> String {
        address("/models", &self.query())
    }
    /// One change. True when it changed what the address holds.
    pub fn change(&mut self, k: &str, v: &str) -> bool {
        match k {
            "q" => self.q = v.into(),
            "lab" | "solo" => {
                if let Some(lab) = LABS.iter().copied().find(|l| *l == v) {
                    let all: Vec<&str> = if self.labs.is_empty() {
                        LABS.to_vec()
                    } else {
                        self.labs.clone()
                    };
                    let next: Vec<&str> = if k == "solo" {
                        if all == [lab] { vec![] } else { vec![lab] }
                    } else if all.contains(&lab) {
                        if all.len() > 1 {
                            all.into_iter().filter(|l| *l != lab).collect()
                        } else {
                            all
                        }
                    } else {
                        LABS.iter().copied().filter(|l| *l == lab || all.contains(l)).collect()
                    };
                    self.labs = if next.len() == LABS.len() { vec![] } else { next };
                }
            }
            "labs" => self.labs = vec![],
            "kind" => self.kind = ModelKind::from_word(v),
            "effort" => self.effort = EFFORTS.iter().copied().find(|e| *e == v).unwrap_or(""),
            "new" => self.new_only = !self.new_only,
            "frontier" => self.frontier_only = !self.frontier_only,
            "sort" => {
                if let Some(c) = col(v) {
                    if self.sort == c {
                        self.ascending = !self.ascending;
                    } else {
                        self.sort = c;
                        self.ascending = !matches!(c, Col::Index | Col::Context);
                    }
                }
            }
            "order" => {
                let (c, dir) = v.split_once(':').unwrap_or((v, "desc"));
                if let Some(c) = col(c) {
                    self.sort = c;
                    self.ascending = dir == "asc";
                }
            }
            "filters" => {
                self.filters = !self.filters;
                return false;
            }
            "columns" => {
                self.columns = !self.columns;
                return false;
            }
            "exports" => {
                self.exports = v == "open";
                return false;
            }
            "column" => {
                if let Some(c) = col(v) {
                    self.full = true;
                    match self.hidden.iter().position(|x| *x == c) {
                        Some(at) => {
                            self.hidden.remove(at);
                        }
                        None => self.hidden.push(c),
                    }
                }
                return false;
            }
            "full" => {
                if self.full && !matches!(self.sort, Col::Name | Col::Index | Col::Req) {
                    self.sort = Col::Index;
                    self.ascending = false;
                }
                self.full = !self.full;
                self.columns = false;
            }
            "reset" => {
                *self = Dir {
                    filters: self.filters,
                    ..Dir::read("")
                }
            }
            _ => return false,
        }
        true
    }

    fn score(&self, m: &'static Model) -> Option<At> {
        eff_at(m, self.effort)
    }
    fn value(&self, m: &'static Model, c: Col) -> Option<f64> {
        let p = price_at(m, today());
        match c {
            Col::Index => self.score(m).map(|e| e.index),
            Col::Input => p.map(|p| p.input),
            Col::Cached => p.and_then(|p| p.cached),
            Col::Output => p.map(|p| p.output),
            Col::Req => sample_cost(m, today()),
            Col::Task => self.score(m).map(|e| e.task_cost),
            Col::Mins => self.score(m).and_then(|e| e.task_minutes),
            Col::Context => m.context.map(f64::from),
            Col::Name | Col::Role => None,
        }
    }
    /// The models that pass the filters, in order.
    pub fn rows(&self) -> Vec<&'static Model> {
        let edge = frontier_ids(self.effort);
        let needle = words(&self.q);
        let mut list: Vec<&'static Model> = active()
            .filter(|m| {
                (self.labs.is_empty() || self.labs.contains(&m.lab.0))
                    && self.kind.is_none_or(|k| m.kind == k)
                    && (!self.new_only || is_new(m))
                    && (!self.frontier_only || edge.contains(&m.id.0))
                    && {
                        let hay = words(
                            &[
                                m.name.0,
                                m.id.0,
                                m.lab.0,
                                m.kind.word(),
                                m.role.0,
                                m.summary.0,
                                &m.tasks.iter().map(|t| t.0).collect::<Vec<_>>().join(" "),
                            ]
                            .join(" "),
                        );
                        needle.split(' ').all(|t| hay.contains(t))
                    }
            })
            .collect();
        let dir = if self.ascending { 1.0 } else { -1.0 };
        rules::sort(&mut list, |a, b| {
            let text = |m: &Model| match self.sort {
                Col::Name => Some(m.name.0),
                Col::Role => Some(m.role.0),
                _ => None,
            };
            let (x, y) = (self.value(a, self.sort), self.value(b, self.sort));
            match (text(a), text(b)) {
                (Some(p), Some(q)) => {
                    let o = rules::words::by_name(p, q);
                    if self.ascending { o } else { o.reverse() }
                }
                _ => match (x, y) {
                    (None, None) => (a.kind != ModelKind::General)
                        .cmp(&(b.kind != ModelKind::General))
                        .then(rules::words::by_name(&a.name, &b.name)),
                    (None, _) => std::cmp::Ordering::Greater,
                    (_, None) => std::cmp::Ordering::Less,
                    (Some(x), Some(y)) => ((x - y) * dir).total_cmp(&0.0),
                },
            }
        });
        list
    }
    fn visible(&self) -> Vec<(Col, &'static str, &'static str, &'static str, bool, bool)> {
        COLS.iter()
            .copied()
            .filter(|c| {
                c.0 == Col::Name || !self.hidden.contains(&c.0) || (!self.full && matches!(c.0, Col::Index | Col::Req))
            })
            .collect()
    }

    /// The table as Markdown or CSV, or the models' ids for a JSON download.
    pub fn export(&self, kind: &str) -> String {
        let rows = self.rows();
        let dash = |v: Option<String>| v.unwrap_or_else(|| "—".into());
        match kind {
            "md" => {
                let head = [
                    "Model",
                    "Lab",
                    &if self.effort.is_empty() {
                        "Index".to_string()
                    } else {
                        say!("Index (", effort_label(self.effort), ")")
                    },
                    "Input / 1M",
                    "Output / 1M",
                    "100K+10K req",
                    "Context",
                ]
                .join("\t");
                let body: Vec<String> = rows
                    .iter()
                    .map(|m| {
                        let p = price_at(m, today());
                        [
                            m.name.0.to_string(),
                            m.lab.0.into(),
                            dash(self.score(m).map(|e| fixed(e.index, 1))),
                            dash(p.map(|p| rate(p.input))),
                            dash(p.map(|p| rate(p.output))),
                            dash(sample_cost(m, today()).map(price)),
                            ctx(m.context),
                        ]
                        .join("\t")
                    })
                    .collect();
                [head].into_iter().chain(body).collect::<Vec<_>>().join("\n")
            }
            "json" => rows.iter().map(|m| m.id.0).collect::<Vec<_>>().join(","),
            _ => {
                let cell = |v: String| {
                    let v = if v.starts_with(['=', '+', '@', '-']) {
                        say!("'", v)
                    } else {
                        v
                    };
                    say!("\"", v.replace('"', "\"\""), "\"")
                };
                let num = |v: Option<f64>| v.map_or(String::new(), num_text);
                let head = [
                    "Model",
                    "Lab",
                    "Type",
                    "Index",
                    "Input USD/1M",
                    "Output USD/1M",
                    "100K+10K request USD",
                    "Benchmark USD/task",
                    "Minutes/task",
                    "Context",
                    "Max output",
                    "Best for",
                    "Sources",
                    "Effort",
                ];
                let mut out = vec![head.iter().map(|h| cell((*h).into())).collect::<Vec<_>>().join(",")];
                for m in rows {
                    let (p, e) = (price_at(m, today()), self.score(m));
                    out.push(
                        [
                            m.name.0.into(),
                            m.lab.0.into(),
                            m.kind.word().into(),
                            num(e.map(|e| e.index)),
                            num(p.map(|p| p.input)),
                            num(p.map(|p| p.output)),
                            num(sample_cost(m, today()).map(|c| (c * 1e6).round() / 1e6)),
                            num(e.map(|e| e.task_cost)),
                            num(e.and_then(|e| e.task_minutes)),
                            m.context.map_or(String::new(), |c| c.to_string()),
                            m.max_output.map_or(String::new(), |c| c.to_string()),
                            m.role.0.into(),
                            m.sources
                                .iter()
                                .map(|k| source(k).map_or("", |s| s.url.0))
                                .collect::<Vec<_>>()
                                .join(" "),
                            if self.effort.is_empty() {
                                e.map_or("", |e| e.level).into()
                            } else {
                                self.effort.into()
                            },
                        ]
                        .into_iter()
                        .map(cell)
                        .collect::<Vec<_>>()
                        .join(","),
                    );
                }
                out.join("\n")
            }
        }
    }
}
/// A number as JavaScript would print it: "64.5", "0.3", "12".
fn num_text(v: f64) -> String {
    let t = fixed(v, 6).replace(',', "");
    t.trim_end_matches('0').trim_end_matches('.').into()
}
pub fn effort_label(level: &str) -> &str {
    if level == "non-reasoning" {
        "None"
    } else {
        effort_name(level)
    }
}
/// Words for matching: lower case, letters and numbers only.
pub fn words(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars().map(|c| c.to_ascii_lowercase()) {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with(' ') {
            out.push(' ');
        }
    }

    out.trim()
        .replace("chat gpt", "chatgpt")
        .replace("open ai", "openai")
        .replace("x ai", "xai")
}
/// Models with the best score at their price.
pub fn frontier_ids(effort: &str) -> Vec<&'static str> {
    let points: Vec<(&'static str, f64, f64)> = active()
        .filter(|m| m.aa.is_some() && m.prices.is_some())
        .filter_map(|m| Some((m.id.0, sample_cost(m, today())?, eff_at(m, effort)?.index)))
        .collect();
    frontier(&points, |p| p.1, |p| p.2).into_iter().map(|p| p.0).collect()
}
fn pct(v: f64) -> String {
    say!(fixed(v.clamp(0.0, 1.0) * 100.0, 2).replace(',', ""), "%")
}
fn log_at(v: f64, min: f64, max: f64) -> f64 {
    (v.ln() - min.ln()) / (max.ln() - min.ln())
}

/// Every scored model as a dot, with a shortlist's picks lit.
pub fn minimap(ids: &[&str]) -> Html {
    let all: Vec<(&str, f64, f64)> = active()
        .filter_map(|m| {
            let e = eff_at(m, "")?;
            let c = sample_cost(m, today())?;
            Some((
                m.id.0,
                8.0 + log_at(c, 0.01, 1.6) * 224.0,
                78.0 - ((e.index - 25.0) / 42.0) * 70.0,
            ))
        })
        .collect();
    let picks: Vec<_> = ids
        .iter()
        .filter_map(|id| all.iter().find(|p| p.0 == *id))
        .copied()
        .collect();
    let dots = |list: &[(&str, f64, f64)]| {
        list.iter()
            .map(|p| {
                say!(
                    "M",
                    fixed(p.1, 1).replace(',', ""),
                    " ",
                    fixed(p.2, 1).replace(',', ""),
                    "h0"
                )
            })
            .collect::<String>()
    };
    html! {
        svg.minimap viewBox="0 0 240 86" aria-hidden="true" {
            path d="M.5 0V85.5H240" stroke="var(--border-2)" fill="none" {}
            g fill="none" stroke-linecap="round" {
                path d=(dots(&all)) stroke="var(--border-strong)" stroke-width="5" {}
                path d=(dots(&picks)) stroke="var(--surface)" stroke-width="12" {}
                path d=(dots(&picks)) stroke="var(--emerald)" stroke-width="8" {}
                @if !picks.is_empty() { path d=(dots(&picks[..1])) stroke="var(--ink)" stroke-width="12" {} }
            }
        }
    }
}

pub fn view(d: &Dir) -> Html {
    let rows = d.rows();
    let total = active().count();
    let cols = d.visible();
    let max_task = active()
        .filter_map(|m| eff_at(m, d.effort))
        .map(|e| e.task_cost)
        .fold(1.0, f64::max);
    let edge = frontier_ids(d.effort);
    let mut map_q = String::new();
    if !d.effort.is_empty() {
        map_q = say!("effort=", d.effort);
    }
    if !d.labs.is_empty() {
        if !map_q.is_empty() {
            map_q.push('&');
        }
        map_q += &say!("labs=", encode(&d.labs.join(",")));
    }
    let pressed = |on: bool| if on { "true" } else { "false" };
    let effort_q = if d.effort.is_empty() {
        String::new()
    } else {
        say!("?effort=", d.effort)
    };
    html! {
        section.page-hero {
            div.container {
                div.directory-head {
                    div {
                        h1.page-title { "All " (total) " API models" }
                        p.page-lead {
                            "The models you can build with, by score and price. Tick up to four to compare them, or "
                            a.text-link.inline-wrap-link href="/local/models" { "browse models you can run yourself" }
                            "."
                        }
                    }
                    a.map-card href=(address("/pro", &map_q)) {
                        (minimap(&edge))
                        span { "Open map " (icon(Icon::ArrowRight, 15)) }
                    }
                }
            }
        }
        div.container {
            div class={ "directory-controls" @if d.filters { " filters-open" } @if d.full { " full-table" } } {
                label.input-box {
                    (icon(Icon::Search, 18))
                    input
                        type="search"
                        value=(d.q)
                        data-set="q"
                        placeholder="Search models, labs or tasks"
                        aria-label="Search models";
                }
                div.directory-order role="group" aria-label="Order" {
                    button
                        type="button"
                        aria-pressed=(pressed(d.sort == Col::Index && !d.ascending))
                        data-set="order=index:desc" {
                        "Smartest first"
                    }
                    button
                        type="button"
                        aria-pressed=(pressed(d.sort == Col::Req && d.ascending))
                        data-set="order=req:asc" {
                        "Cheapest first"
                    }
                }
                button.btn.filter-btn
                    type="button"
                    aria-expanded=(pressed(d.filters))
                    aria-label="Filters"
                    data-set="filters=" {
                    (icon(Icon::SlidersHorizontal, 17))
                    " "
                    span { "Filters" }
                    @if d.active() > 0 { b { (d.active()) } }
                }
            }
            div.directory-filters hidden[!d.filters] {
                div.filter-group role="group" aria-label="Model type" {
                    span { "Type" }
                    @for (k, label) in [
                        (None, "All"),
                        (Some(ModelKind::General), "General"),
                        (Some(ModelKind::Specialist), "Specialist"),
                    ] {
                        button.chip
                            type="button"
                            aria-pressed=(pressed(d.kind == k))
                            data-set={ "kind=" (k.map_or("all", |k| k.word())) } {
                            (label)
                        }
                    }
                }
                div.filter-group role="group" aria-label="Only show" {
                    span { "Only show" }
                    button.chip
                        type="button"
                        aria-pressed=(pressed(d.frontier_only))
                        title="Models with the best score at their price"
                        data-set="frontier=" {
                        "Best for the price"
                    }
                    button.chip type="button" aria-pressed=(pressed(d.new_only)) data-set="new=" { "New only" }
                }
                label.filter-group {
                    span { "Scores at" }
                    select.select-pill data-set="effort" aria-label="Effort level for scores and benchmark cost" {
                        @for e in EFFORTS {
                            option value=(e) selected[e == d.effort] {
                                @if e.is_empty() { "Each model’s main score" } @else { (effort_label(e)) " effort" }
                            }
                        }
                    }
                }
                div.filter-group.is-wide role="group" aria-label="Filter by lab" {
                    span { "Made by" }
                    @for lab in LABS {
                        button.chip.is-lab
                            type="button"
                            aria-pressed=(pressed(d.labs.is_empty() || d.labs.contains(&lab)))
                            title="Click to toggle · Double-click or Alt+click to isolate"
                            data-set={ "lab=" (lab) }
                            data-solo={ "solo=" (lab) } {
                            i style={ "--c:" (lab_color(lab)) } {}
                            (lab)
                        }
                    }
                    @if !d.labs.is_empty() { button.chip type="button" data-set="labs=" { "All labs" } }
                }
                div.filter-group.is-wide.directory-tools {
                    button.btn.btn-sm.phone-control type="button" data-set="full=" {
                        (if d.full {"Compact"} else {"Full table"})
                    }
                    button.btn.btn-sm.column-options
                        type="button"
                        aria-expanded=(pressed(d.columns))
                        data-set="columns=" {
                        "Columns "
                        (icon(Icon::ChevronDown, 14))
                    }
                    button.btn.btn-sm type="button" data-do="share" { (icon(Icon::Share2, 14)) " Share filters" }
                    div.model-exports {
                        button.btn.btn-sm
                            type="button"
                            aria-expanded=(pressed(d.exports))
                            aria-controls="model-downloads"
                            data-set=(if d.exports {"exports="} else {"exports=open"}) {
                            (icon(Icon::Download, 13))
                            " Export "
                            (icon(Icon::ChevronDown, 13))
                        }
                        div #model-downloads hidden[!d.exports] {
                            span.control-label { (rows.len()) " models" }
                            button type="button" data-do="export" data-kind="md" {
                                (icon(Icon::Copy, 14))
                                " Copy Markdown"
                            }
                            button type="button" data-do="export" data-kind="csv" { (icon(Icon::Copy, 14)) " Copy CSV" }
                            button type="button" data-do="export" data-kind="csv-file" {
                                (icon(Icon::Download, 14))
                                " Download CSV"
                            }
                            button type="button" data-do="export" data-kind="json-file" {
                                (icon(Icon::Download, 14))
                                " Download JSON"
                                @if !d.effort.is_empty() { " (all efforts)" }
                            }
                        }
                    }
                    button.btn.btn-ghost.btn-sm type="button" data-set="reset=" { (icon(Icon::RotateCcw, 14)) " Reset" }
                }
                @if d.columns {
                    div.filter-group.is-wide role="group" aria-label="Visible columns" {
                        span { "Columns" }
                        @for c in COLS.iter().filter(|c| c.0 != Col::Name) {
                            label.column-check {
                                input type="checkbox" checked[!d.hidden.contains(&c.0)] data-set={ "column=" (c.1) };
                                " "
                                (c.2)
                            }
                        }
                    }
                }
            }
            p.directory-note role="status" {
                (rows.len())
                " of "
                (total)
                " models. Cost is for reading 75,000 words and writing 7,500. All prices reviewed "
                (reviewed_on(&DATES.full_review))
                ". "
                (credit())
                "."
                span class=[(!d.full).then_some("wide-note")] { " * means a higher rate for long prompts." }
            }
            @if rows.is_empty() {
                div.directory-none {
                    p { "No models match those filters." }
                    button.btn.btn-primary type="button" data-set="reset=" { "Clear filters" }
                }
            } @else {
                div.table-shell role="region" aria-label="Model directory" tabindex="0" {
                    table class={ "data-table directory-table" @if !d.full { " compact" } } {
                        thead {
                            tr {
                                @for c in &cols {
                                    th
                                        data-column=(c.1)
                                        class=[c.4.then_some("num")]
                                        aria-sort=[(d.sort == c.0).then_some(if d.ascending {
                                            "ascending"
                                        } else {
                                            "descending"
                                        })] {
                                        button type="button" data-set={ "sort=" (c.1) } {
                                            span {
                                                (c.2)
                                                @if !c.3.is_empty() {
                                                    small
                                                        class=[(c.0 == Col::Index && d.effort.is_empty())
                                                            .then_some("index-description")] {
                                                        @if !d.effort.is_empty()
                                                            && matches!(c.0, Col::Index | Col::Task | Col::Mins)
                                                        {
                                                            "at "
                                                            (effort_label(d.effort))
                                                        } @else {
                                                            (c.3)
                                                        }
                                                    }
                                                }
                                            }
                                            @if d.sort == c.0 {
                                                (icon(if d.ascending {Icon::ArrowUp} else {Icon::ArrowDown}, 12))
                                            } @else {
                                                (icon_with(Icon::ArrowUpDown, 12, "is-idle", "2"))
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        tbody {
                            @for m in &rows {
                                @let p = price_at(m, today());
                                @let e = d.score(m);
                                @let bare = m.kind == ModelKind::Specialist && m.aa.is_none() && p.is_none();
                                @let link = say!(path(m), effort_q);
                                tr data-key=(m.id.0) {
                                    @for c in &cols {
                                        @if bare && c.4 {
                                            @if c.0 == cols.iter().find(|x| x.4).map_or(Col::Name, |x| x.0) {
                                                td.is-specialist.is-wide
                                                    colspan=(cols.iter().filter(|x| x.4).count()) {
                                                    "Specialist. Priced per unit, or part of a product. "
                                                    a href=(link) { "See the brief" }
                                                }
                                                td.is-specialist.is-narrow colspan="2" {
                                                    "Not priced per token. "
                                                    a href=(link) { "See the brief" }
                                                }
                                            }
                                        } @else {
                                            @match c.0 {
                                                Col::Name => {
                                                    td data-column="name" {
                                                        div.directory-name {
                                                            label.pick-box {
                                                                input
                                                                    type="checkbox"
                                                                    data-do="compare"
                                                                    data-id=(m.id.0)
                                                                    data-name=(m.name.0)
                                                                    aria-label={ "Compare " (m.name.0) };
                                                            }
                                                            (lab_tile(&m.lab, Tile::Medium))
                                                            div {
                                                                a href=(link) { (m.name.0) }
                                                                @if is_new(m) { span.pill.pill-emerald { "New" } }
                                                                @if m.restricted {
                                                                    span.pill { "Approved partners only" }
                                                                }
                                                                small {
                                                                    span.lab-name { (m.lab.0) }
                                                                    span.role-name { (m.role.0) }
                                                                }
                                                            }
                                                        }
                                                    }
                                                },
                                                Col::Index => {
                                                    td.num data-column="index" {
                                                        @match e {
                                                            Some(e) => {
                                                                span.micro-bar {
                                                                    strong { (fixed(e.index, 1)) }
                                                                    span.micro-bar-track {
                                                                        span.micro-bar-fill
                                                                            style={
                                                                                "width:"
                                                                                (fixed(
                                                                                    (e.index / 70.0 * 100.0).min(100.0),
                                                                                    4,
                                                                                )
                                                                                .trim_end_matches('0')
                                                                                .trim_end_matches('.'))
                                                                                "%"
                                                                            } {}
                                                                    }
                                                                }
                                                            },
                                                            None if m.aa.is_some() && !d.effort.is_empty() => {
                                                                span.is-none { "not tested" }
                                                            },
                                                            None => "—",
                                                        }
                                                    }
                                                },
                                                Col::Input => {
                                                    td.num data-column="input" {
                                                        @match p {
                                                            Some(p) => {
                                                                (rate(p.input))
                                                                @if m.tier.is_some() || m.long_context.is_some() {
                                                                    sup title="Higher rate for long prompts" { "*" }
                                                                }
                                                            },
                                                            None => "—",
                                                        }
                                                    }
                                                },
                                                Col::Cached => {
                                                    td.num data-column="cached" {
                                                        @match p.and_then(|p| p.cached) {
                                                            Some(c) => (rate(c)),
                                                            None => "—",
                                                        }
                                                    }
                                                },
                                                Col::Output => {
                                                    td.num data-column="output" {
                                                        @match p { Some(p) => (rate(p.output)), None => "—" }
                                                    }
                                                },
                                                Col::Req => {
                                                    td.num data-column="req" {
                                                        @match sample_cost(m, today()) {
                                                            Some(f) => {
                                                                span.micro-bar {
                                                                    span { (price(f)) }
                                                                    span.micro-dot {
                                                                        i
                                                                            style={
                                                                                "left:"
                                                                                (pct(log_at(f, 0.009, 1.6)))
                                                                            } {}
                                                                    }
                                                                }
                                                            },
                                                            None => "—",
                                                        }
                                                    }
                                                },
                                                Col::Task => {
                                                    td.num data-column="task" {
                                                        @match e {
                                                            Some(e) => {
                                                                span.micro-bar {
                                                                    span { (price(e.task_cost)) }
                                                                    span.micro-bar-track {
                                                                        span.bar-fill.emerald
                                                                            style={
                                                                                "width:"
                                                                                (fixed(
                                                                                    (e.task_cost / max_task * 100.0)
                                                                                        .min(100.0),
                                                                                    4,
                                                                                )
                                                                                .trim_end_matches('0')
                                                                                .trim_end_matches('.'))
                                                                                "%"
                                                                            } {}
                                                                    }
                                                                }
                                                            },
                                                            None if m.aa.is_some() && !d.effort.is_empty() => {
                                                                span.is-none { "not tested" }
                                                            },
                                                            None => "—",
                                                        }
                                                    }
                                                },
                                                Col::Mins => {
                                                    td.num data-column="mins" {
                                                        @match e.and_then(|e| e.task_minutes) {
                                                            Some(v) => { (num_text(v)) "m" },
                                                            None => "—",
                                                        }
                                                    }
                                                },
                                                Col::Context => td.num data-column="context" { (ctx(m.context)) },
                                                Col::Role => td data-column="role" { (m.role.0) },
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
    }
}

pub fn page() -> Page {
    let n = active().count();
    Page {
        path: "/models".into(),
        title: say!("All ", n.to_string(), " AI API models: prices and scores"),
        description: say!(
            "Searchable table of ",
            n.to_string(),
            " API models across ",
            LABS.len().to_string(),
            " labs: official token prices, context limits, Intelligence Index and cost per task. Open data, CC BY 4.0."
        ),
        section: Section::Models,
        active: "",
        styles: &["controls", "directory"],
        terms: &[],
        tool: Some("models"),
        body: html! { div data-tool="models" { (view(&Dir::read(""))) } },
    }
}
