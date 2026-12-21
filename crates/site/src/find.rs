//! The app finder: `/find`, and one page for each everyday task at `/for/…`.
use crate::{
    bits::{Tile, address, app_tile, encode, icon, settings},
    frame::{Page, Section},
    icon::Icon,
};
use facts::{Advice, Band, DATES, ToolPick, advice, plan_source, tool_pick};
use maud::{Html, html};
use rules::{
    apps::{ANY_BUDGET, Feature, Miss, Need, Picks, Row, TASKS, Task, USAGE, covers, pick, task},
    order,
    review::on_hold,
    say,
    words::{date, money},
};

pub const BUDGETS: [(u32, &str); 6] = [
    (0, "Free"),
    (15, "$15"),
    (20, "$20"),
    (30, "$30"),
    (100, "$100"),
    (200, "$200"),
];
pub const HIGHEST: u32 = 1000;

/// What the visitor has chosen. The address holds all of it except the parts marked "on screen only".
#[derive(Clone)]
pub struct Find {
    pub need: Need,
    /// Dollars a month, or no limit.
    pub budget: Option<u32>,
    /// Whether the visitor chose a budget. Until they do, every price counts and no budget is marked.
    pub chosen: bool,
    /// The side-by-side table of plans, rather than the finder.
    pub table: bool,
    /// The task this page is about, when it's one of the `/for/…` pages.
    pub page: Option<&'static Task>,
    /// Whether the address named a task.
    pub named: bool,
    /// On screen only: the custom budget box is open, the filters are open on a phone, and what the last change did.
    pub custom: bool,
    pub filters: bool,
    note: Option<String>,
    /// On screen only: the filters panel has just opened, so its close button takes focus, or just closed, so focus
    /// goes back.
    opened: bool,
    closed: bool,
    /// On screen only: the two apps a phone shows side by side in the plans table.
    pub pair: [usize; 2],
}

impl Find {
    pub fn read(path: &str, query: &str) -> Find {
        let page = path.strip_prefix("/for/").and_then(task);
        let set = settings(query);
        let get = |key: &str| set.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str());
        let budget = match get("budget") {
            Some("any") | None => None,
            Some(n) => n.parse().ok().filter(|n| *n <= HIGHEST),
        };
        let chosen = get("budget").is_some_and(|b| b == "any" || budget.is_some());
        let wanted: Vec<&str> = get("need").unwrap_or("").split(',').collect();
        let extra: Vec<Feature> = Feature::ALL.into_iter().filter(|f| wanted.contains(&f.key())).collect();
        let reports = get("reports")
            .and_then(|n| n.parse().ok())
            .filter(|n| *n > 0 && extra.contains(&Feature::Research));
        let need = Need {
            task: page.or(get("job").and_then(task)).unwrap_or(&TASKS[0]),
            usage: get("usage")
                .and_then(Band::from_word)
                .filter(|b| USAGE.contains(b))
                .unwrap_or(Band::Occasional),
            extra,
            reports,
        };
        Find {
            custom: budget.is_some_and(|b| !BUDGETS.iter().any(|(n, _)| *n == b)),
            need,
            budget,
            chosen,
            table: path == "/apps",
            page,
            named: page.is_some() || get("job").is_some(),
            filters: false,
            note: None,
            pair: [0, 1],
            opened: false,
            closed: false,
        }
    }
    fn limit(&self) -> f64 {
        self.budget.map_or(ANY_BUDGET, f64::from)
    }

    /// The settings as they appear in an address. Every link to an app carries them.
    pub fn query(&self, with_task: bool) -> String {
        let mut q = String::new();
        let mut add = |key: &str, value: &str| {
            if !q.is_empty() {
                q.push('&');
            }
            q += key;
            q.push('=');
            q += &encode(value);
        };
        if with_task {
            add("job", self.need.task.id);
        }
        if self.chosen {
            add("budget", &self.budget.map_or("any".into(), |b| b.to_string()));
        }
        if !self.need.extra.is_empty() {
            add(
                "need",
                &self.need.extra.iter().map(|f| f.key()).collect::<Vec<_>>().join(","),
            );
        }
        if self.need.usage != Band::Occasional {
            add("usage", self.need.usage.word());
        }
        if let Some(n) = self.need.reports {
            add("reports", &n.to_string());
        }
        q
    }
    /// The address of this screen.
    pub fn address(&self) -> String {
        match self.page {
            Some(t) => address(&["/for/", t.id].concat(), &self.query(false)),
            None => address(if self.table { "/apps" } else { "/find" }, &self.query(true)),
        }
    }

    /// One change from the visitor. True when it changed the answer, not only what's on screen.
    pub fn change(&mut self, key: &str, value: &str) -> bool {
        self.opened = false;
        self.closed = false;
        let before = self.clone();
        match key {
            "filters" => {
                self.closed = self.filters && value != "open";
                self.filters = value == "open";
                self.opened = self.filters;
                return false;
            }
            "pair0" | "pair1" => {
                let (at, to) = (usize::from(key == "pair1"), value.parse().unwrap_or(0));
                if self.pair[1 - at] == to {
                    self.pair[1 - at] = self.pair[at];
                }
                self.pair[at] = to;
                return false;
            }
            "custom" => {
                self.custom = true;
                self.filters |= value == "open";
                return false;
            }
            "job" => {
                if let Some(t) = task(value) {
                    self.need.task = t;
                    self.named = true;
                    if self.page.is_some() {
                        self.page = Some(t);
                    }
                }
            }
            "budget" => {
                self.budget = match value {
                    "any" => None,
                    n => match n.parse() {
                        Ok(n) if n <= HIGHEST => Some(n),
                        _ => return false,
                    },
                };
                self.chosen = true;
                if !self.custom || BUDGETS.iter().any(|(n, _)| Some(*n) == self.budget) || self.budget.is_none() {
                    self.custom = false;
                }
            }
            "typed" => match value.parse() {
                Ok(n) if n <= HIGHEST => {
                    self.budget = Some(n);
                    self.chosen = true;
                }
                _ => return false,
            },
            "usage" => self.need.usage = Band::from_word(value).unwrap_or(Band::Occasional),
            "need" => {
                if let Some(f) = Feature::from_key(value) {
                    match self.need.extra.iter().position(|x| *x == f) {
                        Some(at) => {
                            self.need.extra.remove(at);
                        }
                        None => self.need.extra.push(f),
                    }
                    self.need.extra = Feature::ALL
                        .into_iter()
                        .filter(|f| self.need.extra.contains(f))
                        .collect();
                }
            }
            "reports" => self.need.reports = value.parse().ok().filter(|n| *n > 0),
            "reset" => {
                let table = self.table;
                *self = Find::read("/find", "");
                self.table = table;
            }
            _ => return false,
        }
        if !self.need.extra.contains(&Feature::Research) {
            self.need.reports = None;
        }
        self.note = matches!(key, "need" | "budget" | "typed" | "usage")
            .then(|| self.narrowed(&before))
            .flatten();
        true
    }
    /// "3 of the 5 free plans still match with file uploads."
    fn narrowed(&self, before: &Find) -> Option<String> {
        let (was, now) = (
            pick(&before.need, before.limit()).fit,
            pick(&self.need, self.limit()).fit,
        );
        let same = |a: &Row, b: &Row| a.app.id == b.app.id && a.plan.name == b.plan.name;
        let gone = was.iter().filter(|a| !now.iter().any(|b| same(a, b))).count();
        if now.is_empty() || gone == 0 || now.len() + gone != was.len() || was.len() < 2 {
            return None;
        }
        let added = self.need.extra.iter().find(|f| !before.need.extra.contains(f));
        let with = match added {
            Some(f) => say!("with ", f.label().to_ascii_lowercase()),
            None if self.budget != before.budget => "within this budget".into(),
            None => "with these settings".into(),
        };
        Some(say!(
            now.len().to_string(),
            " of the ",
            was.len().to_string(),
            if self.budget == Some(0) { " free" } else { "" },
            " plans still match ",
            with,
            "."
        ))
    }
}

fn subject(required: &[Feature]) -> &'static str {
    [
        (Feature::Research, "research reports"),
        (Feature::Images, "image requests"),
        (Feature::Uploads, "files"),
        (Feature::Voice, "voice sessions"),
        (Feature::Search, "searches"),
    ]
    .into_iter()
    .find(|(f, _)| required.contains(f))
    .map_or("chats", |(_, word)| word)
}
fn sources(keys: facts::List<facts::Text>, size: u32) -> Html {
    html! {
        @for s in keys.into_iter().filter_map(|k| plan_source(k)) {
            a href=(s.url.0) target="_blank" rel="noreferrer" { (s.title.0) " " (icon(Icon::ExternalLink, size)) }
        }
    }
}

/// Everything below the header that changes with the visitor's choices.
pub fn view(s: &Find) -> Html {
    if s.table {
        return crate::plans::view(s);
    }
    let picks = pick(&s.need, s.limit());
    let guide = advice(s.need.task.id);
    let held = on_hold(
        [say!("guide/", s.need.task.id).as_str()]
            .into_iter()
            .chain(guide.sources.into_iter().map(|k| k.0)),
    );
    let short = s.need.task.short.to_ascii_lowercase();
    let usage = s.need.usage.word();
    let required = &picks.required;
    html! {
        section.page-hero.picker-head {
            div.container {
                h1.page-title { @if s.page.is_some() { "AI for " (short) } @else { "Find an app" } }
                p.page-lead {
                    @if let Some(why) = held {
                        (why)
                    } @else if s.need.usage != Band::Occasional || !s.need.extra.is_empty() {
                        "We checked "
                        (subject(required))
                        " for "
                        (usage)
                        " use. Each app shows the least expensive plan that meets your requirements."
                    } @else if s.named {
                        (guide.trial.0)
                    } @else {
                        "Pick a task and a budget to see what fits."
                    }
                }
            }
        }
        div.container.workbench-wrap.picker {
            (bar(s, required.len()))
            div
                class={ "criteria-rail-backdrop" @if s.filters { " is-open" } }
                data-set="filters="
                aria-hidden="true" {}
            div.split-workbench { (rail(s, &picks)) (results(s, &picks, guide, held)) }
        }
    }
}

/// The task and budget, kept in reach on phones.
fn bar(s: &Find, features: usize) -> Html {
    html! {
        div.mobile-sum-bar {
            label {
                "Task"
                select data-set="job" {
                    @for t in &TASKS { option value=(t.id) selected[t.id == s.need.task.id] { (t.short) } }
                }
            }
            label {
                "Monthly budget"
                select data-set="budget" {
                    @if let Some(b) = s.budget && !BUDGETS.iter().any(|(n, _)| *n == b) {
                        option value=(b) selected { (money(b.into())) }
                    }
                    @for (n, label) in BUDGETS { option value=(n) selected[s.budget == Some(n)] { (label) } }
                    option value="any" selected[s.budget.is_none()] { "Any" }
                    option value="custom" { "Custom…" }
                }
            }
            button.btn.btn-sm
                type="button"
                data-set="filters=open"
                aria-expanded=(s.filters)
                data-focus[s.closed]
                aria-label={ "Change filters, " (s.need.usage.word()) " use, " (features) " required features" } {
                (icon(Icon::SlidersHorizontal, 14))
                " Filters"
            }
        }
    }
}

fn rail(s: &Find, picks: &Picks) -> Html {
    let plans = |p: &Picks| p.fit.iter().map(|r| (r.app.id, r.plan.name)).collect::<Vec<_>>();
    let matters = s.need.usage != Band::Occasional
        || USAGE[1..].iter().any(|u| {
            plans(&pick(
                &Need {
                    usage: *u,
                    ..s.need.clone()
                },
                s.limit(),
            )) != plans(picks)
        });
    let choice = |key: &str, value: &str, label: &str, on: bool| {
        html! { button type="button" data-set={ (key) "=" (value) } aria-pressed=(on) { (label) } }
    };
    html! {
        aside
            #app-filters
            class={ "criteria-rail" @if s.filters { " is-mobile-open" } }
            aria-label="Your needs"
            role=[s.filters.then_some("dialog")]
            aria-modal=[s.filters.then_some("true")] {
            div.rail-mobile-head {
                strong { "Your needs" }
                button.icon-btn type="button" aria-label="Close filters" data-set="filters=" data-focus[s.opened] {
                    (icon(Icon::X, 16))
                }
            }
            // On a phone the bar above already sets the task and budget, so the panel leaves them out.
            div.in-bar role="group" aria-label="Task" {
                div.rail-label { "What do you want to do?" }
                div.pick-grid { @for t in &TASKS { (choice("job", t.id, t.short, t.id == s.need.task.id)) } }
            }
            div class=[(!s.custom).then_some("in-bar")] role="group" aria-label="Monthly budget" {
                div.rail-label { "Monthly budget" }
                div.pick-grid.prices.in-bar {
                    @for (n, label) in BUDGETS {
                        (choice("budget", &n.to_string(), label, s.chosen && !s.custom && s.budget == Some(n)))
                    }
                    (choice("budget", "any", "Any", s.chosen && !s.custom && s.budget.is_none()))
                    (choice("custom", "", "Custom", s.custom))
                }
                @if s.custom {
                    input.select-pill
                        type="number"
                        data-set="typed"
                        data-focus
                        aria-label="Custom monthly budget in USD"
                        placeholder="Up to $1,000"
                        min="0"
                        max=(HIGHEST)
                        value=[s.budget];
                }
            }
            @if matters {
                div role="group" aria-label="Usage" {
                    div.rail-label { "How often?" }
                    div.pick-grid.frequency {
                        @for u in USAGE { (choice("usage", u.word(), u.word(), u == s.need.usage)) }
                    }
                    p.pick-hint {
                        (match s.need.usage {
                            Band::Regular => "Repeated use throughout the week. Look for more than basic access.",
                            Band::Heavy => "Several sessions a day. Look for extensive usage or high limits.",
                            _ => "A few times a month. Limited access is OK.",
                        })
                        " For "
                        (subject(&picks.required))
                        ", compare relative access within each app. Actual limits vary."
                    }
                }
            }
            div role="group" aria-label="Required features" {
                div.rail-label { "Must have" }
                @for f in Feature::ALL {
                    @let fixed = s.need.task.needs.contains(&f);
                    label.pick-check {
                        input
                            type="checkbox"
                            data-set={ "need=" (f.key()) }
                            checked[picks.required.contains(&f)]
                            disabled[fixed];
                        (f.label())
                        @if fixed { small { "For this task" } }
                    }
                }
                @if picks.required.contains(&Feature::Research) {
                    label.report-field {
                        "Research reports per month"
                        input.select-pill
                            type="number"
                            data-set="reports"
                            min="1"
                            max="99999"
                            placeholder="Optional minimum"
                            value=[s.need.reports];
                    }
                }
            }
            div.rail-mobile-apply {
                button.btn.btn-primary type="button" data-set="filters=" data-goto="matches" {
                    "View results · "
                    (summary(picks))
                }
            }
        }
    }
}
fn summary(p: &Picks) -> String {
    match p.fit.len() {
        0 => "No confirmed match".into(),
        1 => "1 match".into(),
        n => say!(n.to_string(), " matches"),
    }
}

fn results(s: &Find, picks: &Picks, guide: &Advice, held: Option<&str>) -> Html {
    let required = &picks.required;
    let (tied, price) = (
        picks.cheapest().count(),
        picks.fit.first().map_or(0.0, |r| r.plan.price),
    );
    let start = if held.is_some() { None } else { picks.start() };
    let lead = start
        .as_ref()
        .and_then(|s| picks.fit.iter().find(|r| r.app.id == s.first[0].app.id));
    let others: Vec<&Row> = picks
        .fit
        .iter()
        .filter(|r| lead.is_none_or(|l| l.app.id != r.app.id))
        .collect();
    // Features that would narrow a tie, with how many of the tied plans have each.
    let first = if s.need.task.id == "search" {
        Feature::Research
    } else {
        Feature::Uploads
    };
    let mut more: Vec<(Feature, usize)> = if tied < 2 {
        vec![]
    } else {
        Feature::ALL
            .into_iter()
            .filter(|f| !required.contains(f))
            .map(|f| {
                let with: Vec<Feature> = required.iter().copied().chain([f]).collect();
                (
                    f,
                    picks
                        .cheapest()
                        .filter(|r| covers(&r.plan.allowance, &with, s.need.usage, s.need.reports))
                        .count(),
                )
            })
            .filter(|(_, n)| *n > 0 && *n < tied)
            .collect()
    };
    order(&mut more, |a, b| a.0 == first && b.0 != first);
    more.truncate(3);
    let chosen: Vec<Feature> = s
        .need
        .extra
        .iter()
        .copied()
        .filter(|f| !s.need.task.needs.contains(f))
        .collect();
    let next = picks
        .fit
        .is_empty()
        .then(|| {
            picks
                .close
                .iter()
                .find(|r| r.over && r.hold.is_none() && r.miss.is_none() && r.plan.price <= HIGHEST.into())
        })
        .flatten();
    let on_review = picks.close.iter().find_map(|r| r.hold);
    let quota = picks.close.iter().any(|r| r.miss == Some(Miss::QuotaUnknown));
    let title = match (picks.fit.first(), lead) {
        (None, _) => summary(picks),
        (_, Some(_)) if picks.fit.len() == 1 => "One app fits".into(),
        (_, Some(_)) => say!(picks.fit.len().to_string(), " apps fit"),
        (Some(r), _) if tied == 1 => say!(r.app.name.0, " · ", r.plan.name.0),
        _ if price == 0.0 => "Start with a free plan".into(),
        _ => say!(tied.to_string(), " plans cost ", money(price), " a month"),
    };
    let why = match (&s.note, &start) {
        (Some(note), _) => note.clone(),
        _ if picks.fit.is_empty() => {
            if next.is_some() {
                "The closest match costs more than your budget.".into()
            } else if let Some(r) = on_review {
                say!("A plan is under review. ", r)
            } else if quota {
                "We can’t confirm how many research reports these plans include each month.".into()
            } else {
                "No plan meets all of your requirements.".into()
            }
        }
        (_, Some(start)) if tied > 1 => start.why.clone(),
        _ if tied > 1 => say!(
            tied.to_string(),
            " plans tie at ",
            money(price),
            " a month. ",
            if more.is_empty() {
                "Compare their limits before you choose."
            } else {
                "Choose another feature to narrow the list."
            }
        ),
        _ => say!(
            "At ",
            money(price),
            " a month, this is the lowest price for ",
            s.need.usage.word(),
            " use",
            if required.is_empty() {
                "."
            } else {
                " with your selected features."
            }
        ),
    };
    let query = s.query(true);
    html! {
        section.pick-results aria-label="Suggested plans" {
            div.pick-top {
                div {
                    h2 #matches.display tabindex="-1" aria-live="polite" {
                        (title)
                        " "
                        span.sr-only { "for " (s.need.task.short.to_ascii_lowercase()) }
                    }
                    p aria-live="polite" { (why) }
                }
            }
            @if picks.fit.is_empty() { (recovery(s, next, on_review.is_some(), quota)) }
            @if let Some(r) = lead { (card(s, r, &query, required, price, true, held.is_some(), guide)) }
            @if held.is_none() {
                @if let Some(p) = guide.pick.and_then(|job| tool_pick(&job)) {
                    (suggest_tool(p, s.budget == Some(0)))
                } @else if !picks.fit.is_empty() {
                    p.task-limit { (guide.limit.0) }
                }
            }
            @if !chosen.is_empty() || !more.is_empty() {
                div.quick-needs role="group" aria-label="Refine suggested plans" {
                    span { (if more.is_empty() {"Also needs"} else {"Does it also need to do this?"}) }
                    @for f in &chosen {
                        button
                            type="button"
                            data-set={ "need=" (f.key()) }
                            aria-pressed="true"
                            aria-label={ "Remove " (name(*f)) } {
                            (name(*f))
                            " "
                            (icon(Icon::X, 14))
                        }
                    }
                    @for (f, n) in &more {
                        button
                            type="button"
                            data-set={ "need=" (f.key()) }
                            aria-pressed="false"
                            aria-label={
                                "Require "
                                (name(*f))
                                ", "
                                (n)
                                (if *n == 1 {" app"} else {" apps"})
                                " at "
                                (money(price))
                            } {
                            (name(*f))
                            " "
                            b { (n) (if *n == 1 {" app"} else {" apps"}) }
                        }
                    }
                }
            }
            @if lead.is_some() && !others.is_empty() {
                h3.pick-more {
                    @if others.len() == 1 { "One other app fits" } @else { (others.len()) " other apps fit" }
                }
            }
            @for r in others { (card(s, r, &query, required, price, false, held.is_some(), guide)) }
            @if !picks.close.is_empty() {
                div.pick-item {
                    h3.display { "Other options" }
                    @for r in &picks.close {
                        a.pick-other href={ "/apps/" (r.app.id.0) "?" (query) } {
                            strong { (r.app.name.0) }
                            span {
                                @if let Some(why) = r.hold {
                                    (why)
                                } @else if let Some(m) = &r.miss {
                                    (m.say())
                                } @else {
                                    (money(r.plan.price - s.limit()))
                                    " over budget"
                                }
                            }
                        }
                    }
                }
            }
            div.pick-foot {
                a.text-link href={ "/apps?" (query) } { "Compare plans side by side " (icon(Icon::ArrowRight, 14)) }
                a.text-link href="/methods" { "How we compare plans" }
                button.btn.btn-sm type="button" data-do="copy" data-copy={ "/find?" (query) } {
                    (icon(Icon::Share2, 14))
                    " Share"
                }
            }
            div.pick-evidence {
                "Checked "
                (date(&guide.updated))
                details {
                    summary { "Sources" }
                    @if held.is_none() { p { (guide.pay.0) } }
                    (sources(guide.sources, 12))
                }
            }
        }
    }
}
/// The tool and model to start with when the task needs more than chat.
fn suggest_tool(p: &ToolPick, free: bool) -> Html {
    html! {
        div.pick-item.tool-pick {
            span { "To change project files, use" }
            h3.display { (p.name.0) }
            p { (p.why.0) }
            @if let Some(also) = p.also { p.pick-next { (also.0) } }
            div.pick-foot {
                a.text-link href={ (crate::tools_page::PATH) "#" (p.tool.0) } {
                    "See the tool "
                    (icon(Icon::ArrowRight, 14))
                }
                a.text-link href={ "/models/" (p.model.0) } { "See the model " (icon(Icon::ArrowRight, 14)) }
                a.text-link href={ (crate::tools_page::PATH) @if free { "?budget=0" } } { "Compare coding tools" }
            }
        }
    }
}
/// Research is also a task, so its button says which research it means.
fn name(f: Feature) -> &'static str {
    if f == Feature::Research { f.label() } else { f.short() }
}

fn recovery(s: &Find, next: Option<&Row>, on_review: bool, quota: bool) -> Html {
    html! {
        div.pick-item.pick-recovery {
            strong {
                @if let Some(r) = next {
                    (r.app.name.0)
                    " · "
                    (r.plan.name.0)
                    " meets your needs at "
                    (money(r.plan.price))
                    "/mo."
                } @else {
                    (if on_review {
                        "Check the provider’s latest terms."
                    } else if quota {
                        "Monthly report limits are unclear."
                    } else {
                        "Check which limit ruled out each plan."
                    })
                }
            }
            p {
                @if let Some(r) = next {
                    "That’s "
                    (money(r.plan.price - s.limit()))
                    " above your monthly budget."
                } @else {
                    (if on_review {
                        "We’ll leave this plan out until its terms are verified."
                    } else if quota {
                        "Providers often use shared limits. We can’t confirm a specific report count."
                    } else {
                        "You can change your budget or remove a feature."
                    })
                }
            }
            @if let Some(r) = next {
                @let cap = r.plan.price.ceil() as u32;
                button.btn.btn-sm type="button" data-set={ "typed=" (cap) } { "Show plans up to " (money(cap.into())) }
            } @else if s.need.reports.is_some() {
                button.btn.btn-sm type="button" data-set="reports=" { "Remove minimum" }
            } @else {
                button.btn.btn-sm type="button" data-set="reset=" { "Reset filters" }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn card(
    s: &Find,
    r: &Row,
    query: &str,
    required: &[Feature],
    lowest: f64,
    lead: bool,
    held: bool,
    guide: &Advice,
) -> Html {
    let to = say!("/apps/", r.app.id.0, "?", query);
    let (name, usage) = (r.app.name.0, s.need.usage.word());
    let affordable = r.upgrade.filter(|u| u.price <= s.limit());
    html! {
        article
            class={ "pick-item" @if r.plan.price == lowest { " lowest" } }
            data-key=(r.app.id.0)
            data-recommended=[lead.then_some("true")] {
            div.pick-row {
                (app_tile(&r.app.id, if lead {Tile::Large} else {Tile::Medium}))
                div {
                    @if lead { span { "For " (s.need.task.short.to_ascii_lowercase()) ", start with" } }
                    h3.display { a href=(to) { (name) } }
                    @if !(lead && r.plan.price == 0.0) { span { (r.plan.name.0) } }
                }
                div.pick-cost { strong.mono { (money(r.plan.price)) } "/mo" }
            }
            p { (r.plan.allowance.limit.0) }
            @if !required.is_empty() {
                div.pick-tags { @for f in required { span { (icon(Icon::Check, 14)) (f.label()) } } }
            }
            @if let Some(u) = affordable {
                p.pick-next {
                    strong { "If you need more: " (u.name.0) ", " (money(u.price)) "/mo." }
                    " "
                    (u.allowance.limit.0)
                }
            }
            div.pick-actions {
                a class=(if lead {"btn btn-primary"} else {"text-link"}) href=(to) {
                    (if lead {"See what’s included"} else {"View plans"})
                    " "
                    (icon(Icon::ArrowRight, 15))
                }
                details {
                    summary { "Why this plan?" }
                    div {
                        p {
                            @if r.plan.price == 0.0 {
                                (name)
                                " Free covers the features you chose for "
                                (usage)
                                " use."
                            } @else {
                                "This is the lowest-priced "
                                (name)
                                " plan that covers your needs for "
                                (usage)
                                " use."
                            }
                        }
                        @if !held { p { (guide.trial.0) } }
                        @if let Some((p, why)) = &r.cheaper {
                            p { (p.name.0) " · " @if let Some(m) = why { (m.say()) } ". " (p.allowance.limit.0) }
                        }
                        @if let Some(u) = r.upgrade.filter(|u| u.price > s.limit()) {
                            p { strong { (u.name.0) " · " (money(u.price)) "/mo." } " " (u.allowance.limit.0) }
                        }
                        p {
                            "Usage last updated "
                            (date(&DATES.plan_limits))
                            " · "
                            (sources(r.plan.allowance.sources, 11))
                        }
                    }
                }
            }
        }
    }
}

/// `/find` and the `/for/…` pages, as they are before anyone chooses anything.
pub fn page(about: Option<&'static Task>) -> Page {
    let path = about.map_or("/find".into(), |t| ["/for/", t.id].concat());
    // Short enough that the whole sentence fits in a search result.
    let all = facts::PLANS.iter().map(|a| a.name.0).collect::<Vec<_>>();
    let names = say!(all[..3].join(", "), " and ", (all.len() - 3).to_string(), " more apps");
    let (title, description) = match about {
        Some(t) => (
            ["AI plans for ", &t.short.to_ascii_lowercase()].concat(),
            [
                "Find the cheapest eligible plan per app for ",
                &t.phrase.to_ascii_lowercase(),
                ", including free options. Compare ",
                &names,
                ". Checked ",
                &rules::words::month(&DATES.updated),
                ".",
            ]
            .concat(),
        ),
        None => (
            "Compare free and paid AI subscriptions".into(),
            [
                "Match your task, budget and usage to the lowest priced plan that fits. Compare ",
                &names,
                ".",
            ]
            .concat(),
        ),
    };
    Page {
        body: html! { div data-tool="find" { (view(&Find::read(&path, ""))) } },
        path,
        terms: &[],
        title,
        description,
        section: Section::Apps,
        active: "/find",
        styles: &["picker"],
        tool: Some("find"),
    }
}

/// "`ChatGPT`, Claude, Gemini, Grok, Microsoft Copilot, Meta AI and Perplexity"
pub fn app_names() -> String {
    let names = facts::PLANS.iter().map(|a| a.name.0).collect::<Vec<_>>();
    [&names[..names.len() - 1].join(", "), " and ", names[names.len() - 1]].concat()
}
