//! Hardware for running models yourself (`/local/hardware`): pick a kind, a model it must run and a budget.
use crate::{
    bits::{address, encode, fold, icon, icon_with, settings, term},
    frame::{Page, Section},
    icon::Icon,
    local_answers::{SHORT_CHAT, memory_tiers, runs_well},
    local_kit::{
        badge, checked_line, device_art, installed, keep_units, local_mark, machine, memory_track, offer_cell, pools,
        shape, usd,
    },
    marks::maker_mark,
};
use facts::{CAD_PER_USD, FITS, Fits, HARDWARE, Hardware, MachineKind};
use maud::{Html, html};
use rules::{
    local::{Pace, Verdict, gb, judge, speed},
    say,
};

const BUDGETS: [u32; 4] = [2000, 4000, 7000, 12000];
const MAX_CMP: usize = 3;
const FIRST: usize = 10;
const FAMILIES: [(&str, &str, &[&str]); 4] = [
    ("card", "Graphics cards", &["card"]),
    ("laptop", "Laptops", &["laptop"]),
    ("mini", "Mini PCs", &["mini"]),
    ("desktop", "Desktops", &["desktop", "tower"]),
];
#[derive(Clone, Copy, PartialEq)]
pub enum Sort {
    Mem,
    Price,
    PerGb,
}

#[derive(Clone)]
pub struct Shop {
    pub model: Option<&'static Fits>,
    pub max: Option<u32>,
    pub family: Option<&'static str>,
    pub cmp: Vec<&'static str>,
    pub sort: Sort,
    pub carried: String,
    all: bool,
}
impl Shop {
    pub fn read(query: &str) -> Shop {
        let set = settings(query);
        let get = |k: &str| set.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str());
        let model = get("model").and_then(|id| FITS.iter().find(|m| m.id == id));
        let family = if get("view") == Some("gpu") {
            Some("card")
        } else {
            get("kind")
                .and_then(|k| FAMILIES.iter().find(|f| f.0 != "card" && f.0 == k))
                .map(|f| f.0)
        };
        let mut cmp: Vec<&'static str> = vec![];
        for id in get("cmp").unwrap_or("").split(',') {
            if let Some(h) = HARDWARE.iter().find(|h| h.id == id)
                && !cmp.contains(&h.id.0)
                && cmp.len() < MAX_CMP
            {
                cmp.push(h.id.0);
            }
        }
        let sort = match get("sort") {
            Some("price") => Sort::Price,
            Some("perGB") => Sort::PerGb,
            Some("mem") => Sort::Mem,
            _ if model.is_some() => Sort::Price,
            _ => Sort::Mem,
        };
        // Settings from the checker travel along, so its links keep the visitor's computer.
        let carried = set
            .iter()
            .filter(|(k, _)| !["view", "kind", "sort", "model", "max", "cmp"].contains(&k.as_str()))
            .map(|(k, v)| say!(encode(k), "=", encode(v)))
            .collect::<Vec<_>>()
            .join("&");
        Shop {
            model,
            max: get("max").and_then(|m| m.parse().ok()).filter(|m| BUDGETS.contains(m)),
            family,
            cmp,
            sort,
            carried,
            all: false,
        }
    }
    fn gpu(&self) -> bool {
        self.family == Some("card")
    }
    pub fn query(&self) -> String {
        let mut q: Vec<String> = if self.carried.is_empty() {
            vec![]
        } else {
            vec![self.carried.clone()]
        };
        if self.gpu() {
            q.push("view=gpu".into());
        } else if let Some(f) = self.family {
            q.push(say!("kind=", f));
        }
        if self.sort != if self.model.is_some() { Sort::Price } else { Sort::Mem } {
            q.push(say!(
                "sort=",
                match self.sort {
                    Sort::Mem => "mem",
                    Sort::Price => "price",
                    Sort::PerGb => "perGB",
                }
            ));
        }
        if let Some(m) = self.model {
            q.push(say!("model=", m.id.0));
        }
        if let Some(m) = self.max {
            q.push(say!("max=", m.to_string()));
        }
        if !self.cmp.is_empty() {
            q.push(say!("cmp=", encode(&self.cmp.join(","))));
        }
        q.join("&")
    }
    pub fn address(&self) -> String {
        address("/local/hardware", &self.query())
    }
    pub fn change(&mut self, k: &str, v: &str) -> bool {
        match k {
            "model" => self.model = FITS.iter().find(|m| m.id == *v),
            "max" => self.max = v.parse().ok().filter(|m| BUDGETS.contains(m)),
            "family" => {
                self.family = if self.family == Some(v) {
                    None
                } else {
                    FAMILIES.iter().find(|f| f.0 == v).map(|f| f.0)
                }
            }
            "families" => self.family = None,
            "cmp" => {
                if let Some(h) = HARDWARE.iter().find(|h| h.id == *v) {
                    match self.cmp.iter().position(|x| *x == h.id.0) {
                        Some(at) => {
                            self.cmp.remove(at);
                        }
                        None if self.cmp.len() < MAX_CMP => self.cmp.push(h.id.0),
                        None => {}
                    }
                }
            }
            "clear" => self.cmp.clear(),
            "sort" => {
                self.sort = match v {
                    "price" => Sort::Price,
                    "perGB" => Sort::PerGb,
                    _ => Sort::Mem,
                }
            }
            "unfilter" => {
                self.model = None;
                self.max = None;
            }
            "all" => {
                self.all = true;
                return false;
            }
            _ => return false,
        }
        true
    }
}

struct Row {
    h: &'static Hardware,
    usable: Option<f64>,
    sourced: bool,
    per_gb: Option<f64>,
    fit: Option<Verdict>,
    for_model: Option<Verdict>,
}
/// The biggest model whose 3-bit or better build fits at a short context.
fn largest(h: &Hardware) -> Option<Verdict> {
    let pc = machine(h)?;
    let mut by_size: Vec<&'static Fits> = FITS.iter().collect();
    rules::sort(&mut by_size, |a, b| {
        b.total_b.unwrap_or(0.0).total_cmp(&a.total_b.unwrap_or(0.0))
    });
    by_size.into_iter().map(|m| judge(m, &pc, &SHORT_CHAT)).find(runs_well)
}
fn describe(h: &'static Hardware, target: Option<&'static Fits>) -> Row {
    let pc = machine(h);
    let usable = pc.map(|m| m.usable());
    Row {
        h,
        usable,
        sourced: pc.and_then(|m| m.preset).and_then(|p| p.usable).is_some(),
        per_gb: h.offer.usd.zip(usable).map(|(p, u)| p / u),
        fit: largest(h),
        for_model: target.zip(pc).map(|(t, m)| judge(t, &m, &SHORT_CHAT)),
    }
}
fn speed_tag(target: &Fits, v: &Verdict, bandwidth: Option<f64>) -> Html {
    if let Some(s) = v.build.and_then(|b| speed(target, b, bandwidth)) {
        let p = Pace::of(s.middle());
        html! { span class={ "local-speed is-" (p.word()) } { (p.label()) ", est." } }
    } else {
        html! {}
    }
}

fn compare_panel(items: &[Row], target: Option<&'static Fits>) -> Html {
    let many = items.len() > 1;
    let num_row = |label: &str, cell: &dyn Fn(&Row) -> Html, num: &dyn Fn(&Row) -> Option<f64>, more: bool| {
        let vals: Vec<Option<f64>> = items.iter().map(num).collect();
        let valid: Vec<f64> = vals.iter().flatten().copied().collect();
        let best = (many && valid.len() > 1).then(|| {
            if more {
                valid.iter().copied().fold(f64::MIN, f64::max)
            } else {
                valid.iter().copied().fold(f64::MAX, f64::min)
            }
        });
        let tie = best.is_some_and(|b| valid.iter().all(|v| *v == b));
        html! {
            tr {
                th scope="row" { (label) }
                @for (d, v) in items.iter().zip(&vals) {
                    @let is_best = best.is_some() && !tie && *v == best;
                    td class=[is_best.then_some("compare-best")] {
                        @if is_best {
                            span.local-cmp-best { (icon_with(Icon::Check, 12, "", "2.5")) span { (cell(d)) } }
                        } @else {
                            (cell(d))
                        }
                    }
                }
            }
        }
    };
    let text_row = |label: &str, cell: &dyn Fn(&Row) -> Html| {
        html! { tr { th scope="row" { (label) } @for d in items { td { (cell(d)) } } } }
    };
    html! {
        div.local-cmp #cmp-panel aria-labelledby="h-cmp" {
            div.local-cmp-head {
                h3 #h-cmp { @if many { "Comparing " (items.len()) } @else { "Pick one or two more to compare" } }
                span style="display:inline-flex;align-items:center;gap:12px" {
                    button.btn.btn-sm type="button" data-do="share" { (icon(Icon::Share2, 12)) " Share" }
                    button.link-btn type="button" data-set="clear=" { "Clear" }
                }
            }
            div.table-shell {
                table.data-table.local-cmp-table style={ "--n:" (items.len()) } {
                    thead {
                        tr {
                            th scope="col" { span.sr-only { "Detail" } }
                            @for d in items {
                                th scope="col" {
                                    span.local-cmp-name {
                                        (local_mark(maker_mark(&d.h.maker), &d.h.maker, "sm"))
                                        a href={ "/local/hardware/" (d.h.id.0) } { (keep_units(&d.h.name)) }
                                        button.icon-btn.local-cmp-x
                                            type="button"
                                            data-set={ "cmp=" (d.h.id.0) }
                                            aria-label={ "Remove " (d.h.name.0) } {
                                            (icon(Icon::X, 13))
                                        }
                                    }
                                }
                            }
                        }
                    }
                    tbody {
                        (num_row(
                            "Usable memory",
                            &|d| html! {
                                @match d.usable {
                                    Some(u) => span.mono { "~" (gb(u)) " GB" },
                                    None => "Split across pools",
                                }
                            },
                            &|d| d.usable,
                            true,
                        ))
                        (text_row("Memory installed", &|d| html! {(pools(d.h))}))
                        (num_row(
                            "Memory speed",
                            &|d| html! {@match d.h.bandwidth_gbs {Some(b) => span.mono {(gb(b)) " GB/s"}, None => "—"}},
                            &|d| d.h.bandwidth_gbs,
                            true,
                        ))
                        (num_row("US price", &|d| offer_cell(&d.h.offer, false), &|d| d.h.offer.usd, false))
                        (num_row(
                            "Per usable GB",
                            &|d| html! {@match d.per_gb {Some(p) => span.mono {(usd(p.round()))}, None => "—"}},
                            &|d| d.per_gb,
                            false,
                        ))
                        (text_row("Power", &|d| html! {@match d.h.watts {Some(w) => {(gb(w.value)) " W"} None => "—"}}))
                        (text_row(
                            "Biggest model that fits",
                            &|d| html! {
                                @match &d.fit {
                                    Some(v) => {
                                        a.local-model-link href={ "/local/models/" (v.model.id.0) } { (v.model.name.0) }
                                    },
                                    None => "—",
                                }
                            },
                        ))
                        @if let Some(t) = target {
                            (text_row(
                                &say!("Runs ", t.name.0),
                                &|d| html! {
                                    @match &d.for_model {
                                        Some(v) => {
                                            span.local-fit-inline {
                                                (badge(v.fit))
                                                @if v.fit.passes() { (speed_tag(t, v, d.h.bandwidth_gbs)) }
                                            }
                                        },
                                        None => "—",
                                    }
                                },
                            ))
                        }
                    }
                }
            }
        }
        div.compare-dock.local-cmp-bar role="status" {
            (icon(Icon::Columns3, 14))
            span { (items.len()) " of " (MAX_CMP) " picked" }
            a.btn.btn-sm.dock-btn-primary href="#cmp-panel" { (if many {"See comparison"} else {"View"}) }
            button.link-btn type="button" data-set="clear=" { "Clear" }
        }
    }
}

/// Each kind of hardware, drawn, with its starting price and usable memory. Picking one filters the list below.
fn families(picked: Option<&str>) -> Html {
    html! {
        div.families role="group" aria-label="Kind of computer" {
            @for (id, name, holds) in FAMILIES {
                @let list: Vec<(f64, Option<f64>)> = HARDWARE
                    .iter()
                    .filter(|h| !h.split_pools && holds.contains(&shape(h)))
                    .filter_map(|h| Some((machine(h)?.usable(), h.offer.usd)))
                    .collect();
                @let from = list.iter().filter_map(|x| x.1).fold(f64::MAX, f64::min);
                @let (lo, hi) = (
                    list.iter().map(|x| x.0).fold(f64::MAX, f64::min),
                    list.iter().map(|x| x.0).fold(0.0, f64::max),
                );
                button
                    type="button"
                    aria-pressed=(if picked == Some(id) {"true"} else {"false"})
                    data-set={ "family=" (id) } {
                    (device_art(id, false))
                    strong { (name) }
                    span { "From " (usd(from.round())) }
                    small { (gb(lo)) "–" (gb(hi)) " GB usable" }
                }
            }
        }
    }
}

pub fn view(s: &Shop) -> Html {
    let target = s.model;
    let kind = s.family.and_then(|f| FAMILIES.iter().find(|x| x.0 == f)).map(|f| f.1);
    let holds = s.family.and_then(|f| FAMILIES.iter().find(|x| x.0 == f)).map(|f| f.2);
    let want = if s.gpu() { MachineKind::Gpu } else { MachineKind::System };
    let mut rows: Vec<Row> = HARDWARE
        .iter()
        .filter(|h| h.kind == want && holds.is_none_or(|l| l.contains(&shape(h))))
        .map(|h| describe(h, target))
        .filter(|r| s.max.is_none_or(|m| r.h.offer.usd.is_some_and(|p| p <= f64::from(m))))
        .filter(|r| target.is_none() || r.for_model.as_ref().is_some_and(runs_well))
        .collect();
    let key = |r: &Row| match s.sort {
        Sort::Mem => r.usable.map(|u| -u),
        Sort::Price => r.h.offer.usd,
        Sort::PerGb => r.per_gb,
    };
    rules::sort(&mut rows, |a, b| match (key(a), key(b)) {
        (None, None) => std::cmp::Ordering::Equal,
        (None, _) => std::cmp::Ordering::Greater,
        (_, None) => std::cmp::Ordering::Less,
        (Some(x), Some(y)) => x.total_cmp(&y),
    });
    let compared: Vec<Row> = s
        .cmp
        .iter()
        .filter_map(|id| HARDWARE.iter().find(|h| h.id == *id))
        .map(|h| describe(h, target))
        .collect();
    let carried = if s.carried.is_empty() {
        String::new()
    } else {
        say!("?", s.carried)
    };
    let mut options: Vec<&'static Fits> = FITS.iter().filter(|m| m.min_gb.is_some()).collect();
    rules::sort(&mut options, |a, b| rules::words::by_name(&a.name, &b.name));
    let pressed = |on: bool| if on { "true" } else { "false" };
    let noun = kind.map_or("systems".to_string(), |k| {
        let mut c = k.chars();
        c.next()
            .map_or(String::new(), |f| say!(f.to_ascii_lowercase().to_string(), c.as_str()))
    });
    html! {
        section.page-hero {
            div.container {
                h1.page-title { "Hardware for running AI locally" }
                p.page-lead {
                    "Memory decides which models fit. Pick a kind of computer to compare prices, or "
                    a.local-inline href={ "/local" (carried) } { "check the one you have" }
                    "."
                }
                (families(s.family))
            }
        }
        div.container {
            section #compare .hw-list aria-labelledby="h-compare" {
                div.section-head {
                    div {
                        h2 #h-compare { (kind.unwrap_or("Complete systems")) }
                        p {
                            @if !s.gpu() {
                                "These share one large pool of "
                                (term("unified-memory", "unified memory"))
                                "."
                            } @else {
                                "Add one to a desktop PC. The model has to fit in the card’s "
                                (term("vram", "VRAM"))
                                " to run at full speed."
                            }
                        }
                    }
                    @if s.family.is_some() {
                        button.link-btn type="button" data-set="families=" { "Show all complete systems" }
                    }
                }
                div.directory-controls.hw-controls {
                    select.select-pill data-set="model" aria-label="Must run" {
                        option value="" selected[target.is_none()] { "Runs any model" }
                        @for m in &options {
                            option value=(m.id.0) selected[target.is_some_and(|t| t.id == m.id)] { "Runs " (m.name.0) }
                        }
                    }
                    select.select-pill data-set="max" aria-label="Budget" {
                        option value="" selected[s.max.is_none()] { "Any price" }
                        @for b in BUDGETS {
                            option value=(b) selected[s.max == Some(b)] { "Up to " (usd(f64::from(b))) }
                        }
                    }
                    div.directory-order role="group" aria-label="Order" {
                        @for (k, so, label) in [
                            ("mem", Sort::Mem, "Most memory"),
                            ("price", Sort::Price, "Cheapest"),
                            ("perGB", Sort::PerGb, "Price per GB"),
                        ] {
                            button type="button" aria-pressed=(pressed(s.sort == so)) data-set={ "sort=" (k) } {
                                (label)
                            }
                        }
                    }
                }
                p.directory-note.local-count aria-live="polite" {
                    (rows.len())
                    " "
                    (noun)
                    @if let Some(t) = target {
                        " run "
                        (t.name.0)
                        " (3-bit or better, short chat). The dark mark is the least it needs, ~"
                        (gb(t.min_gb.unwrap_or(0.0)))
                        " GB"
                    }
                    @if let Some(m) = s.max { " up to " (usd(f64::from(m))) }
                    ". Tick up to three to compare them. Prices are before tax."
                }
                @if !compared.is_empty() { (compare_panel(&compared, target)) }
                @if rows.is_empty() {
                    div.local-empty {
                        p {
                            "Nothing here matches. "
                            (if target.is_some() && s.gpu() {
                                "Try complete systems: they have more memory than one graphics card."
                            } else {
                                "Try a higher budget or another model."
                            })
                        }
                        button.btn.btn-sm type="button" data-set="unfilter=" { "Clear filters" }
                    }
                } @else {
                    div.table-shell {
                        table.data-table.local-table.phone-rows.compact {
                            thead {
                                tr {
                                    th { (kind.unwrap_or("System")) }
                                    th.num { "US price" }
                                    th.num { "Usable memory" }
                                    th {
                                        @if let Some(t) = target {
                                            "Runs "
                                            (t.name.0)
                                        } @else {
                                            "Biggest model that fits"
                                        }
                                    }
                                    th class={ "num" @if s.sort != Sort::PerGb { " is-extra" } } {
                                        "Price per usable GB"
                                    }
                                    th.num.is-extra { "Memory speed" }
                                }
                            }
                            tbody {
                                @for (i, r) in rows.iter().enumerate() {
                                    tr hidden[i >= FIRST && !s.all] data-more[i >= FIRST] data-key=(r.h.id.0) {
                                        td {
                                            div.hw-row {
                                                (device_art(shape(r.h), true))
                                                div {
                                                    a.hw-name href={ "/local/hardware/" (r.h.id.0) } {
                                                        (keep_units(&r.h.name))
                                                    }
                                                    small {
                                                        (r.h.category.0)
                                                        ", "
                                                        (pools(r.h))
                                                        @if let Some(n) = r.h.offer.note { ". " (n.0) }
                                                    }
                                                }
                                                label.local-cmp-toggle {
                                                    input
                                                        type="checkbox"
                                                        checked[s.cmp.contains(&r.h.id.0)]
                                                        disabled[!s.cmp.contains(&r.h.id.0) && s.cmp.len() >= MAX_CMP]
                                                        data-set={ "cmp=" (r.h.id.0) };
                                                    span { "Compare" span.sr-only { " " (r.h.name.0) } }
                                                }
                                            }
                                        }
                                        td.num data-label="US price" { (offer_cell(&r.h.offer, false)) }
                                        td.num.mono data-label="Usable memory" {
                                            @match r.usable {
                                                Some(u) => {
                                                    span title=(machine(r.h).map_or(String::new(), |m| m.why())) {
                                                        "~"
                                                        (gb(u))
                                                        " GB"
                                                        (memory_track(u, target.and_then(|t| t.min_gb)))
                                                        small.local-sub {
                                                            @if r.sourced {
                                                                "maker’s figure"
                                                            } @else {
                                                                "of "
                                                                (gb(installed(r.h)))
                                                                " GB"
                                                            }
                                                        }
                                                    }
                                                },
                                                None => span title="Split across pools, so not one number" { "Split" },
                                            }
                                        }
                                        td
                                            data-label=(target
                                                .map_or("Biggest model".to_string(), |t| say!("Runs ", t.name.0))) {
                                            @if let (Some(t), Some(v)) = (target, &r.for_model) {
                                                span.local-fit-inline {
                                                    (badge(v.fit))
                                                    (speed_tag(t, v, r.h.bandwidth_gbs))
                                                }
                                            } @else if let Some(v) = &r.fit {
                                                a.local-model-link href={ "/local/models/" (v.model.id.0) } {
                                                    (v.model.name.0)
                                                }
                                            } @else {
                                                span.local-sub {
                                                    (if r.h.split_pools {"Depends on the setup"} else {"—"})
                                                }
                                            }
                                        }
                                        td
                                            class={ "num mono" @if s.sort != Sort::PerGb { " is-extra" } }
                                            data-label="Per usable GB" {
                                            @match r.per_gb { Some(p) => (usd(p.round())), None => "—" }
                                        }
                                        td.num.mono.is-extra data-label="Memory speed" {
                                            @match r.h.bandwidth_gbs { Some(b) => { (gb(b)) " GB/s" }, None => "—" }
                                        }
                                    }
                                }
                            }
                        }
                        @if rows.len() > FIRST && !s.all {
                            button.show-all type="button" data-set="all=" { "Show all " (rows.len()) }
                        }
                    }
                }
                p.directory-note {
                    "Usable memory: our estimate unless the maker states it (e.g. up to 96 GB of graphics memory on "
                    "128 GB Ryzen AI Max systems). “Converted” prices come from a Canadian listing at "
                    (rules::words::trim(CAD_PER_USD))
                    " C$ per US$ ("
                    a
                        href=(facts::local_source("boc-fx").map_or("", |s| s.url.0))
                        target="_blank"
                        rel="noopener noreferrer" {
                        "Bank of Canada"
                    }
                    ") when no US listing could be confirmed. Street prices change fast. "
                    a href="/methods#local-ai" { "How we estimate this" }
                    ". "
                    (checked_line())
                }
            }
        }
    }
}

pub fn page() -> Page {
    let mut names: Vec<&'static Hardware> = HARDWARE.iter().collect();
    rules::sort(&mut names, |a, b| rules::words::by_name(&a.name, &b.name));
    let body = html! {
        div data-tool="hardware" { (view(&Shop::read(""))) }
        div.container {
            div.fold-stack {
                (fold(
                    None,
                    None,
                    "What each size of Mac can run",
                    "From 8 GB to 512 GB, for a short chat",
                    html! {
                        p.local-hint {
                            "3-bit builds and up only. Installed memory isn’t all usable: macOS keeps about a quarter "
                            "by default."
                        }
                        ol.local-mem-ladder {
                            @for (size, usable, top) in memory_tiers() {
                                li {
                                    b.mono { (size) " GB" }
                                    small.mono { "~" (gb(usable)) " usable" }
                                    span {
                                        @if top.is_empty() {
                                            "Small models only"
                                        } @else {
                                            @for (i, m) in top.iter().enumerate() {
                                                span {
                                                    @if i > 0 { ", " }
                                                    a href={ "/local/models/" (m.id.0) } { (m.name.0) }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    },
                ))
                (fold(
                    None,
                    None,
                    "Find your exact computer or card",
                    &say!("All ", HARDWARE.len().to_string(), " we track, by name"),
                    html! {ul.hw-names {@for h in &names {li {a href={"/local/hardware/" (h.id.0)} {(h.name.0)}}}}},
                ))
            }
        }
    };
    Page {
        path: "/local/hardware".into(),
        title: "Hardware for running AI locally".into(),
        description: say!(
            HARDWARE.len().to_string(),
            " Macs, mini PCs, laptops and graphics cards for local AI, compared by usable memory, bandwidth and US \
                price, with the biggest model each runs."
        ),
        section: Section::Local,
        active: "",
        styles: &[
            "controls",
            "directory",
            "local",
            "local-tables",
            "hardware",
            "local-hardware",
            "memory",
            "device",
        ],
        terms: &["unified-memory", "vram"],
        tool: Some("hardware"),
        body,
    }
}
