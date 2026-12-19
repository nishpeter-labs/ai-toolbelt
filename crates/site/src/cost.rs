//! The API cost calculator (`/cost`): a workload, priced on every model, with the sums shown.
use crate::{
    bits::{Tile, address, encode, icon, icon_with, settings, term},
    compare::Compare,
    directory::{EFFORTS, effort_label, words},
    frame::{Page, Section},
    icon::Icon,
    model::{lab_tile, path},
};
use facts::{MODELS, Model, ModelKind};
use maud::{Html, html};
use rules::words::ParseNumber;
use rules::{
    cost::{Estimate, Work, estimate, in_words, money_in, monthly_in},
    models::{eff_at, price_at, price_days, retired},
    say, today,
    words::{date, fixed, grouped, rate},
};

pub const PRESETS: [(&str, &str, f64, f64, f64); 5] = [
    ("Chat assistant", "chat", 3000.0, 800.0, 20000.0),
    ("Document Q&A", "doc", 50000.0, 2000.0, 3000.0),
    ("Coding agent", "agent", 150_000.0, 12_000.0, 1500.0),
    ("Classification", "classify", 800.0, 20.0, 1_000_000.0),
    ("Long report", "report", 400_000.0, 40_000.0, 40.0),
];
const START: usize = 2;
const TOKENS: f64 = 2_000_000.0;
const REQUESTS: f64 = 10_000_000.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Sort {
    Cheap,
    Smart,
    Value,
}

#[derive(Clone)]
pub struct Cost {
    pub ids: Vec<&'static str>,
    pub preset: Option<usize>,
    slug: String,
    custom: bool,
    /// The models as the address named them, including any no longer listed, so a hand-off can say so.
    asked: Vec<String>,
    pub input: f64,
    pub output: f64,
    pub req: f64,
    pub sample: bool,
    pub effort: &'static str,
    pub day: &'static str,
    day_asked: bool,
    pub cache: f64,
    pub batch: bool,
    pub fast: bool,
    pub long: bool,
    pub cur: String,
    pub fx: f64,
    pub sort: Sort,
    /// On screen only.
    pub search: String,
    notes: Vec<String>,
    more: bool,
    near: Option<&'static str>,
}

fn number(v: Option<&str>, fallback: f64, max: f64) -> f64 {
    match v {
        None | Some("") => fallback,
        Some(t) => t
            .parse_number()
            .filter(|n| n.is_finite() && *n >= 0.0)
            .map_or(fallback, |n| n.min(max)),
    }
}
fn to_pos(v: f64, max: f64) -> f64 {
    if v <= 0.0 {
        0.0
    } else {
        ((v + 1.0).log10() / (max + 1.0).log10() * 1000.0).round()
    }
}
fn from_pos(pos: f64, max: f64) -> f64 {
    if pos <= 0.0 {
        0.0
    } else {
        (10f64.powf(pos / 1000.0 * (max + 1.0).log10()) - 1.0).round()
    }
}
fn n(v: f64) -> String {
    if v.fract() == 0.0 {
        grouped(v.abs() as u64)
    } else {
        fixed(v, 3).trim_end_matches('0').trim_end_matches('.').into()
    }
}
fn raw_n(v: f64) -> String {
    if v.fract() == 0.0 {
        (v as u64).to_string()
    } else {
        fixed(v, 6)
            .replace(',', "")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .into()
    }
}

impl Cost {
    pub fn read(query: &str) -> Cost {
        let set = settings(query);
        let get = |k: &str| set.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str());
        let slug = get("p").unwrap_or("").to_ascii_lowercase();
        let found = match slug.as_str() {
            "chat" => Some(0),
            "doc" | "docs" => Some(1),
            "agent" | "coding" => Some(2),
            "classify" | "classification" => Some(3),
            "report" => Some(4),
            "" => None,
            s => PRESETS
                .iter()
                .position(|p| p.0.to_ascii_lowercase().contains(s))
                .or(Some(0)),
        };
        let start = found.unwrap_or(START);
        let custom = ["in", "out", "req"].iter().any(|k| get(k).is_some());
        let p = PRESETS[start];
        let days = price_days();
        let asked_day = get("date");
        let mut notes = vec![];
        if get("m").is_some_and(|m| {
            m.split(',')
                .any(|id| !id.is_empty() && !MODELS.iter().any(|x| x.id == *id))
        }) {
            notes.push("A model in this link is no longer listed.".to_string());
        }
        if let Some(d) = asked_day
            && !days.contains(&d)
        {
            notes.push(say!(
                "The linked price date is unavailable. Using rates for ",
                date(today()),
                "."
            ));
        }
        let ids = Compare::read(&say!("m=", get("m").unwrap_or(""))).ids;
        let mut asked: Vec<String> = vec![];
        for id in get("m").unwrap_or("").split(',').filter(|x| !x.is_empty()) {
            if !asked.iter().any(|a| a == id) && asked.len() < 4 {
                asked.push(id.into());
            }
        }
        let cost = Cost {
            asked,
            ids,
            preset: if custom { None } else { Some(start) },
            slug,
            custom,
            input: number(get("in"), p.2, TOKENS),
            output: number(get("out"), p.3, TOKENS),
            req: number(get("req"), p.4, REQUESTS),
            sample: get("example") == Some("1") && get("req") == Some("1"),
            effort: EFFORTS
                .iter()
                .copied()
                .find(|e| Some(*e) == get("effort"))
                .unwrap_or(""),
            day: asked_day
                .and_then(|d| days.iter().copied().find(|x| *x == d))
                .unwrap_or(today()),
            day_asked: asked_day.is_some(),
            cache: number(get("cache"), 0.0, 100.0),
            batch: get("batch") == Some("1"),
            fast: get("fast") == Some("1"),
            long: get("long") == Some("1"),
            cur: get("cur").unwrap_or("USD").chars().take(6).collect(),
            fx: {
                let f = number(get("fx"), 1.0, 100_000.0);
                if f == 0.0 { 1.0 } else { f }
            },
            sort: match get("sort") {
                Some("smart") => Sort::Smart,
                Some("value") => Sort::Value,
                _ => Sort::Cheap,
            },
            search: String::new(),
            notes,
            more: false,
            near: None,
        };
        Cost {
            more: cost.day != today()
                || cost.cache > 0.0
                || cost.batch
                || cost.fast
                || cost.long
                || cost.currency() != "USD",
            ..cost
        }
    }
    pub fn currency(&self) -> String {
        let c = self.cur.trim().to_ascii_uppercase();
        if c.is_empty() { "USD".into() } else { c }
    }
    fn rate(&self) -> f64 {
        if self.currency() == "USD" {
            1.0
        } else {
            self.fx.max(0.0001)
        }
    }
    fn work(&self) -> Work {
        Work {
            input: self.input,
            output: self.output,
            req: self.req,
            day: self.day,
            cache: self.cache,
            batch: self.batch,
            fast: self.fast,
            long: self.long,
        }
    }

    /// The settings as an address. Every input is written out when `all`, so a later change to the presets can't change
    /// a saved estimate.
    pub fn query(&self, all: bool) -> String {
        let mut q = String::new();
        let mut add = |k: &str, v: &str| {
            if !q.is_empty() {
                q.push('&');
            }
            q += k;
            q.push('=');
            q += &encode(v);
        };
        if !self.ids.is_empty() {
            add("m", &self.ids.join(","));
        }
        let base = PRESETS[START];
        let default = self.input == base.2 && self.output == base.3 && self.req == base.4;
        if !default || all {
            add("in", &raw_n(self.input));
            add("out", &raw_n(self.output));
            add("req", &raw_n(self.req));
        } else if !self.slug.is_empty() && !self.custom {
            add("p", &self.slug.clone());
        }
        if self.sample {
            add("example", "1");
        }
        if !self.effort.is_empty() {
            add("effort", self.effort);
        }
        if self.day != today() || self.day_asked {
            add("date", self.day);
        }
        if self.cache > 0.0 {
            add("cache", &raw_n(self.cache));
        }
        if self.batch {
            add("batch", "1");
        }
        if self.fast {
            add("fast", "1");
        }
        if self.long {
            add("long", "1");
        }
        if self.currency() != "USD" {
            add("cur", &self.currency());
            add("fx", &raw_n(self.fx));
        }
        match self.sort {
            Sort::Smart => add("sort", "smart"),
            Sort::Value => add("sort", "value"),
            Sort::Cheap => {}
        }
        q
    }
    pub fn address(&self) -> String {
        address("/cost", &self.query(false))
    }

    /// One change. True when it changed the estimate.
    pub fn change(&mut self, k: &str, v: &str) -> bool {
        let num = |max: f64| number(Some(v), 0.0, max);
        match k {
            "preset" => {
                let i: usize = v.parse().unwrap_or(START).min(PRESETS.len() - 1);
                let p = PRESETS[i];
                self.preset = Some(i);
                self.input = p.2;
                self.output = p.3;
                self.req = p.4;
                self.sample = false;
            }
            "in" => {
                self.preset = None;
                self.input = num(TOKENS);
            }
            "out" => {
                self.preset = None;
                self.output = num(TOKENS);
            }
            "req" => {
                self.preset = None;
                self.sample = false;
                self.req = num(REQUESTS);
            }
            "in-pos" => {
                self.preset = None;
                self.input = from_pos(num(1000.0), TOKENS);
            }
            "out-pos" => {
                self.preset = None;
                self.output = from_pos(num(1000.0), TOKENS);
            }
            "req-pos" => {
                self.preset = None;
                self.sample = false;
                self.req = from_pos(num(1000.0), REQUESTS);
            }
            "date" => self.day = price_days().into_iter().find(|d| *d == v).unwrap_or(today()),
            "cache" => self.cache = num(100.0),
            "batch" => self.batch = !self.batch,
            "fast" => self.fast = !self.fast,
            "long" => self.long = !self.long,
            "cur" => self.cur = v.to_ascii_uppercase().chars().take(3).collect(),
            "fx" => {
                let f = v.parse_number().unwrap_or(1.0);
                self.fx = if f > 0.0 { f } else { 1.0 }
            }
            "sort" => {
                self.sort = match v {
                    "smart" => Sort::Smart,
                    "value" => Sort::Value,
                    _ => Sort::Cheap,
                };
                return false;
            }
            "search" => {
                self.search = v.into();
                return false;
            }
            "near" => {
                self.near = MODELS.iter().find(|m| m.id == *v).map(|m| m.id.0);
                return false;
            }
            "more" => {
                self.more = !self.more;
                return false;
            }
            "reset" => {
                let (ids, asked) = (std::mem::take(&mut self.ids), std::mem::take(&mut self.asked));
                *self = Cost {
                    ids,
                    asked,
                    preset: None,
                    input: 100_000.0,
                    output: 10_000.0,
                    req: 1.0,
                    sample: true,
                    ..Cost::read("")
                };
            }
            // "compare" and anything else unknown change nothing.
            _ => return false,
        }
        true
    }

    fn priced(&self, m: &'static Model) -> (&'static Model, Option<f64>, Result<Estimate, String>) {
        (m, eff_at(m, self.effort).map(|e| e.index), estimate(m, &self.work()))
    }
    fn sorted(
        &self,
        mut list: Vec<(&'static Model, Option<f64>, Result<Estimate, String>)>,
    ) -> Vec<(&'static Model, Option<f64>, Result<Estimate, String>)> {
        rules::sort(&mut list, |a, b| match (&a.2, &b.2) {
            (Ok(_), Err(_)) => std::cmp::Ordering::Less,
            (Err(_), Ok(_)) => std::cmp::Ordering::Greater,
            (Err(_), Err(_)) => a.0.name.cmp(&b.0.name),
            (Ok(x), Ok(y)) => {
                let by = match self.sort {
                    Sort::Smart => b.1.unwrap_or(-1.0).total_cmp(&a.1.unwrap_or(-1.0)),
                    Sort::Value => {
                        b.1.map_or(-1.0, |s| s / y.cost.max(0.0001))
                            .total_cmp(&a.1.map_or(-1.0, |s| s / x.cost.max(0.0001)))
                    }
                    Sort::Cheap => std::cmp::Ordering::Equal,
                };
                by.then(x.cost.total_cmp(&y.cost))
            }
        });
        list
    }
    /// The estimate as Markdown, cells separated by tabs, after a line about the workload.
    pub fn markdown(&self) -> String {
        let (cur, k) = (self.currency(), self.rate());
        let all: Vec<_> = self.sorted(
            MODELS
                .iter()
                .filter(|m| m.kind == ModelKind::General && !retired(m, today()))
                .map(|m| self.priced(m))
                .collect(),
        );
        let pinned: Vec<_> = all.iter().filter(|x| self.ids.contains(&x.0.id.0)).collect();
        let rest: Vec<_> = all.iter().filter(|x| !self.ids.contains(&x.0.id.0)).collect();
        let needle = words(&self.search);
        let rows: Vec<String> = pinned
            .into_iter()
            .chain(rest)
            .filter(|x| {
                x.2.is_ok()
                    && needle
                        .split(' ')
                        .all(|t| words(&say!(x.0.name.0, " ", x.0.lab.0, " ", x.0.role.0)).contains(t))
            })
            .map(|(m, score, e)| {
                let c = e.as_ref().map_or(0.0, |e| e.cost);
                let mut cells = vec![
                    m.name.0.to_string(),
                    m.lab.0.into(),
                    score.map_or("—".into(), |s| fixed(s, 1)),
                    money_in(c * k, &cur),
                ];
                if !self.sample {
                    cells.push(monthly_in(c * self.req * k, &cur));
                }
                cells.join("\t")
            })
            .collect();
        let head = say!(
            "Workload: ",
            if self.sample {
                "one sample request".into()
            } else {
                say!(n(self.req), " req/mo")
            },
            " · ",
            n(self.input),
            " in + ",
            n(self.output),
            " out",
            if self.cache > 0.0 {
                say!(" · ", raw_n(self.cache), "% cache")
            } else {
                String::new()
            },
            if self.batch { " · batch" } else { "" },
            if self.fast { " · faster tier" } else { "" }
        );
        let cols = [
            vec![
                "Model".to_string(),
                "Lab".into(),
                if self.effort.is_empty() {
                    "Index".into()
                } else {
                    say!("Index (", effort_label(self.effort), ")")
                },
                "Per request".into(),
            ],
            if self.sample { vec![] } else { vec!["Per month".into()] },
        ]
        .concat()
        .join("\t");
        say!(
            head,
            "\n\n",
            [cols].into_iter().chain(rows).collect::<Vec<_>>().join("\n")
        )
    }
}

fn plain_note(note: &str) -> String {
    if note.starts_with("Cache price") {
        "We used the full input rate because the cache price is unknown.".into()
    } else if note.starts_with("Batch not") {
        "The faster tier replaces the batch discount.".into()
    } else if note.starts_with("No published batch") {
        "No batch discount is listed, so the estimate uses standard rates.".into()
    } else if note.starts_with("No faster") {
        "This model has no faster tier.".into()
    } else {
        note.into()
    }
}
fn pct(v: f64) -> String {
    say!(fixed(v.clamp(0.0, 1.0) * 100.0, 2).replace(',', ""), "%")
}
fn log_at(v: f64, min: f64, max: f64) -> f64 {
    (v.ln() - min.ln()) / (max.ln() - min.ln())
}
/// Moves labels apart until each has `gap` of room, keeping their order and staying within 0 to 1.
pub fn spread(at: &[f64], gap: f64) -> Vec<f64> {
    let mut order: Vec<usize> = (0..at.len()).collect();
    rules::sort(&mut order, |a, b| at[*a].total_cmp(&at[*b]));
    let back: Vec<usize> = order.iter().rev().copied().collect();
    let pushed = |from: &[f64], path: &[usize], dir: f64, edge: Option<f64>| {
        let mut out = from.to_vec();
        for (n, i) in path.iter().enumerate() {
            let limit = if n > 0 {
                Some(out[path[n - 1]] + dir * gap)
            } else {
                edge
            };
            if let Some(l) = limit {
                out[*i] = if dir > 0.0 { out[*i].max(l) } else { out[*i].min(l) }
            }
        }
        out
    };
    let (right, left) = (pushed(at, &order, 1.0, None), pushed(at, &back, -1.0, None));
    let middle: Vec<f64> = (0..at.len()).map(|i| f64::midpoint(right[i], left[i])).collect();
    pushed(
        &pushed(&middle, &order, 1.0, Some(gap / 2.0)),
        &back,
        -1.0,
        Some(1.0 - gap / 2.0),
    )
}

struct Line {
    m: &'static Model,
    cost: Option<f64>,
    reason: String,
    reading: f64,
    tags: Vec<&'static str>,
    notes: Vec<String>,
}

fn bill(c: &Cost, title: Html, lines: &[Line], others: &[(&'static Model, f64)]) -> Html {
    let (cur, k) = (c.currency(), c.rate());
    let money = |v: f64| money_in(v * k, &cur);
    let total = |v: f64| {
        if c.sample {
            money(v)
        } else {
            monthly_in(v * c.req * k, &cur)
        }
    };
    let per = if c.sample { "a request" } else { "a month" };
    let priced: Vec<(&'static Model, f64)> = lines
        .iter()
        .filter_map(|l| l.cost.filter(|c| *c > 0.0).map(|v| (l.m, v)))
        .collect();
    let top = priced.iter().map(|p| p.1).fold(0.0, f64::max);
    let mut all: Vec<(&'static Model, f64)> = priced.iter().chain(others).copied().collect();
    rules::sort(&mut all, |a, b| a.1.total_cmp(&b.1));
    html! {
        section.plate.bill
            data-theme="dark"
            aria-label=(if c.ids.is_empty() {"Your estimated bill"} else {"Selected model estimates"}) {
            header {
                h2.display {
                    @if c.sample { "One request" } @else { (n(c.req)) " request" @if c.req != 1.0 { "s" } " a month" }
                }
                p { (title) }
            }
            ul class={ "bill-lines" @if !c.ids.is_empty() { " estimate-preview" } } {
                @for l in lines {
                    li {
                        (lab_tile(&l.m.lab, Tile::Medium))
                        div {
                            b { (l.m.name.0) }
                            @for t in &l.tags { span.bill-tag { (t) } }
                            @for note in &l.notes { small { (note) } }
                        }
                        @match l.cost {
                            None => span.bill-reason { (l.reason) },
                            Some(v) => {
                                span.mono {
                                    @if c.sample {
                                        strong { (money(v)) }
                                        " a request"
                                    } @else {
                                        strong { (monthly_in(v * c.req * k, &cur)) }
                                        " a month, "
                                        (money(v))
                                        " a request"
                                    }
                                }
                            },
                        }
                        @if let Some(v) = l.cost.filter(|v| *v > 0.0) {
                            span.bill-bar aria-hidden="true" style={ "width:" (pct((v / top).max(0.015))) } {
                                i style={ "flex-grow:" (fixed(l.reading, 4)) } {}
                                i style={ "flex-grow:" (fixed(1.0 - l.reading, 4)) } {}
                            }
                            p.bill-split {
                                span { "Reading " (total(v * l.reading)) }
                                span { "Writing " (total(v * (1.0 - l.reading))) }
                            }
                        }
                    }
                }
            }
            @if !priced.is_empty() && all.len() > 3 {
                @let (least, most) = (all[0], all[all.len() - 1]);
                @let at = |v: f64| if most.1 > least.1 {log_at(v, least.1, most.1)} else {0.5};
                @let places: Vec<f64> = priced.iter().map(|p| at(p.1)).collect();
                @let apart = spread(&places, 0.085);
                @let shown = c.near.and_then(|id| all.iter().find(|x| x.0.id == *id));
                @let less = (priced.len() == 1).then(|| all.iter().filter(|x| x.1 < priced[0].1).count());
                div.bill-range {
                    h3 { "The same work on every model" }
                    div.bill-track
                        role="img"
                        data-near=""
                        aria-label={
                            (all.len())
                            " models can do this work, from "
                            (total(least.1))
                            " "
                            (per)
                            " with "
                            (least.0.name.0)
                            " to "
                            (total(most.1))
                            " with "
                            (most.0.name.0)
                            ". "
                            (priced.iter().map(|p| say!(p.0.name.0, " is ", total(p.1))).collect::<Vec<_>>().join(", "))
                            "."
                        } {
                        div.cost-scale {
                            @for (m, v) in others {
                                span
                                    class=[(c.near == Some(m.id.0)).then_some("is-near")]
                                    style={ "left:" (pct(at(*v))) }
                                    data-set={ "near=" (m.id.0) }
                                    data-x=(fixed(at(*v), 4)) {}
                            }
                            @for (m, v) in &priced {
                                i
                                    style={ "left:" (pct(at(*v))) }
                                    data-set={ "near=" (m.id.0) }
                                    data-x=(fixed(at(*v), 4)) {}
                            }
                        }
                        @for (i, (m, _)) in priced.iter().enumerate() {
                            @let x = if places
                                .iter()
                                .enumerate()
                                .any(|(k, o)| k != i && (o - places[i]).abs() < 0.085)
                            {
                                apart[i]
                            } else {
                                places[i]
                            };
                            div
                                class={ "bill-pin" @if c.near == Some(m.id.0) { " is-near" } }
                                style={ "left:" (pct(x)) } {
                                (lab_tile(&m.lab, Tile::Small))
                            }
                        }
                    }
                    p.scale-ends {
                        span { (least.0.name.0) b { (total(least.1)) } }
                        span { (most.0.name.0) b { (total(most.1)) } }
                    }
                    p.bill-near {
                        @if let Some(s) = shown {
                            strong { (s.0.name.0) }
                            " would be "
                            (total(s.1))
                            " "
                            (per)
                            "."
                        } @else if let Some(0) = less {
                            strong { "Nothing we track costs less" }
                            " for this work."
                        } @else if let Some(l) = less {
                            strong { (l) " of " (all.len() - 1) " other models cost less" }
                            " for this work. Point at a mark, or tap it, to see which."
                        } @else {
                            "Each mark is a model. Point at one, or tap it, to see its price."
                        }
                    }
                }
            }
        }
    }
}

fn row(
    c: &Cost,
    m: &'static Model,
    score: Option<f64>,
    e: &Result<Estimate, String>,
    most: f64,
    cheapest: bool,
    top: bool,
) -> Html {
    let link = say!(
        path(m),
        if c.effort.is_empty() {
            String::new()
        } else {
            say!("?effort=", c.effort)
        }
    );
    let (cur, k) = (c.currency(), c.rate());
    let money = |v: f64| money_in(v * k, &cur);
    let e = match e {
        Err(why) => {
            return html! { div.cost-row-card.na data-key=(m.id.0) { a href=(link) { (m.name.0) } span { (why) } } };
        }
        Ok(e) => e,
    };
    let month = e.cost * c.req;
    let width = (month / most * 100.0).clamp(0.8, 100.0);
    let q = &e.parts;
    let share = q.in_cost / (q.in_cost + q.out_cost).max(1e-9);
    let base = price_at(m, c.day);
    let (fresh, cached) = (c.input * (1.0 - q.h), c.input * q.h);
    let mut lines = vec![];
    match q.cache_read {
        Some(r) if q.h > 0.0 => {
            lines.push(say!(
                "Fresh input: ",
                grouped(fresh.round() as u64),
                " tokens × ",
                rate(q.i),
                "/1M = ",
                money(fresh * q.i / 1e6)
            ));
            lines.push(say!(
                "Cached input: ",
                grouped(cached.round() as u64),
                " tokens × ",
                rate(q.i),
                " × ",
                fixed(r * 100.0, 0),
                "% = ",
                money(cached * q.i * r / 1e6)
            ));
        }
        _ => lines.push(say!(
            "Input: ",
            n(c.input),
            " tokens × ",
            rate(q.i),
            "/1M = ",
            money(q.in_cost)
        )),
    }
    lines.push(say!(
        "Output: ",
        n(c.output),
        " tokens × ",
        rate(q.o),
        "/1M = ",
        money(q.out_cost)
    ));
    if !q.fast.is_empty() {
        lines.push(say!("Speed tier applied: ", q.fast));
    }
    if let Some(b) = base
        && (q.i != b.input || q.o != b.output)
    {
        lines.push(say!(
            "Adjusted from base ",
            rate(b.input),
            " / ",
            rate(b.output),
            " per 1M"
        ));
    }
    if q.batch > 0.0 {
        lines.push(say!("Batch discount: ", fixed(q.batch * 100.0, 0), "% off total"));
    }
    lines.push(if c.sample {
        say!("Sample request: ", money(e.cost))
    } else {
        say!(
            "One request: ",
            money(e.cost),
            " × ",
            n(c.req),
            " requests = ",
            money(month),
            " / month"
        )
    });
    html! {
        div.cost-row-card data-key=(m.id.0) {
            (lab_tile(&m.lab, Tile::Medium))
            div.cost-row-name {
                a href=(link) { (m.name.0) }
                small {
                    @if m.restricted {
                        "Approved partners only"
                    } @else if let Some(s) = score {
                        "Score "
                        (fixed(s, 1))
                    } @else {
                        (m.lab.0)
                    }
                    @if cheapest { span.pill.pill-emerald { "Cheapest" } }
                    @if top { span.pill.pill-emerald { "Highest score" } }
                }
            }
            div.cost-stack-track aria-hidden="true" {
                div.cost-bar-in style={ "width:" (fixed(width * share, 1)) "%" } {}
                div.cost-bar-out style={ "width:" (fixed(width * (1.0 - share), 1)) "%" } {}
            }
            div.cost-row-sum {
                strong.mono { @if c.sample { (money(e.cost)) } @else { (monthly_in(month * k, &cur)) } }
                span { @if c.sample { " per request" } @else { (money(e.cost)) "/req" } }
            }
            details.maths-drawer {
                summary aria-label={ "Show the maths for " (m.name.0) } { (icon_with(Icon::Plus, 19, "", "2")) }
                div {
                    ol { @for l in &lines { li { (l) } } }
                    p {
                        (fixed(share * 100.0, 0))
                        "% of the price is for reading and "
                        (fixed((1.0 - share) * 100.0, 0))
                        "% for writing and thinking."
                    }
                    button.btn.btn-sm
                        type="button"
                        data-do="compare"
                        data-id=(m.id.0)
                        data-name=(m.name.0)
                        aria-pressed="false" {
                        (icon(Icon::GitCompareArrows, 14))
                        " "
                        span { "Compare" }
                    }
                }
            }
            @if !e.notes.is_empty() { p.cost-row-notes { (e.notes.join(" · ")) } }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn field(
    id: &str,
    key: &str,
    label: &str,
    hint: String,
    value: f64,
    max: f64,
    unit: Html,
    slider: &str,
    tip: Html,
) -> Html {
    let pos = to_pos(value.min(max), max);
    html! {
        div.field-group {
            label for=(id) { span { (label) } small { (hint) } }
            span.field-unit {
                input #(id) .field-input type="number" min="0" max=(raw_n(max)) value=(raw_n(value)) data-set=(key);
                b.field-shown aria-hidden="true" { (n(value)) }
                em { (unit) }
            }
            input.atelier-range
                type="range"
                min="0"
                max="1000"
                value=(raw_n(pos))
                style={ "--at:" (fixed(pos / 1000.0, 3)) }
                aria-label=(slider)
                aria-valuetext={ (n(value)) " " (slider.trim_end_matches(" slider").to_ascii_lowercase()) }
                data-set={ (key) "-pos" };
            (tip)
        }
    }
}

pub fn view(c: &Cost) -> Html {
    let (cur, k) = (c.currency(), c.rate());
    let general: Vec<_> = c.sorted(
        MODELS
            .iter()
            .filter(|m| m.kind == ModelKind::General && !retired(m, today()))
            .map(|m| c.priced(m))
            .collect(),
    );
    let ok: Vec<_> = general.iter().filter(|x| x.2.is_ok()).collect();
    let cost_of = |x: &(&'static Model, Option<f64>, Result<Estimate, String>)| x.2.as_ref().map_or(0.0, |e| e.cost);
    let most = ok.iter().map(|x| cost_of(x) * c.req).fold(1e-9, f64::max);
    let pinned: Vec<_> = c.sorted(
        c.ids
            .iter()
            .filter_map(|id| MODELS.iter().find(|m| m.id == *id))
            .map(|m| c.priced(m))
            .collect(),
    );
    let pool: Vec<_> = if pinned.is_empty() {
        ok.iter().map(|x| (*x).clone()).collect()
    } else {
        pinned.iter().filter(|x| x.2.is_ok()).cloned().collect::<Vec<_>>()
    };
    let mut by_cost = pool.clone();
    rules::sort(&mut by_cost, |a, b| cost_of(a).total_cmp(&cost_of(b)));
    let cheapest = by_cost.first().map(|x| x.0.id.0);
    let tied = by_cost.len() > 1 && cost_of(&by_cost[0]) == cost_of(&by_cost[1]);
    let highest = pool
        .iter()
        .filter(|x| x.0.aa.is_some())
        .max_by(|a, b| {
            a.0.aa
                .map_or(0.0, |s| s.index)
                .total_cmp(&b.0.aa.map_or(0.0, |s| s.index))
        })
        .map(|x| x.0.id.0);
    let line = |x: &(&'static Model, Option<f64>, Result<Estimate, String>), notes: bool| {
        let (m, _, e) = x;
        Line {
            m,
            cost: e.as_ref().ok().map(|e| e.cost),
            reason: e.as_ref().err().cloned().unwrap_or_default(),
            reading: e.as_ref().map_or(0.0, |e| {
                e.parts.in_cost / (e.parts.in_cost + e.parts.out_cost).max(1e-9)
            }),
            tags: if pinned.len() == 1 {
                vec![]
            } else {
                [
                    (!tied && Some(m.id.0) == cheapest).then_some("Cheapest"),
                    (Some(m.id.0) == highest).then_some("Highest score"),
                ]
                .into_iter()
                .flatten()
                .collect()
            },
            notes: if notes {
                e.as_ref().map_or(vec![], |e| {
                    e.notes
                        .iter()
                        .filter(|n| {
                            [
                                "No published batch",
                                "Batch not",
                                "Cache price",
                                "No faster",
                                "surcharge",
                                "prompt rate",
                            ]
                            .iter()
                            .any(|k| n.contains(k))
                        })
                        .map(|n| plain_note(n))
                        .collect()
                })
            } else {
                vec![]
            },
        }
    };
    let lines: Vec<Line> = if pinned.is_empty() {
        let mut ids = vec![];
        for id in [highest, cheapest].into_iter().flatten() {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        ids.iter()
            .filter_map(|id| general.iter().find(|x| x.0.id == **id))
            .map(|x| line(x, false))
            .collect()
    } else {
        pinned.iter().map(|x| line(x, true)).collect()
    };
    let others: Vec<(&'static Model, f64)> = pinned
        .iter()
        .chain(general.iter().filter(|x| !c.ids.contains(&x.0.id.0)))
        .filter(|x| !lines.iter().any(|l| l.m.id == x.0.id))
        .filter_map(|x| x.2.as_ref().ok().filter(|e| e.cost > 0.0).map(|e| (x.0, e.cost)))
        .collect();
    let mut totals: Vec<f64> = lines.iter().filter_map(|l| l.cost.filter(|v| *v > 0.0)).collect();
    rules::sort(&mut totals, f64::total_cmp);
    let mut range: Vec<String> = vec![];
    for v in [totals.first(), totals.last()].into_iter().flatten() {
        let t = if c.sample {
            money_in(v * k, &cur)
        } else {
            monthly_in(v * c.req * k, &cur)
        };
        if !range.contains(&t) {
            range.push(t);
        }
    }
    let needle = words(&c.search);
    let matches = |m: &Model| {
        needle
            .split(' ')
            .all(|t| words(&say!(m.name.0, " ", m.lab.0, " ", m.role.0)).contains(t))
    };
    let shown_pinned: Vec<_> = pinned.iter().filter(|x| matches(x.0)).collect();
    let shown_all: Vec<_> = general
        .iter()
        .filter(|x| !c.ids.contains(&x.0.id.0) && matches(x.0))
        .collect();
    let mut local = c.query(true);
    if !local.contains("date=") {
        local += &say!("&date=", c.day);
    }
    let mut cloud: Vec<String> = settings(&local)
        .into_iter()
        .filter(|(k, _)| {
            [
                "in", "out", "req", "example", "date", "effort", "cache", "batch", "fast", "long", "cur", "fx",
            ]
            .contains(&k.as_str())
        })
        .map(|(k, v)| say!(k, "=", encode(&v)))
        .collect();
    let single = c.asked.len() == 1 && c.ids.len() == 1;
    cloud.push(if single {
        say!("cloud=", c.ids[0])
    } else {
        "cloud=choose".into()
    });
    if !single && !c.asked.is_empty() {
        cloud.push(say!("choices=", encode(&c.asked.join(","))));
    }
    let pressed = |on: bool| if on { "true" } else { "false" };
    html! {
        section.page-hero {
            div.container {
                h1.page-title { "What will it cost?" }
                p.page-lead {
                    (if c.sample {
                        "This example is one request. Set your monthly volume to estimate a bill."
                    } else {
                        "Choose what you’re building, then adjust the numbers to match."
                    })
                    @if !c.effort.is_empty() {
                        " Scores use "
                        (effort_label(c.effort))
                        " effort. Costs use the amounts below."
                    }
                }
                @if cur != "USD" { p.work-hint { "Manual exchange rate: 1 USD = " (raw_n(k)) " " (cur) } }
                @if !c.notes.is_empty() { p.cost-notice role="status" { (c.notes.join(" ")) } }
            }
        }
        div.container.cost-body {
            div class={ "cost-layout" @if !pinned.is_empty() { " has-picks" } } {
                div.cost-form-card {
                    div.filter-group.cost-presets role="group" aria-label="Sample workloads" {
                        span { "What are you building?" }
                        @for (i, p) in PRESETS.iter().enumerate() {
                            button.chip
                                type="button"
                                aria-pressed=(pressed(c.preset == Some(i)))
                                data-set={ "preset=" (i) } {
                                (p.0)
                            }
                        }
                    }
                    (field(
                        "cIn",
                        "in",
                        "Each request reads",
                        in_words(c.input),
                        c.input,
                        TOKENS,
                        term("tokens", "tokens"),
                        "Input tokens slider",
                        html! {},
                    ))
                    (field(
                        "cOut",
                        "out",
                        "And writes",
                        in_words(c.output),
                        c.output,
                        TOKENS,
                        html! {"tokens"},
                        "Output tokens slider",
                        html! {
                            span.cost-tip {
                                "Include any "
                                (term("thinking-tokens", "thinking tokens"))
                                " billed as output."
                            }
                        },
                    ))
                    (field(
                        "cReq",
                        "req",
                        "Requests a month",
                        if c.req >= 30.0 {
                            say!("about ", grouped((c.req / 30.0).round() as u64), " a day")
                        } else {
                            String::new()
                        },
                        c.req,
                        REQUESTS,
                        html! {"requests"},
                        "Requests per month slider",
                        html! {},
                    ))
                    details open[c.more] {
                        summary data-set="more=" {
                            span { "Discounts, dates and currency" }
                            (icon(Icon::ChevronDown, 18))
                        }
                        div.cost-options {
                            div.field-group {
                                label for="cDate" { "Prices as of" }
                                select #cDate .select-pill data-set="date" {
                                    @for (i, d) in price_days().iter().enumerate() {
                                        option value=(d) selected[*d == c.day] {
                                            @if i == 0 { "Today (" (date(d)) ")" } @else { (date(d)) }
                                        }
                                    }
                                }
                            }
                            div.field-group {
                                label for="cCache" { span { "Input read from cache" } small { (raw_n(c.cache)) "%" } }
                                input
                                    #cCache
                                    .atelier-range
                                    type="range"
                                    min="0"
                                    max="100"
                                    step="5"
                                    value=(raw_n(c.cache))
                                    style={ "--at:" (fixed(c.cache / 100.0, 2)) }
                                    aria-valuetext={ (raw_n(c.cache)) "% cached" }
                                    data-set="cache";
                            }
                            label.cost-check {
                                input type="checkbox" checked[c.batch] data-set="batch=";
                                span { "Use batch API (discounted where published)" }
                            }
                            label.cost-check {
                                input type="checkbox" checked[c.fast] data-set="fast=";
                                span { "Use faster speed tier where offered (1.8×–3×)" }
                            }
                            label.cost-check {
                                input type="checkbox" checked[c.long] data-set="long=";
                                span { "Allow long decode, which lifts the output cap on models that offer it" }
                            }
                            div.cost-currency {
                                div.field-group {
                                    label for="cCur" { "Currency" }
                                    input #cCur .field-input type="text" maxlength="3" value=(c.cur) data-set="cur";
                                }
                                div.field-group {
                                    label for="cRate" { "Rate / US$1" }
                                    input
                                        #cRate
                                        .field-input
                                        type="number"
                                        step="0.01"
                                        min="0.0001"
                                        value=(raw_n(c.fx))
                                        data-set="fx";
                                }
                            }
                        }
                    }
                    @if !range.is_empty() {
                        p.cost-live aria-hidden="true" {
                            strong { (range.join(" to ")) }
                            " "
                            (if c.sample {"a request"} else {"a month"})
                        }
                    }
                }
                div.cost-result {
                    (bill(
                        c,
                        html! {
                            "Each one reads "
                            (in_words(c.input))
                            " and writes "
                            (in_words(c.output))
                            ". Prices on "
                            (date(c.day))
                            @if c.cache > 0.0 { ", " (raw_n(c.cache)) "% cached" }
                            @if c.batch { ", batch requested" }
                            @if c.fast { ", faster tier requested" }
                            "."
                        },
                        &lines,
                        &others,
                    ))
                    div.cost-actions {
                        button.btn type="button" data-do="copy" data-copy=(address("/cost", &c.query(true))) {
                            (icon(Icon::Share2, 15))
                            " Share estimate"
                        }
                        button.btn type="button" data-do="export" data-kind="md" { (icon(Icon::Copy, 15)) " Markdown" }
                        button.btn.btn-ghost type="button" data-set="reset=" {
                            (icon(Icon::RotateCcw, 15))
                            " Reset to example"
                        }
                        a.text-link href={ "/local/cost?" (cloud.join("&")) } {
                            "Compare with running it yourself "
                            (icon(Icon::ArrowRight, 14))
                        }
                    }
                }
            }
            section.cost-list aria-labelledby="h-every" {
                div.section-head {
                    div {
                        h2 #h-every { "Every model at this workload" }
                        p { "Open one to see how its price is worked out." }
                    }
                    p.cost-key aria-hidden="true" { span { "Reading" } span { "Writing" } }
                }
                div.directory-controls {
                    label.input-box {
                        (icon(Icon::Search, 18))
                        input
                            type="search"
                            value=(c.search)
                            data-set="search"
                            placeholder="Find a model or lab"
                            aria-label="Filter cost rows by model or lab";
                    }
                    div.directory-order role="group" aria-label="Order cost estimates" {
                        @for (s, k2, label) in [
                            (Sort::Cheap, "cheap", "Cheapest first"),
                            (Sort::Smart, "smart", "Highest score"),
                            (Sort::Value, "value", "Best for the price"),
                        ] {
                            button type="button" aria-pressed=(pressed(c.sort == s)) data-set={ "sort=" (k2) } {
                                (label)
                            }
                        }
                    }
                }
                @if !shown_pinned.is_empty() {
                    h3.cost-group { "Selected models" }
                    div.cost-rows {
                        @for x in &shown_pinned {
                            (row(
                                c,
                                x.0,
                                x.1,
                                &x.2,
                                most,
                                !tied && cheapest == Some(x.0.id.0),
                                highest == Some(x.0.id.0),
                            ))
                        }
                    }
                    h3.cost-group { "All other general-purpose models" }
                }
                @if shown_all.is_empty() && shown_pinned.is_empty() {
                    div.directory-none {
                        p { "No models match “" (c.search) "”." }
                        button.btn type="button" data-set="search=" { "Clear filter" }
                    }
                } @else if !shown_all.is_empty() {
                    div.cost-rows {
                        @for x in &shown_all {
                            (row(
                                c,
                                x.0,
                                x.1,
                                &x.2,
                                most,
                                !tied && cheapest == Some(x.0.id.0),
                                highest == Some(x.0.id.0),
                            ))
                        }
                    }
                }
                p.cost-fine {
                    "Included: each lab’s higher rates for long prompts, and its published cache and batch discounts "
                    "when you turn them on. "
                    a href="/methods#pricing-rules" { "See the rules" }
                    ". Excluded: tax, data-residency uplifts, tool fees, retries and app subscriptions."
                }
            }
        }
    }
}

pub fn page() -> Page {
    let n = MODELS
        .iter()
        .filter(|m| m.kind == ModelKind::General && !retired(m, today()))
        .count();
    Page {
        path: "/cost".into(),
        title: "AI API cost calculator".into(),
        description: say!(
            "Estimate a monthly API bill across ",
            n.to_string(),
            " models, with long-context surcharges, cached input, batch discounts, speed tiers and currency \
                conversion. The full maths on every row."
        ),
        section: Section::Models,
        active: "",
        styles: &["controls", "cost", "cost-scale"],
        terms: &["tokens", "thinking-tokens"],
        tool: Some("cost"),
        body: html! { div data-tool="cost" data-saved="cost" { (view(&Cost::read(""))) } },
    }
}
