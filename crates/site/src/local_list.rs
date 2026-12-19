//! Every open model you can run yourself (`/local/models`), with the least memory each needs.
use crate::{
    bits::{address, encode, icon, settings, term},
    frame::{Page, Section},
    icon::Icon,
    local::Local,
    local_answers::memory_hold,
    local_kit::{checked_line, local_mark, memory_track},
    local_model::TASKS,
    marks::lab_mark,
};
use facts::{DATES, LOCAL_MODELS, LocalModel, LocalTask, Runtime, Size};
use maud::{Html, html};
use rules::{
    local::{AGENT_LENGTH, Want, gb, judge, length, runtime_name},
    say,
};

const FITS: [u32; 8] = [8, 16, 24, 32, 64, 128, 256, 512];
const APPS: [Runtime; 4] = [Runtime::Ollama, Runtime::LmStudio, Runtime::LlamaCpp, Runtime::Vllm];
#[derive(Clone, Copy, PartialEq)]
pub enum Sort {
    Name,
    Size,
    Min,
    Ctx,
    Score,
}

#[derive(Clone)]
pub struct List {
    pub q: String,
    pub task: Option<LocalTask>,
    pub fit: Option<u32>,
    pub open: bool,
    pub rt: Option<Runtime>,
    pub mine: bool,
    /// The visitor's own computer, when they have one. From the address only when it came with it.
    computer: Option<Local>,
    shared: bool,
    pub sort: Sort,
    pub ascending: bool,
    filters: bool,
    full: bool,
}
impl List {
    pub fn read(query: &str) -> List {
        let set = settings(query);
        let get = |k: &str| set.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str());
        let has_pc = get("pc").is_some() || get("hw").is_some();
        let mut l = List {
            q: get("q").unwrap_or("").into(),
            task: get("task").and_then(LocalTask::from_word),
            fit: get("fit").and_then(|f| f.parse().ok()).filter(|f| FITS.contains(f)),
            open: get("lic") == Some("open"),
            rt: get("rt").and_then(Runtime::from_word).filter(|r| APPS.contains(r)),
            mine: get("mine") == Some("1"),
            computer: has_pc.then(|| Local::read(query)),
            shared: has_pc && get("from") != Some("saved"),
            sort: Sort::Min,
            ascending: true,
            filters: false,
            full: false,
        };
        l.filters = l.active() > 0;
        l
    }
    fn active(&self) -> usize {
        [
            self.task.is_some(),
            self.open,
            self.rt.is_some(),
            self.mine && self.computer.is_some(),
        ]
        .iter()
        .filter(|x| **x)
        .count()
    }
    pub fn query(&self) -> String {
        let mut q: Vec<String> = vec![];
        if let Some(c) = self.computer.as_ref().filter(|_| self.shared) {
            q.extend(
                c.query()
                    .split('&')
                    .filter(|p| !p.starts_with("task=") && !p.starts_with("rt="))
                    .map(String::from),
            );
        }
        if !self.q.is_empty() {
            q.push(say!("q=", encode(&self.q)));
        }
        if let Some(t) = self.task {
            q.push(say!("task=", t.word()));
        }
        if let Some(f) = self.fit {
            q.push(say!("fit=", f.to_string()));
        }
        if self.open {
            q.push("lic=open".into());
        }
        if let Some(r) = self.rt {
            q.push(say!("rt=", r.word()));
        }
        if self.mine {
            q.push("mine=1".into());
        }
        q.join("&")
    }
    pub fn address(&self) -> String {
        address("/local/models", &self.query())
    }
    pub fn change(&mut self, k: &str, v: &str) -> bool {
        match k {
            "q" => self.q = v.into(),
            "task" => self.task = LocalTask::from_word(v),
            "fit" => self.fit = v.parse().ok().filter(|f| FITS.contains(f)),
            "lic" => self.open = !self.open,
            "rt" => self.rt = Runtime::from_word(v).filter(|r| APPS.contains(r)),
            "mine" => self.mine = !self.mine,
            "sort" => {
                let s = match v {
                    "name" => Sort::Name,
                    "size" => Sort::Size,
                    "ctx" => Sort::Ctx,
                    "aa" => Sort::Score,
                    _ => Sort::Min,
                };
                if self.sort == s {
                    self.ascending = !self.ascending;
                } else {
                    self.sort = s;
                    self.ascending = matches!(s, Sort::Name | Sort::Min);
                }
            }
            "order" => {
                self.sort = if v == "aa" { Sort::Score } else { Sort::Min };
                self.ascending = v != "aa";
            }
            "filters" => {
                self.filters = !self.filters;
                return false;
            }
            "full" => {
                self.full = !self.full;
                return false;
            }
            "reset" => {
                let (c, s) = (self.computer.clone(), self.shared);
                *self = List {
                    computer: c,
                    shared: s,
                    filters: self.filters,
                    ..List::read("")
                }
            }
            _ => return false,
        }
        true
    }
    fn context(&self) -> u32 {
        let base = self.computer.as_ref().map_or(8192, |c| c.asked().ctx);
        if self.task == Some(LocalTask::Agents) {
            base.max(AGENT_LENGTH)
        } else {
            base
        }
    }
    fn rows(&self) -> Vec<&'static LocalModel> {
        let needle = crate::directory::words(&self.q);
        let mine: Option<Vec<&str>> = self.computer.as_ref().filter(|_| self.mine).map(|c| {
            let want = Want {
                task: self.task.unwrap_or(LocalTask::Chat),
                ctx: self.context(),
                runtime: self.rt,
            };
            facts::FITS
                .iter()
                .filter(|f| judge(f, &c.machine(), &want).fit.passes())
                .map(|f| f.id.0)
                .collect()
        });
        let mut list: Vec<&'static LocalModel> = LOCAL_MODELS
            .iter()
            .filter(|m| {
                let hay = crate::directory::words(&say!(
                    m.name.0,
                    " ",
                    m.lab.0,
                    " ",
                    m.good_for.0,
                    " ",
                    m.arch.0,
                    " ",
                    m.license.0
                ));
                needle.split(' ').all(|t| hay.contains(t))
                    && self.task.is_none_or(|t| {
                        m.tasks.contains(&t) && (t != LocalTask::Vision || m.inputs.contains(&facts::Input::Image))
                    })
                    && self
                        .fit
                        .is_none_or(|f| !memory_hold(&m.id) && m.min_gb.is_some_and(|g| g <= f64::from(f)))
                    && (!self.open || m.license.starts_with("Apache") || m.license.starts_with("MIT"))
                    && self.rt.is_none_or(|r| m.builds.iter().any(|b| b.runtimes.contains(&r)))
                    && mine.as_ref().is_none_or(|ids| ids.contains(&m.id.0))
            })
            .collect();
        let value = |m: &LocalModel| match self.sort {
            Sort::Size => m.total_b,
            Sort::Min => {
                if memory_hold(&m.id) {
                    None
                } else {
                    m.min_gb
                }
            }
            Sort::Ctx => Some(f64::from(m.ctx)),
            Sort::Score => m.aa.map(|a| a.score),
            Sort::Name => None,
        };
        rules::sort(&mut list, |a, b| {
            if self.sort == Sort::Name {
                let o = rules::words::by_name(&a.name, &b.name);
                return if self.ascending { o } else { o.reverse() };
            }
            match (value(a), value(b)) {
                (None, None) => std::cmp::Ordering::Equal,
                (None, _) => std::cmp::Ordering::Greater,
                (_, None) => std::cmp::Ordering::Less,
                (Some(x), Some(y)) => {
                    if self.ascending {
                        x.total_cmp(&y)
                    } else {
                        y.total_cmp(&x)
                    }
                }
            }
        });
        list
    }
    /// The visible rows as CSV.
    pub fn csv(&self) -> String {
        let cell = |v: String| {
            if v.contains([',', '"', '\n']) {
                say!("\"", v.replace('"', "\"\""), "\"")
            } else {
                v
            }
        };
        let n = |v: Option<f64>| v.map_or(String::new(), rules::words::trim);
        std::iter::once(
            "Model,Lab,Smallest build (GB),Total B,Active B,Context,Licence,Intelligence Index,Use".to_string(),
        )
        .chain(self.rows().into_iter().map(|m| {
            [
                m.name.0.into(),
                m.lab.0.into(),
                if memory_hold(&m.id) { String::new() } else { n(m.min_gb) },
                n(m.total_b),
                n(m.active_b),
                m.ctx.to_string(),
                m.license.0.into(),
                n(m.aa.map(|a| a.score)),
                m.good_for.0.into(),
            ]
            .into_iter()
            .map(cell)
            .collect::<Vec<_>>()
            .join(",")
        }))
        .collect::<Vec<_>>()
        .join("\n")
    }
}

fn params(m: &LocalModel) -> String {
    match (m.total_b, m.active_b) {
        (None, _) => "—".into(),
        (Some(t), Some(a)) if a != t => say!(gb(t), "B · ", gb(a), "B active"),
        (Some(t), _) => say!(gb(t), "B"),
    }
}

pub fn view(l: &List) -> Html {
    let rows = l.rows();
    let pressed = |on: bool| if on { "true" } else { "false" };
    let th = |key: &str, s: Sort, label: Html, num: bool| {
        html! {
            th
                class=[num.then_some("num")]
                aria-sort=[(l.sort == s).then_some(if l.ascending {"ascending"} else {"descending"})] {
                button type="button" data-set={ "sort=" (key) } {
                    span { (label) }
                    @if l.sort == s { (icon(if l.ascending {Icon::ArrowUp} else {Icon::ArrowDown}, 12)) }
                }
            }
        }
    };
    html! {
        section.page-hero {
            div.container {
                h1.page-title { (LOCAL_MODELS.len()) " open models you can run yourself" }
                p.page-lead {
                    "Each shows the least memory it needs. Open one to see its downloads, or "
                    a.local-inline href="/local" { "check what fits your computer" }
                    "."
                }
            }
        }
        div.container {
            div class={ "directory-controls" @if l.full { " full-table" } } {
                label.input-box {
                    (icon(Icon::Search, 18))
                    input
                        type="search"
                        value=(l.q)
                        data-set="q"
                        placeholder="Search name, lab or use"
                        aria-label="Search local models";
                }
                select.select-pill data-set="fit" aria-label="Runs in this much memory" {
                    option value="" selected[l.fit.is_none()] { "Any memory" }
                    @for f in FITS { option value=(f) selected[l.fit == Some(f)] { "Runs in " (f) " GB or less" } }
                }
                div.directory-order role="group" aria-label="Order" {
                    button
                        type="button"
                        aria-pressed=(pressed(l.sort == Sort::Min && l.ascending))
                        data-set="order=min" {
                        "Smallest first"
                    }
                    button
                        type="button"
                        aria-pressed=(pressed(l.sort == Sort::Score && !l.ascending))
                        data-set="order=aa" {
                        "Smartest first"
                    }
                }
                button.btn.filter-btn
                    type="button"
                    aria-expanded=(pressed(l.filters))
                    aria-label="Filters"
                    data-set="filters=" {
                    (icon(Icon::SlidersHorizontal, 17))
                    " "
                    span { "Filters" }
                    @if l.active() > 0 { b { (l.active()) } }
                }
            }
            div.directory-filters hidden[!l.filters] {
                div.filter-group.is-wide role="group" aria-label="Use" {
                    span { "Use it for" }
                    button.chip type="button" aria-pressed=(pressed(l.task.is_none())) data-set="task=" { "All uses" }
                    @for (t, label) in TASKS {
                        button.chip
                            type="button"
                            aria-pressed=(pressed(l.task == Some(t)))
                            data-set={ "task=" (t.word()) } {
                            (label)
                        }
                    }
                }
                label.filter-group {
                    span { "Works with" }
                    select.select-pill data-set="rt" aria-label="App or engine" {
                        option value="" selected[l.rt.is_none()] { "Any app" }
                        @for r in APPS { option value=(r.word()) selected[l.rt == Some(r)] { (runtime_name(r)) } }
                    }
                }
                div.filter-group role="group" aria-label="Only show" {
                    span { "Only show" }
                    button.chip type="button" aria-pressed=(pressed(l.open)) data-set="lic=" { "Apache or MIT licence" }
                    @if let Some(c) = &l.computer {
                        button.chip
                            type="button"
                            aria-pressed=(pressed(l.mine))
                            data-set="mine="
                            title={ "Check fit for: " (c.words()) } {
                            (icon(Icon::MonitorCheck, 15))
                            " Fits my computer"
                        }
                    }
                }
                div.filter-group.is-wide {
                    button.btn.btn-sm.phone-control type="button" data-set="full=" {
                        (if l.full {"Compact"} else {"Full table"})
                    }
                    button.btn.btn-sm type="button" data-do="share" { (icon(Icon::Share2, 14)) " Share view" }
                    button.btn.btn-sm type="button" data-do="export" data-kind="csv" {
                        (icon(Icon::Copy, 14))
                        " Copy CSV"
                    }
                    button.btn.btn-sm
                        type="button"
                        data-do="export"
                        data-kind="csv-file"
                        data-file="ai-toolbelt-local-models.csv" {
                        (icon(Icon::Download, 14))
                        " CSV"
                    }
                    button.btn.btn-ghost.btn-sm type="button" data-set="reset=" { (icon(Icon::RotateCcw, 14)) " Reset" }
                }
            }
            p.directory-note aria-live="polite" {
                "Showing "
                (rows.len())
                " of "
                (LOCAL_MODELS.len())
                " models"
                @if let Some(c) = l.computer.as_ref().filter(|_| l.mine) {
                    " that fit your "
                    (c.words())
                    " at "
                    (length(l.context()))
                }
            }
            @if rows.is_empty() {
                div.directory-none {
                    p { "No models match those filters." }
                    button.btn.btn-primary type="button" data-set="reset=" { "Clear filters" }
                }
            } @else {
                div.table-shell {
                    table class={ "data-table local-table" @if !l.full { " compact" } } {
                        thead {
                            tr {
                                (th("name", Sort::Name, html! {"Model"}, false))
                                (th("min", Sort::Min, html! {"Memory needed"}, true))
                                (th("size", Sort::Size, html! {"Size"}, true))
                                (th("ctx", Sort::Ctx, html! {"Context"}, true))
                                th { "Licence" }
                                (th("aa", Sort::Score, html! {"Score"}, true))
                            }
                        }
                        tbody {
                            @for m in &rows {
                                tr data-key=(m.id.0) {
                                    td {
                                        div.directory-name {
                                            (local_mark(lab_mark(&m.lab), &m.lab, "sm"))
                                            div {
                                                a href={ "/local/models/" (m.id.0) } { (m.name.0) }
                                                @if let Some(s) = m.status {
                                                    span.pill.pill-emerald {
                                                        (if s == facts::Freshness::New {"New"} else {"Preview"})
                                                    }
                                                }
                                                small { (m.good_for.0) }
                                            }
                                        }
                                    }
                                    td.num.mono {
                                        @if memory_hold(&m.id) {
                                            "Under review"
                                        } @else if let Some(g) = m.min_gb {
                                            "~"
                                            (gb(g))
                                            " GB"
                                            (memory_track(g, None))
                                        } @else if !m.builds.is_empty() {
                                            "Special setup"
                                        } @else if m.size == Size::Server {
                                            "Needs a server"
                                        } @else {
                                            "Not traced"
                                        }
                                    }
                                    td.num.mono { (params(m)) }
                                    td.num.mono { (length(m.ctx)) }
                                    td.local-lic { (m.license.0) }
                                    td.num.mono
                                        title=(m.aa.map_or_else(
                                            || "Not scored".to_string(),
                                            |a| {
                                                say!(
                                                    "Artificial Analysis ",
                                                    a.version.unwrap_or(DATES.score_version).0,
                                                    a.effort
                                                        .map_or(String::new(), |e| say!(", ", e.0, " effort")),
                                                    if a.status == facts::Status::Snapshot {
                                                        ", dated snapshot"
                                                    } else {
                                                        ""
                                                    }
                                                )
                                            },
                                        )) {
                                        @match m.aa { Some(a) => (gb(a.score)), None => "—" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            p.directory-note {
                "Memory needed is the smallest download we traced plus 10%, for a short chat. Size is total "
                "parameters, then the "
                (term("active-parameters", "active"))
                " ones. Scores are Artificial Analysis’s "
                (term("intelligence-index", "Intelligence Index"))
                " "
                (DATES.score_version.0)
                ", or an older version where a model hasn’t been rescored (its own page says which), "
                "measured through each lab’s API, not on these downloads. "
                (checked_line())
            }
        }
    }
}

pub fn page() -> Page {
    Page {
        path: "/local/models".into(),
        title: say!(LOCAL_MODELS.len().to_string(), " open AI models you can run locally"),
        description:
            "Every open-weight model in AI Toolbelt’s local catalog with the memory it needs, its licence and context, \
                from 4B models for 8 GB laptops to 512 GB machines."
                .into(),
        section: Section::Local,
        active: "",
        styles: &["controls", "memory", "directory", "local", "local-tables"],
        terms: &["active-parameters", "intelligence-index"],
        tool: Some("openmodels"),
        body: html! { div data-tool="openmodels" data-saved="local" { (view(&List::read(""))) } },
    }
}
