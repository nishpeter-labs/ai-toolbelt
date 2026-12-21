//! App builders: services that write an app from a chat and put it online. Each counts use in its own units, so
//! every credit and token here is also shown in dollars.
use crate::{
    bits::out,
    frame::{Page, Section},
};
use facts::{BUILDERS, Builder, BuilderPlan, Unit, source};
use maud::{Html, html};
use rules::{
    builders::{free, from_price, grant, grant_with_worth, rate, rate_words, yardstick},
    words::money,
};

pub const PATH: &str = "/coding/builders";

/// The builder's mark on a tile. We don't carry these makers' logos, so the tile shows a short mark of its name.
pub fn mark(b: &Builder) -> Html {
    html! { span.brand-tile.lg.letter-mark aria-hidden="true" { (b.mark.0) } }
}

/// What a builder gives for nothing, in words: "5 credits a day", or that it lists no free plan.
fn free_start(b: &Builder) -> String {
    b.plans.iter().find(|p| p.monthly_usd == 0.0).map_or_else(
        || "No free plan listed".into(),
        |p| p.grants.iter().map(grant).collect::<Vec<_>>().join(", "),
    )
}

/// What use costs on a builder's cheapest paid plan: a price per credit or per million tokens, or that its credit
/// is in dollars already.
fn use_price(b: &Builder) -> String {
    let paid = b.plans.iter().find(|p| p.monthly_usd > 0.0);
    match (paid.and_then(rate), paid) {
        (Some(r), _) => rate_words(r),
        (None, Some(p)) if p.grants.iter().any(|g| g.unit == Unit::Usd) => "Priced in dollars".into(),
        _ => "Not stated".into(),
    }
}

fn plan_row(b: &Builder, p: &BuilderPlan) -> Html {
    let yard = yardstick(b);
    html! {
        li {
            strong { (p.name.0) }
            b {
                @if p.monthly_usd == 0.0 { "$0" } @else {
                    (money(p.monthly_usd)) small { @if p.per_seat { " a person a month" } @else { " a month" } }
                }
            }
            span {
                @for (i, g) in p.grants.iter().enumerate() {
                    @if i > 0 { ", plus " }
                    (grant_with_worth(g, yard, p))
                }
                "."
                @if let Some(r) = rate(p) { " That’s " (rate_words(r)) "." }
                @if let Some(y) = p.yearly_usd { " " (money(y)) " a month if you pay for a year." }
                @if let Some(n) = p.note { " " (n.0) }
            }
        }
    }
}

fn card(b: &Builder) -> Html {
    html! {
        article.tool-card.builder-card id=(b.id.0) {
            div.tool-top {
                (mark(b))
                div { h2.display { (b.name.0) } p { "By " (b.maker.0) } }
            }
            p.tool-price {
                strong.display { @if free(b) { "Free" } @else if let Some(v) = from_price(b) { (money(v)) } }
                @if let Some(v) = from_price(b) {
                    span { @if free(b) { "to start, then from " (money(v)) " a month" } @else { "a month to start" } }
                }
            }
            p.tool-billing { (b.summary.0) }
            ul.plan-list aria-label={ (b.name.0) " plans" } {
                @for p in b.plans.iter() { (plan_row(b, p)) }
            }
            dl {
                dt { "Includes" }
                dd { @for (i, t) in b.includes.iter().enumerate() { @if i > 0 { " " } (t.0) } }
                @if let Some(n) = b.note {
                    dt { "Also" }
                    dd { (n.0) }
                }
            }
            p.card-source {
                "Prices from "
                @for (i, s) in b.sources.iter().filter_map(|k| source(k)).enumerate() {
                    @if i > 0 { ", " }
                    (out(&s.url, html! { (s.title.0) }))
                }
            }
        }
    }
}

/// The builders' names as a list: "Lovable, v0, Bolt and Replit".
fn names(last: &str) -> String {
    let all: Vec<&str> = BUILDERS.iter().map(|b| b.name.0).collect();
    match all.split_last() {
        Some((end, rest)) if !rest.is_empty() => rest.join(", ") + last + end,
        _ => all.concat(),
    }
}

pub fn page() -> Page {
    let body = html! {
        section.page-hero {
            div.container {
                h1.page-title { "App builders, compared" }
                p.page-lead {
                    "Describe an app in a chat and these services write it, host it and put it online. Each counts "
                    "your use its own way, so we show every credit and token in dollars too. To work on code you "
                    "already have, "
                    a.text-link.inline-wrap-link href=(crate::tools_page::PATH) { "compare coding tools" }
                    "."
                }
            }
        }
        div.container {
            div.table-shell.summary-table {
                table.data-table {
                    caption.sr-only { "App builders at a glance" }
                    thead {
                        tr {
                            th scope="col" { "Builder" }
                            th scope="col" { "Free to start" }
                            th.num scope="col" { "Paid from" }
                            th scope="col" { "Cost of use" }
                        }
                    }
                    tbody {
                        @for b in BUILDERS.iter() {
                            tr {
                                th scope="row" { a href={ "#" (b.id.0) } { (b.name.0) } }
                                td data-label="Free to start" { span { (free_start(b)) } }
                                td.num data-label="Paid from" {
                                    span {
                                        @match from_price(b) {
                                            Some(v) => { (money(v)) small { " a month" } },
                                            None => "—",
                                        }
                                    }
                                }
                                td data-label="Cost of use" { span { (use_price(b)) } }
                            }
                        }
                    }
                }
            }
            div.tool-grid.pair-grid #builders {
                @for b in BUILDERS.iter() { (card(b)) }
            }
            p.page-note {
                "A credit buys a different amount of work on each service, and a bigger app or model spends more of "
                "them. The dollar figures divide a plan’s price by what it gives, so they compare plans, not apps."
            }
        }
    };
    Page {
        path: PATH.into(),
        title: format!("AI app builders compared: {}", names(" and ")),
        description: format!(
            "{} AI app builders compared on what each plan costs and what its credits are worth in dollars: {}.",
            BUILDERS.len(),
            names(" and ")
        ),
        section: Section::Models,
        active: crate::coding::PATH,
        styles: &["tools", "cards"],
        terms: &[],
        tool: None,
        body,
    }
}
