//! Every plan side by side (`/apps`), and the plan card that app pages share.
use crate::{
    bits::{Tile, app_tile, disputed, fold_with, icon, raw},
    find::{BUDGETS, Find, HIGHEST},
    frame::{Page, Section},
    icon::Icon,
};
use facts::{APPS, App, Band, Features, PLANS, Plans};

use maud::{Html, html};
use rules::{
    apps::{ANY_BUDGET, Feature, pick},
    review::on_hold,
    say,
    words::money,
};

/// What an app says it offers, before any plan is chosen.
pub fn offers(f: &Features, feature: Feature) -> Option<bool> {
    match feature {
        Feature::Search => f.web_search,
        Feature::Uploads => f.file_uploads,
        Feature::Images => f.image_generation,
        Feature::Voice => f.voice,
        Feature::Research => f.deep_research,
        Feature::Memory => f.memory,
    }
}
pub fn plan_hold(app: &str, plan: &str) -> Option<&'static str> {
    let key = say!("plan/", app, "/", plan);
    let sources = PLANS
        .iter()
        .find(|a| a.id == *app)
        .and_then(|a| a.plans.iter().find(|p| p.name == *plan))
        .map_or(&[][..], |p| p.allowance.sources.0);
    on_hold(std::iter::once(key.as_str()).chain(sources.iter().map(|k| k.0)))
}
/// Paid plans from cheapest to dearest.
pub fn paid(a: &Plans) -> Vec<&'static facts::Plan> {
    let mut all: Vec<_> = a.plans.0.iter().filter(|p| p.price > 0.0).collect();
    rules::sort(&mut all, |x, y| x.price.total_cmp(&y.price));
    all
}
/// "Free, then $8 to $500"
pub fn range(a: &Plans) -> String {
    let p = paid(a);
    let (low, high) = (p.first().map_or(0.0, |p| p.price), p.last().map_or(0.0, |p| p.price));
    say!(
        if a.plans.iter().any(|p| p.price == 0.0) {
            "Free, then "
        } else {
            ""
        },
        money(low),
        " to ",
        money(high)
    )
}
fn phrase(s: &Find) -> String {
    match s.budget {
        None => "any budget".into(),
        Some(0) => "free plans".into(),
        Some(n) => say!("up to ", money(n.into()), " a month"),
    }
}
fn label(s: &Find) -> String {
    match s.budget {
        None => "any price".into(),
        Some(0) => "no cost".into(),
        Some(n) => say!("up to ", money(n.into())),
    }
}
fn band_word(b: Band) -> &'static str {
    match b {
        Band::None => "None",
        Band::Occasional => "Occasional",
        Band::Regular => "Regular",
        Band::Heavy => "Heavy",
    }
}

/// The part of `/apps` that changes with the budget and needs.
pub fn view(s: &Find) -> Html {
    let picks = pick(
        &s.need,
        if s.chosen {
            s.budget.map_or(ANY_BUDGET, f64::from)
        } else {
            ANY_BUDGET
        },
    );
    let fit = |id: &str| {
        if s.chosen {
            picks.fit.iter().find(|r| r.app.id == *id)
        } else {
            None
        }
    };
    let out = |id: &str| picks.close.iter().find(|r| r.app.id == *id);
    let why_out = |id: &str| match out(id) {
        Some(r) if r.hold.is_some() => "Under review".to_string(),
        Some(r) => r
            .miss
            .as_ref()
            .map_or_else(|| "Over budget".into(), rules::apps::Miss::say),
        None => "No verified fit".into(),
    };
    let query = s.query(true);
    let side = |i: usize| if s.pair.contains(&i) { "" } else { "is-off" };
    html! {
        section.page-hero {
            div.container {
                h1.page-title { "All plans, side by side" }
                p.page-lead {
                    "Set a monthly budget to see the cheapest plan that covers what you need from each app. "
                    a.text-link href={ "/find?" (query) } { "Edit needs" }
                }
                div.budget-row role="group" aria-label="Monthly budget" {
                    @for (n, name) in BUDGETS {
                        button
                            type="button"
                            data-set={ "budget=" (n) }
                            aria-pressed=(s.chosen && !s.custom && s.budget == Some(n)) {
                            (name)
                        }
                    }
                    button type="button" data-set="budget=any" aria-pressed=(s.chosen && s.budget.is_none()) { "Any" }
                    label class=[s.custom.then_some("is-on")] {
                        "$"
                        input
                            type="number"
                            min="1"
                            max=(HIGHEST)
                            step="1"
                            placeholder="Other"
                            data-set="typed"
                            aria-label="Custom monthly budget in USD"
                            value=[s.budget.filter(|_| s.custom)];
                    }
                }
                div.app-row {
                    @for a in PLANS.iter() {
                        @let f = fit(&a.id);
                        a
                            class=[(s.chosen && f.is_none()).then_some("is-out")]
                            href={ "/apps/" (a.id.0) "?" (query) }
                            data-key=(a.id.0) {
                            (app_tile(&a.id, Tile::Large))
                            strong { (a.name.0.trim_start_matches("Microsoft ")) }
                            @if !s.chosen {
                                span { (range(a)) }
                            } @else if let Some(r) = f {
                                span { (r.plan.name.0) }
                                b { (money(r.plan.price)) }
                            } @else {
                                span { (why_out(&a.id)) }
                            }
                        }
                    }
                }
            }
        }
        section.container {
            div.section-head {
                div {
                    h2 { "What each plan covers" }
                    p {
                        @if s.chosen {
                            "For "
                            (phrase(s))
                            ". "
                        } @else {
                            "Pick a budget to see the plan that fits from each app. "
                        }
                        "Occasional, regular and heavy compare plans within one app, not between apps."
                    }
                }
            }
            div.pair-picker role="group" aria-label="Apps to compare" {
                @for (at, which) in s.pair.iter().enumerate() {
                    select.select-pill
                        aria-label=(if at == 0 {"First app"} else {"Second app"})
                        data-set={ "pair" (at) } {
                        @for (i, a) in APPS.iter().enumerate() { option value=(i) selected[i == *which] { (a.name.0) } }
                    }
                }
            }
            div.table-shell.plans-table {
                table.data-table {
                    thead {
                        tr {
                            th { "Plan details" }
                            @for (i, a) in PLANS.iter().enumerate() {
                                th class=(side(i)) {
                                    a href={ "/apps/" (a.id.0) "?" (query) } {
                                        (app_tile(&a.id, Tile::Small))
                                        strong.display { (a.name.0) }
                                        span { (range(a)) }
                                        @if let Some(b) = a.bundle { span { "Part of " (b.0) } }
                                    }
                                }
                            }
                        }
                    }
                    tbody {
                        @if s.chosen {
                            tr.plans-fit {
                                td { "Plan at " (label(s)) }
                                @for (i, a) in PLANS.iter().enumerate() {
                                    td class=(side(i)) {
                                        @if let Some(r) = fit(&a.id) {
                                            strong { (r.plan.name.0) }
                                            b { (money(r.plan.price)) }
                                            i
                                                data-fit={ (a.id.0) "/" (r.plan.name.0) }
                                                data-fit-label={ "Fits " (label(s)) }
                                                hidden {}
                                        } @else {
                                            span { (why_out(&a.id)) }
                                        }
                                    }
                                }
                            }
                        }
                        tr.plans-section {
                            td { "What the plan covers" }
                            @for (i, _) in PLANS.iter().enumerate() { td class=(side(i)) aria-hidden="true" {} }
                        }
                        @for f in Feature::ALL {
                            tr {
                                td { (f.label()) }
                                @for (i, a) in PLANS.iter().enumerate() {
                                    @let band = fit(&a.id).map(|r| f.access(&r.plan.allowance.access));
                                    @if s.chosen && band.is_none() {
                                        td class=(side(i)) aria-label="No matching plan" { "—" }
                                    } @else {
                                        td class=(side(i)) {
                                            @match band {
                                                Some(Some(b)) if b != Band::None => {
                                                    span.plan-yes {
                                                        (icon_labelled(Icon::Check, 15, "Yes,"))
                                                        " "
                                                        (band_word(b))
                                                    }
                                                },
                                                Some(Some(_)) => span { "No" },
                                                Some(None) => span { "Not stated" },
                                                None => {
                                                    @match offers(&a.features, f) {
                                                        Some(true) => {
                                                            span.plan-yes {
                                                                (icon_labelled(Icon::Check, 15, "Yes,"))
                                                                " Yes"
                                                            }
                                                        },
                                                        Some(false) => span { "No" },
                                                        None => span { "Not stated" },
                                                    }
                                                },
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        tr.plans-section {
                            td { "Prices" }
                            @for (i, _) in PLANS.iter().enumerate() { td class=(side(i)) aria-hidden="true" {} }
                        }
                        tr {
                            td { "Cheapest paid" }
                            @for (i, a) in PLANS.iter().enumerate() {
                                @let p = paid(a);
                                td class=(side(i)) {
                                    @if let Some(t) = p.first() {
                                        strong { (t.name.0) }
                                        span { (money(t.price)) " a month" }
                                    }
                                }
                            }
                        }
                        tr {
                            td { "Top plan" }
                            @for (i, a) in PLANS.iter().enumerate() {
                                @let p = paid(a);
                                td class=(side(i)) {
                                    @if let Some(t) = p.last() {
                                        strong { (t.name.0) }
                                        span { (money(t.price)) " a month" }
                                    }
                                }
                            }
                        }
                        tr {
                            td { "Free tier" }
                            @for (i, a) in PLANS.iter().enumerate() {
                                td class=(side(i)) { (a.free_note.map_or("None", |n| n.0)) }
                            }
                        }
                        tr {
                            td { "Primary source" }
                            @for (i, a) in PLANS.iter().enumerate() {
                                td class=(side(i)) {
                                    @if let Some(src) = a.source {
                                        a.text-link href=(src.url.0) target="_blank" rel="noopener noreferrer" {
                                            (src.title.0.split(" · ").next().unwrap_or(""))
                                            " "
                                            (icon(Icon::ExternalLink, 12))
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            p.plans-note {
                "Limits are shared across some tools, so check the plan itself. US prices before tax. "
                a.text-link href={ "/find?" (query) } { "Change your needs" }
                button.btn.btn-sm type="button" data-do="copy" data-copy={ "/apps?" (query) } {
                    (icon(Icon::Share2, 14))
                    " Share comparison"
                }
            }
        }
    }
}
/// An icon that a screen reader reads.
fn icon_labelled(i: Icon, size: u32, words: &str) -> Html {
    html! {
        svg
            width=(size)
            height=(size)
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2.6"
            stroke-linecap="round"
            stroke-linejoin="round"
            role="img"
            aria-label=(words) {
            (raw(i.shapes()))
        }
    }
}

/// The steps up an app's plans, as layers.
pub fn tier_art(level: usize) -> Html {
    html! {
        span.tool-art.tier-art aria-hidden="true" {
            span.facets {
                @for i in 0..level {
                    @let down = level - 1 - i;
                    span
                        class={ "layer " (if down > 0 {"stone"} else {"jade"}) }
                        style={ "transform:translate(" (down as i32 * -5) "%," (down * 9) "%)" } {}
                }
            }
        }
    }
}

/// Every plan an app has: free first, then paid from cheapest.
pub struct Tier {
    pub name: &'static str,
    pub free: bool,
    pub monthly: f64,
    pub yearly: Option<f64>,
    pub includes: &'static [facts::Text],
    pub models: &'static [facts::Text],
    pub note: Option<&'static str>,
    pub x: Option<&'static str>,
    pub limit: &'static str,
}
pub fn tiers(a: &'static App) -> Vec<Tier> {
    let plans = PLANS.iter().find(|p| p.id == a.id);
    let limit = |name: &str| {
        plans
            .and_then(|p| p.plans.iter().find(|t| t.name == *name))
            .map_or("", |t| t.allowance.limit.0)
    };
    let mut all: Vec<Tier> = a
        .free_tier
        .iter()
        .map(|t| Tier {
            name: "Free",
            free: true,
            monthly: 0.0,
            yearly: None,
            includes: t.includes.0,
            models: t.models.0,
            note: (!t.limits.is_empty()).then_some(t.limits.0),
            x: t.x.map(|x| x.0),
            limit: limit("Free"),
        })
        .collect();
    all.extend(a.paid_tiers.iter().map(|t| Tier {
        name: t.name.0,
        free: false,
        monthly: t.monthly_usd,
        yearly: t.yearly_usd,
        includes: t.includes.0,
        models: t.models.0,
        note: t.note.map(|n| n.0),
        x: t.x.map(|x| x.0),
        limit: limit(&t.name),
    }));
    all
}

/// One plan: its price, what it adds in a sentence, and everything it includes behind one tap.
pub fn plan_card(app: &str, t: &Tier, level: usize, fit: Option<&str>, open: bool) -> Html {
    if plan_hold(app, t.name).is_some() {
        return html! { article.plan-card { h3.display { (t.name) } p { "Under review" } } };
    }
    html! {
        article class={ "plan-card" @if fit.is_some() { " is-fit" } } data-plan={ (app) "/" (t.name) } {
            div.plan-top {
                div {
                    h3.display {
                        (t.name)
                        span.pill.pill-emerald.fit-pill hidden[fit.is_none()] { (fit.unwrap_or("")) }
                    }
                    p {
                        strong { @if t.free { "$0" } @else { (money(t.monthly)) } }
                        " a month"
                        @if let Some(y) = t.yearly.filter(|_| !t.free) { span { "or " (money(y)) " a year" } }
                    }
                }
                (tier_art(level))
            }
            p.plan-adds { (t.limit) }
            details data-full open[open] {
                summary { "What’s included" }
                ul { @for item in t.includes { li { (icon(Icon::Check, 15)) (item.0) } } }
                @if let Some(n) = t.note { p { (disputed(n)) } }
                @if let Some(x) = t.x { p { strong { "On X:" } " " (x) } }
                @if !t.models.is_empty() {
                    p {
                        strong { "Models:" }
                        " "
                        @for (i, m) in t.models.iter().enumerate() {
                            @if i > 0 { ", " }
                            @if m.len() < 24 { span { (m.0) } } @else { (m.0) }
                        }
                    }
                }
            }
        }
    }
}

/// "Has a free plan; paid plans $20 to $200 a month; lists 5 of 6 features (makes images not stated)."
pub fn summary(a: &Plans) -> String {
    let prices: Vec<f64> = a.plans.iter().map(|t| t.price).filter(|p| *p > 0.0).collect();
    let (low, high) = (
        prices.iter().copied().fold(f64::MAX, f64::min),
        prices.iter().copied().fold(0.0, f64::max),
    );
    let named = |want: Option<bool>| {
        Feature::ALL
            .into_iter()
            .filter(|f| offers(&a.features, *f) == want)
            .map(|f| f.label().to_ascii_lowercase())
            .collect::<Vec<_>>()
    };
    let (on, off, unknown) = (named(Some(true)), named(Some(false)), named(None));
    let feat = if on.len() == Feature::ALL.len() {
        say!("lists all ", Feature::ALL.len().to_string(), " features")
    } else {
        say!(
            "lists ",
            on.len().to_string(),
            " of ",
            Feature::ALL.len().to_string(),
            " features",
            if unknown.is_empty() {
                String::new()
            } else {
                say!(" (", unknown.join(", "), " not stated)")
            },
            if off.is_empty() {
                String::new()
            } else {
                say!(", does not offer ", off.join(", "))
            }
        )
    };
    let paid = if prices.is_empty() {
        String::new()
    } else if low == high {
        say!("paid plan ", money(low), " a month")
    } else {
        say!("paid plans ", money(low), " to ", money(high), " a month")
    };
    say!(
        if a.plans.iter().any(|t| t.price == 0.0) {
            "Has a free plan; "
        } else {
            "No free plan; "
        },
        paid,
        "; ",
        feat,
        "."
    )
}

/// `/apps` as it is before anyone chooses anything, with every app's plans below.
pub fn page() -> Page {
    let start = Find::read("/apps", "");
    let body = html! {
        div data-tool="find" { (view(&start)) }
        section.container {
            section.band aria-labelledby="h-by-app" {
                div.section-head {
                    div {
                        h2 #h-by-app { "Every plan, by app" }
                        p { "Open an app to see each plan’s price, limits and what it includes." }
                    }
                }
                div.plans-apps {
                    @for (i, a) in APPS.iter().enumerate() {
                        (fold_with(
                            Some(&a.id),
                            app_tile(&a.id, Tile::Medium),
                            &a.name,
                            &summary(&PLANS[i]),
                            html! {
                                div.plans-grid {
                                    @for (i, t) in tiers(a).iter().enumerate() {
                                        (plan_card(&a.id, t, i + 1, None, false))
                                    }
                                }
                                a.text-link href={ "/apps/" (a.id.0) } data-keep-query {
                                    (a.name.0)
                                    " details and models "
                                    (icon(Icon::ArrowRight, 14))
                                }
                            },
                        ))
                    }
                }
            }
        }
    };
    Page {
        path: "/apps".into(),
        title: "Every AI app plan, side by side".into(),
        description: say!(
            "Compare all ",
            APPS.len().to_string(),
            " AI apps and their plans: what each ",
            crate::find::app_names(),
            " plan costs, includes and limits. US prices, checked ",
            rules::words::month(&facts::DATES.updated),
            "."
        ),
        section: Section::Apps,
        active: "",
        styles: &["art", "picker", "plans"],
        terms: &[],
        tool: Some("find"),
        body,
    }
}
