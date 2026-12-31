//! The Capability Map (`/pro`): every scored model by score and price, with one picked out.
use crate::{
    best::{compare_button, hold},
    bits::{Tile, address, encode, fold, icon, settings, term},
    directory::{EFFORTS, effort_label},
    frame::{Page, Section},
    icon::Icon,
    model::{lab_tile, path},
    value_map::{Map, value_map},
};
use facts::{DATES, MODELS, Model, SHORTLISTS, Shortlist, TABLE_IDS};
use maud::{Html, html};
use rules::{
    models::{active, eff_at, is_new, lab_color, map_start, price_at, price_days, sample_cost, score},
    say, today,
    words::{LABS, date, fixed, price, rate},
};

fn scored(m: &Model) -> bool {
    score(m).is_some() && m.prices.is_some()
}
/// Labs with at least one model on the map.
fn map_labs() -> Vec<&'static str> {
    LABS.iter()
        .copied()
        .filter(|l| MODELS.iter().any(|m| m.lab == *l && scored(m)))
        .collect()
}
fn tasks() -> Vec<(&'static Shortlist, Vec<&'static str>)> {
    SHORTLISTS
        .iter()
        .map(|t| {
            (
                t,
                t.models
                    .iter()
                    .map(|m| m.0)
                    .filter(|id| active().any(|m| m.id == *id && scored(m)))
                    .collect::<Vec<_>>(),
            )
        })
        .filter(|(_, ids)| !ids.is_empty())
        .collect()
}

#[derive(Clone)]
pub struct MapView {
    pub labs: Vec<&'static str>,
    pub effort: &'static str,
    pub per_task: bool,
    pub day: &'static str,
    pub zoom: bool,
    pub task: Option<&'static str>,
    pub selected: &'static str,
    pub filters: bool,
    /// On screen only: the filters sheet has just opened or closed, so focus moves into it or back to its button.
    pub opened: bool,
    pub closed: bool,
}
impl MapView {
    pub fn read(query: &str) -> MapView {
        let set = settings(query);
        let get = |k: &str| set.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str());
        let all = map_labs();
        let labs: Vec<&'static str> = get("labs")
            .map(|l| all.iter().copied().filter(|x| l.split(',').any(|y| y == *x)).collect())
            .unwrap_or_default();
        MapView {
            labs: if labs.len() == all.len() { vec![] } else { labs },
            effort: EFFORTS
                .iter()
                .copied()
                .find(|e| Some(*e) == get("effort"))
                .unwrap_or(""),
            per_task: get("axis") == Some("task"),
            day: get("date")
                .and_then(|d| price_days().into_iter().find(|x| *x == d))
                .unwrap_or(today()),
            zoom: get("zoom") == Some("1"),
            task: get("task")
                .and_then(|t| tasks().into_iter().find(|x| x.0.id == *t))
                .map(|x| x.0.id.0),
            selected: get("sel")
                .and_then(|s| active().find(|m| m.id == *s && scored(m)))
                .map_or_else(map_start, |m| m.id.0),
            filters: false,
            opened: false,
            closed: false,
        }
    }
    pub fn query(&self) -> String {
        let mut q: Vec<String> = vec![];
        if !self.labs.is_empty() {
            q.push(say!(
                "labs=",
                encode(
                    &map_labs()
                        .into_iter()
                        .filter(|l| self.labs.contains(l))
                        .collect::<Vec<_>>()
                        .join(",")
                )
            ));
        }
        if !self.effort.is_empty() {
            q.push(say!("effort=", self.effort));
        }
        if self.per_task {
            q.push("axis=task".into());
        }
        if self.day != today() {
            q.push(say!("date=", self.day));
        }
        if self.zoom {
            q.push("zoom=1".into());
        }
        if let Some(t) = self.task {
            q.push(say!("task=", t));
        }
        if self.selected != map_start() {
            q.push(say!("sel=", self.selected));
        }
        q.join("&")
    }
    pub fn address(&self) -> String {
        address("/pro", &self.query())
    }
    pub fn change(&mut self, k: &str, v: &str) -> bool {
        self.opened = false;
        self.closed = false;
        match k {
            "lab" | "solo" => {
                if let Some(lab) = map_labs().into_iter().find(|l| *l == v) {
                    let all = map_labs();
                    let now: Vec<&str> = if self.labs.is_empty() {
                        all.clone()
                    } else {
                        self.labs.clone()
                    };
                    let next: Vec<&str> = if k == "solo" {
                        if now == [lab] { vec![] } else { vec![lab] }
                    } else if now.contains(&lab) {
                        if now.len() > 1 {
                            now.into_iter().filter(|l| *l != lab).collect()
                        } else {
                            now
                        }
                    } else {
                        all.iter().copied().filter(|l| *l == lab || now.contains(l)).collect()
                    };
                    self.labs = if next.len() == all.len() { vec![] } else { next };
                }
            }
            "labs" => self.labs = vec![],
            "effort" => self.effort = EFFORTS.iter().copied().find(|e| *e == v).unwrap_or(""),
            "axis" => self.per_task = v == "task",
            "date" => self.day = price_days().into_iter().find(|d| *d == v).unwrap_or(today()),
            "zoom" => self.zoom = !self.zoom,
            "task" => {
                self.task = tasks().into_iter().find(|x| x.0.id == *v).map(|x| x.0.id.0);
                if let Some(first) = tasks()
                    .into_iter()
                    .find(|x| Some(x.0.id.0) == self.task)
                    .and_then(|x| x.1.first().copied())
                {
                    self.selected = first;
                }
            }
            "model" => {
                if let Some(m) = active().find(|m| m.id == *v && scored(m)) {
                    self.selected = m.id.0;
                }
            }
            "filters" => {
                self.closed = self.filters && v != "open";
                self.filters = v == "open";
                self.opened = self.filters;
                return false;
            }
            _ => return false,
        }
        true
    }
}

pub fn view(v: &MapView) -> Html {
    let all = map_labs();
    let task = v
        .task
        .and_then(|t| tasks().into_iter().find(|x| x.0.id == *t && hold(x.0).is_none()));
    let sel: &'static Model = active().find(|m| m.id == *v.selected).unwrap_or(&MODELS[0]);
    let (eff, headline, p, req) = (
        eff_at(sel, v.effort),
        eff_at(sel, ""),
        price_at(sel, v.day),
        sample_cost(sel, v.day),
    );
    let effort_q = if v.effort.is_empty() {
        String::new()
    } else {
        say!("?effort=", v.effort)
    };
    let changed = [
        !v.labs.is_empty(),
        !v.effort.is_empty(),
        v.per_task,
        v.day != today(),
        v.zoom,
    ]
    .iter()
    .filter(|x| **x)
    .count();
    let in_view = |m: &Model| v.labs.is_empty() || v.labs.contains(&m.lab.0);
    let scored_all: Vec<&'static Model> = active().filter(|m| scored(m)).collect();
    let mut ranked: Vec<&'static Model> = scored_all
        .iter()
        .copied()
        .filter(|m| in_view(m) && eff_at(m, v.effort).is_some() && (v.per_task || sample_cost(m, v.day).is_some()))
        .collect();
    if let Some((_, ids)) = &task {
        ranked = ids
            .iter()
            .filter_map(|id| ranked.iter().copied().find(|m| m.id == *id))
            .collect();
    } else {
        rules::sort(&mut ranked, |a, b| {
            eff_at(b, v.effort)
                .map_or(0.0, |e| e.index)
                .total_cmp(&eff_at(a, v.effort).map_or(0.0, |e| e.index))
        });
    }
    let missing: Vec<&str> = if v.effort.is_empty() {
        vec![]
    } else {
        scored_all
            .iter()
            .filter(|m| eff_at(m, v.effort).is_none() && in_view(m))
            .map(|m| m.name.0)
            .collect()
    };
    let mut dir_q = vec![];
    if !v.labs.is_empty() {
        dir_q.push(say!("labs=", encode(&v.labs.join(","))));
    }
    if !v.effort.is_empty() {
        dir_q.push(say!("effort=", v.effort));
    }
    let directory = address("/models", &dir_q.join("&"));
    let pressed = |on: bool| if on { "true" } else { "false" };
    let labs_shown: Vec<&str> = if v.labs.is_empty() { all.clone() } else { v.labs.clone() };
    let focus: Vec<&str> = task.as_ref().map_or(vec![], |t| t.1.clone());
    html! {
        section.page-hero {
            div.container {
                h1.page-title { "Capability map" }
                p.page-lead {
                    "Each dot is a model. Higher is smarter, and further right costs more. The green line joins the "
                    "best score you can get at each price."
                }
            }
        }
        div.container {
            div.map-bar {
                div.filter-group role="group" aria-label="Best for" {
                    button.chip type="button" aria-pressed=(pressed(task.is_none())) data-set="task=" { "Everything" }
                    @for (t, _) in tasks().iter().filter(|x| hold(x.0).is_none()) {
                        button.chip
                            type="button"
                            aria-pressed=(pressed(v.task == Some(t.id.0)))
                            data-set={ "task=" (t.id.0) } {
                            (t.name.0)
                        }
                    }
                }
                button.btn
                    type="button"
                    aria-expanded=(pressed(v.filters))
                    aria-controls="map-filters"
                    data-focus[v.closed]
                    data-set=(if v.filters {"filters="} else {"filters=open"}) {
                    (icon(Icon::SlidersHorizontal, 15))
                    " Filters"
                    @if changed > 0 { " (" (changed) ")" }
                }
            }
            div
                class={ "criteria-rail-backdrop" @if v.filters { " is-open" } }
                data-set="filters="
                aria-hidden="true" {}
            section
                #map-filters
                class={ "map-filters" @if v.filters { " is-open is-wide-open" } }
                aria-label="Map filters"
                role=[v.filters.then_some("dialog")] {
                div.rail-mobile-head {
                    strong { "Map filters" }
                    button.icon-btn type="button" aria-label="Close filters" data-set="filters=" data-focus[v.opened] {
                        (icon(Icon::X, 16))
                    }
                }
                fieldset.filter-group.is-wide {
                    legend { "Made by" }
                    @for lab in &all {
                        button.chip.is-lab
                            type="button"
                            aria-pressed=(pressed(labs_shown.contains(lab)))
                            title="Click to toggle. Double-click or Alt+click to show only this lab."
                            data-set={ "lab=" (lab) }
                            data-solo={ "solo=" (lab) } {
                            i style={ "--c:" (lab_color(lab)) } {}
                            (lab)
                        }
                    }
                    @if !v.labs.is_empty() { button.chip type="button" data-set="labs=" { "All labs" } }
                }
                fieldset.filter-group {
                    legend { "Scores at " (term("effort", "effort")) }
                    @for e in EFFORTS {
                        button.chip type="button" aria-pressed=(pressed(v.effort == e)) data-set={ "effort=" (e) } {
                            @if e.is_empty() { "Main score" } @else { (effort_label(e)) }
                        }
                    }
                }
                fieldset.filter-group {
                    legend { "Cost" }
                    button.chip type="button" aria-pressed=(pressed(!v.per_task)) data-set="axis=req" { "Per request" }
                    button.chip type="button" aria-pressed=(pressed(v.per_task)) data-set="axis=task" { "Per task" }
                }
                @let days = price_days();
                @if days.len() > 1 && !v.per_task {
                    fieldset.filter-group {
                        legend { "Prices" }
                        @for (i, d) in days.iter().enumerate() {
                            button.chip type="button" aria-pressed=(pressed(v.day == *d)) data-set={ "date=" (d) } {
                                @if i == 0 {
                                    "Today"
                                } @else {
                                    "From "
                                    (date(d).rsplit_once(' ').map_or(String::new(), |(a, _)| a.into()))
                                }
                            }
                        }
                    }
                }
                button.chip type="button" aria-pressed=(pressed(v.zoom)) data-set="zoom=" {
                    (icon(Icon::ZoomIn, 15))
                    " Top scores (45+)"
                }
                button.btn.btn-sm type="button" data-do="share" { (icon(Icon::Share2, 14)) " Share view" }
                div.rail-mobile-apply {
                    button.btn.btn-primary style="flex:1" type="button" data-set="filters=" { "Show the map" }
                }
            }
            div.map-layout {
                div {
                    (value_map(&Map {
                        labs: (!v.labs.is_empty()).then_some(&v.labs[..]),
                        day: v.day,
                        effort: v.effort,
                        per_task: v.per_task,
                        zoom: v.zoom,
                        selected: Some(sel.id.0),
                        focus: &focus,
                        picks: true,
                    }))
                }
                aside #map-inspector .map-inspector aria-live="polite" {
                    @if let Some((t, ids)) = &task {
                        p.map-why {
                            strong { (t.lead.0) }
                            " "
                            @match ids.iter().position(|id| *id == sel.id.0) {
                                Some(i) => { "#" (i + 1) " on our " (t.name.to_ascii_lowercase()) " shortlist." },
                                None => { "Not on our " (t.name.to_ascii_lowercase()) " shortlist." },
                            }
                            " "
                            a.text-link href={ "/best/" (t.id.0) } { "See why" }
                        }
                    }
                    div.map-model {
                        (lab_tile(&sel.lab, Tile::Large))
                        div {
                            h2.display { (sel.name.0) }
                            p { (sel.role.0) @if is_new(sel) { span.pill.pill-emerald { "New" } } }
                        }
                    }
                    dl.map-facts {
                        div {
                            dt { "Score" @if let Some(e) = eff { ", " (crate::directory::effort_label(e.level)) } }
                            dd { @match eff { Some(e) => (fixed(e.index, 0)), None => "—" } }
                        }
                        div { dt { "Sample request" } dd { @match req { Some(c) => (price(c)), None => "—" } } }
                        div {
                            dt { "Benchmark task" }
                            dd { @match eff { Some(e) => (price(e.task_cost)), None => "—" } }
                        }
                        div { dt { "Output per 1M" } dd { @match p { Some(p) => (rate(p.output)), None => "—" } } }
                    }
                    @if let (false, None, Some(h)) = (v.effort.is_empty(), eff, headline) {
                        p.map-untested {
                            "Not measured at "
                            (effort_label(v.effort))
                            ". Its main score is "
                            (fixed(h.index, 0))
                            " at "
                            (effort_label(h.level))
                            "."
                        }
                    }
                    p { (sel.summary.0) }
                    div.map-actions {
                        a.btn.btn-primary href={ (path(sel)) (effort_q) } {
                            "Model details "
                            (icon(Icon::ArrowRight, 14))
                        }
                        (compare_button(sel))
                        a.btn.btn-ghost.btn-sm
                            href={ "/cost?m=" (sel.id.0) @if v.day != today() { "&date=" (v.day) } } {
                            (icon(Icon::Calculator, 13))
                            " Estimate cost"
                        }
                        @if let Some(t) = sel.benchmark_table.filter(|t| TABLE_IDS.contains(&t.0)) {
                            a.btn.btn-ghost.btn-sm href={ "/benchmarks#" (t.0) } {
                                (icon(Icon::ChartColumn, 13))
                                " Lab table"
                            }
                        }
                    }
                }
            }
            p.map-note {
                "Point at or tap a dot, or tab to the map and use the arrow keys. "
                (active().count() - scored_all.len())
                " models have no current score or token price: "
                a.text-link href=(directory) { "see the full directory" }
                ". Prices last checked in full on "
                (date(&DATES.full_review))
                "."
            }
            @if !missing.is_empty() {
                p.map-missing-note { "Not tested at " (effort_label(v.effort)) ": " (missing.join(", ")) "." }
            }
            section.band {
                (fold(
                    None,
                    None,
                    &task.as_ref().map_or_else(
                        || "Every scored model, in a list".to_string(),
                        |t| say!(t.0.name.0, " shortlist, in order"),
                    ),
                    &say!(
                        if v.effort.is_empty() {
                            "Each model’s main score".to_string()
                        } else {
                            say!("Scores at ", effort_label(v.effort), " effort")
                        },
                        ". ",
                        if v.per_task {
                            "Cost per benchmark task."
                        } else {
                            "Cost for reading 75,000 words and writing 7,500."
                        }
                    ),
                    html! {
                        div.table-shell {
                            table.data-table {
                                thead {
                                    tr {
                                        th { "Model" }
                                        th { "Lab" }
                                        th { "Role" }
                                        th.num { "Score" }
                                        th.num { (if v.per_task {"Benchmark task"} else {"Sample request"}) }
                                    }
                                }
                                tbody {
                                    @for m in &ranked {
                                        @let e = eff_at(m, v.effort);
                                        @let c = if v.per_task {e.map(|e| e.task_cost)} else {sample_cost(m, v.day)};
                                        @let on = m.id == sel.id;
                                        tr
                                            class={ "map-row-selectable" @if on { " map-row-active" } }
                                            data-key=(m.id.0) {
                                            td {
                                                div.map-row-name {
                                                    a href={ (path(m)) (effort_q) } { (m.name.0) }
                                                    button.map-inspect
                                                        type="button"
                                                        aria-label={ "Inspect " (m.name.0) }
                                                        aria-controls="map-inspector"
                                                        aria-pressed=(pressed(on))
                                                        data-set={ "model=" (m.id.0) } {
                                                        (if on {"Selected"} else {"Inspect"})
                                                    }
                                                }
                                            }
                                            td { (crate::compare::lab_dot(&m.lab)) }
                                            td { (m.role.0) }
                                            td.num {
                                                @if let Some(e) = e {
                                                    span.micro-bar {
                                                        strong { (fixed(e.index, 0)) }
                                                        span.micro-bar-track {
                                                            span.micro-bar-fill
                                                                style={
                                                                    "width:"
                                                                    (fixed((e.index / 70.0 * 100.0).min(100.0), 2))
                                                                    "%"
                                                                } {}
                                                        }
                                                    }
                                                }
                                            }
                                            td.num { @match c { Some(c) => (price(c)), None => "—" } }
                                        }
                                    }
                                }
                            }
                        }
                        a.text-link href=(directory) {
                            "See all "
                            (active().count())
                            " models "
                            (icon(Icon::ArrowRight, 14))
                        }
                    },
                ))
            }
        }
    }
}

pub fn page() -> Page {
    Page {
        path: "/pro".into(),
        title: "AI model capability against cost".into(),
        description: say!(
            "Every priced API model on one chart: Artificial Analysis Intelligence Index against official API cost, \
                with the price-performance frontier. Checked ",
            rules::words::month(&DATES.updated),
            "."
        ),
        section: Section::Models,
        active: "",
        styles: &["map"],
        terms: &["effort"],
        tool: Some("map"),
        body: html! { div data-tool="map" { (view(&MapView::read(""))) } },
    }
}
