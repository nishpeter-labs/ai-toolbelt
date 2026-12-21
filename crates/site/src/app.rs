//! One page for each app: every plan, what it can do, and its lab's models.
use crate::{
    bits::{Tile, app_tile, encode, icon, out, report},
    find::Find,
    frame::{Page, Section},
    icon::Icon,
    model::path,
    plans::{offers, paid, plan_card, plan_hold, summary, tiers},
};
use facts::{APPS, App, Band, DATES, PLANS, Plans, TOOLS, source};
use maud::{Html, html};
use rules::{
    apps::{ANY_BUDGET, Feature, Row, pick},
    models::{RATINGS, active, rating, sample_cost, score},
    say, today,
    words::{ctx, date, fixed, lab_of, money, month, price, reviewed_on},
};

fn plans_of(a: &App) -> &'static Plans {
    PLANS.iter().find(|p| p.id == a.id).unwrap_or(&PLANS[0])
}

/// What the app can do: by the plan that fits, or as the app says before a plan is chosen. This is what goes
/// inside its section, which the finder refills, so the section itself stays in place for the page's spacing.
fn can(a: &Plans, fit: Option<&Row>) -> Html {
    html! {
        div.section-head {
            div {
                h2 #h-cap { @if let Some(r) = fit { "What " (r.plan.name.0) " can do" } @else { "What it can do" } }
                p {
                    @match fit {
                        Some(r) => (r.plan.allowance.limit.0),
                        None => (a.feature_note.map_or_else(|| summary(a), |n| n.0.into())),
                    }
                }
            }
        }
        ul.app-features {
            @for f in Feature::ALL {
                @let v = match fit {
                    Some(r) => f.access(&r.plan.allowance.access).map(|b| b != Band::None),
                    None => offers(&a.features, f),
                };
                li class=[(v == Some(true)).then_some("is-yes")] {
                    (icon(if v == Some(true) {Icon::Check} else {Icon::Minus}, 18))
                    strong { (f.label()) }
                    span { (match v {Some(true) => "Yes", Some(false) => "No", None => "Not stated"}) }
                }
            }
        }
        @if let (Some(_), Some(n)) = (fit, a.feature_note) { p.plans-note { (n.0) } }
    }
}

/// The parts that follow the visitor's choices from the finder: where "back" goes, and the plan that fits.
pub fn parts(a: &'static Plans, s: &Find, from_finder: bool) -> Html {
    let query = s.query(true);
    // A task is enough to say which plan fits; a budget, when there is one, narrows it.
    let picked = s.chosen || s.named;
    let picks = picked.then(|| pick(&s.need, s.budget.map_or(ANY_BUDGET, f64::from)));
    let fit = picks.as_ref().and_then(|p| p.fit.iter().find(|r| r.app.id == a.id));
    let out = picks.as_ref().and_then(|p| p.close.iter().find(|r| r.app.id == a.id));
    let back = from_finder && picked;
    html! {
        template data-part="back" {
            a.text-link.model-back href={ (if back {"/find?"} else {"/apps?"}) (query) } {
                (icon(Icon::ArrowLeft, 15))
                " "
                (if back {"Your matches"} else {"All plans"})
            }
        }
        template data-part="edit" { @if picked { a.btn href={ "/find?" (query) } { "Edit needs" } } }
        template data-part="status" {
            @if let Some(r) = out {
                p role="status" {
                    (r.hold.map_or_else(
                        || {
                            r.miss.as_ref().map_or_else(
                                || "Above your selected budget.".into(),
                                rules::apps::Miss::say,
                            )
                        },
                        String::from,
                    ))
                }
            }
            @if let Some(r) = fit {
                span.pill.pill-emerald { "Lowest fit: " (r.plan.name.0) ", " (money(r.plan.price)) " a month" }
                i data-fit={ (a.id.0) "/" (r.plan.name.0) } data-fit-label="Your fit" hidden {}
            }
        }
        template data-part="can" { (can(a, fit)) }
    }
}

pub fn page(a: &'static App) -> Page {
    let p = plans_of(a);
    let cheap = paid(p);
    let (low, high) = (
        cheap.first().map_or(0.0, |t| t.price),
        cheap.last().map_or(0.0, |t| t.price),
    );
    let all = tiers(a);
    let lab = lab_of(&a.lab);
    let mut models: Vec<_> = active().filter(|m| m.lab == lab).collect();
    rules::sort(&mut models, |x, y| {
        score(y)
            .map_or(-1.0, |s| s.index)
            .total_cmp(&score(x).map_or(-1.0, |s| s.index))
    });
    let tools: Vec<_> = TOOLS.iter().filter(|t| lab_of(&t.maker) == lab).collect();
    let mut keys: Vec<&str> = vec![];
    for k in a
        .sources
        .iter()
        .chain(a.bundle.iter().flat_map(|b| b.sources.iter()))
        .chain(a.free_tier.iter().flat_map(|t| t.sources.iter()))
        .chain(a.paid_tiers.iter().flat_map(|t| t.sources.iter()))
    {
        if !keys.contains(&k.0) {
            keys.push(k.0);
        }
    }
    let primary = keys.iter().find_map(|k| source(k));
    let reviewed = reviewed_on(&DATES.full_review);
    let body = html! {
        div data-parts="find" {
            section.page-hero {
                div.container {
                    div data-part="back" {
                        a.text-link.model-back href="/apps" { (icon(Icon::ArrowLeft, 15)) " All plans" }
                    }
                    div.model-title {
                        (app_tile(&a.id, Tile::Large))
                        div {
                            h1.page-title { (a.name.0) }
                            div.model-meta { span { "Made by " (a.lab.0) } span { "Checked " (reviewed) } }
                        }
                    }
                    p.model-plain {
                        @if all.iter().any(|t| plan_hold(&a.id, t.name).is_some()) {
                            "Pricing under review."
                        } @else {
                            (if a.free_tier.is_some() {"Free to use. Paid plans run from "} else {"Plans run from "})
                            (money(low))
                            " to "
                            (money(high))
                            " a month."
                        }
                    }
                    @if let Some(b) = a.bundle {
                        p.page-lead {
                            (b.name.0)
                            " is one plan covering "
                            (a.name.0)
                            ", "
                            (tools
                                .iter()
                                .map(|t| t.name.0.split(" (").next().unwrap_or(""))
                                .collect::<Vec<_>>()
                                .join(", "))
                            " and X."
                        }
                    }
                    div.model-actions {
                        @if let Some(s) = primary {
                            a.btn.btn-primary.is-wide href=(s.url.0) target="_blank" rel="noopener noreferrer" {
                                (a.name.0)
                                "’s official pricing page "
                                (icon(Icon::ExternalLink, 14))
                            }
                        }
                        a.btn href="/apps" data-keep-query { "Compare every app" }
                        span data-part="edit" {}
                        button.btn.btn-ghost type="button" data-do="share" { (icon(Icon::Share2, 14)) " Share" }
                    }
                }
            }
            div.container {
                section aria-labelledby="h-plans" {
                    div.section-head {
                        div {
                            h2 #h-plans { "What each plan adds" }
                            p { "US prices before tax, from " (a.name.0) "’s own pages. Each step up adds a layer." }
                        }
                        div data-part="status" {}
                    }
                    div.plans-grid.is-wide {
                        @for (i, t) in all.iter().enumerate() { (plan_card(&a.id, t, i + 1, None, i == 0)) }
                    }
                    @if let Some(b) = a.bundle {
                        aside.plan-bundle {
                            h3.display { "About " (b.name.0) }
                            p { (b.summary.0) }
                            p { (b.legacy.0) }
                            small { (b.teams.0) " Checked " (date(&b.checked)) "." }
                        }
                    }
                }
                section.band aria-labelledby="h-cap" data-part="can" { (can(p, None)) }
                @if !models.is_empty() {
                    section.band aria-labelledby="h-models" {
                        div.section-head {
                            div {
                                h2 #h-models { (lab) "’s models for developers" }
                                p {
                                    "Your plan decides which ones you get in "
                                    (a.name.0)
                                    ". Higher scores are smarter. On Artificial Analysis’s Intelligence Index, "
                                    @for (from, name) in RATINGS { (name) " starts at " (from) ", " }
                                    "and Basic is anything below that."
                                }
                            }
                            a.text-link href={ "/models?labs=" (encode(lab)) } {
                                "See API pricing "
                                (icon(Icon::ArrowRight, 14))
                            }
                        }
                        div.table-shell {
                            table.data-table.app-models {
                                thead {
                                    tr {
                                        th { "Model" }
                                        th { "Rating" }
                                        th.num { "Score" }
                                        th.num.wide { "Sample request" }
                                        th.num.wide { "Context" }
                                    }
                                }
                                tbody {
                                    @for m in &models {
                                        tr {
                                            td { a href=(path(m)) { (m.name.0) } small { (m.role.0) } }
                                            td { (rating(m)) }
                                            td.num { @match score(m) { Some(s) => (fixed(s.index, 1)), None => "—" } }
                                            td.num.wide {
                                                @match sample_cost(m, today()) { Some(c) => (price(c)), None => "—" }
                                            }
                                            td.num.wide { (ctx(m.context)) }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                section.band aria-labelledby="h-other" {
                    div.section-head { div { h2 #h-other { "Other apps" } } }
                    nav.app-row aria-label="Switch app" {
                        @for x in PLANS.iter().filter(|x| x.id != a.id) {
                            a href={ "/apps/" (x.id.0) } data-keep-query {
                                (app_tile(&x.id, Tile::Large))
                                strong { (x.name.0.trim_start_matches("Microsoft ")) }
                                span { "Paid from " (money(paid(x).first().map_or(0.0, |t| t.price))) " a month" }
                                @if x.plans.iter().any(|t| t.price == 0.0) { b { "Free" } }
                            }
                        }
                    }
                    @if !tools.is_empty() {
                        p.plans-note {
                            "For coding: "
                            @for (i, t) in tools.iter().enumerate() {
                                @if i > 0 { " · " }
                                a.text-link href={ (crate::tools_page::PATH) "#" (t.id.0) } { (t.name.0) }
                            }
                        }
                    }
                    @let agents: Vec<_> = facts::AGENTS.iter().filter(|g| g.app == Some(a.id)).collect();
                    @if !agents.is_empty() {
                        p.plans-note {
                            "Its agent: "
                            @for (i, g) in agents.iter().enumerate() {
                                @if i > 0 { " · " }
                                a.text-link href={ (crate::agents::PATH) "#" (g.id.0) } { (g.name.0) }
                            }
                        }
                    }
                    div.page-sources {
                        "Sources: "
                        @for (i, s) in keys.iter().filter_map(|k| source(k)).enumerate() {
                            @if i > 0 { " · " }
                            (out(&s.url, html! {(s.title.0)}))
                        }
                        ". Checked "
                        (reviewed)
                        ". "
                        (report(&["/apps/", &a.id].concat()))
                    }
                }
            }
        }
    };
    Page {
        path: ["/apps/", &a.id].concat(),
        title: say!(a.name.0, " plans and prices (", month(&DATES.updated), ")"),
        description: say!(a.name.0, " by ", a.lab.0, ". ", summary(p)),
        section: Section::Apps,
        active: "/apps",
        styles: &["art", "picker", "plans", "title"],
        terms: &[],
        tool: Some("find"),
        body,
    }
}
pub fn all() -> Vec<Page> {
    APPS.iter().map(page).collect()
}
