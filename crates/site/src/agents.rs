//! AI agents: services that do the work for you on a computer of their own, and open-source ones you run yourself.
//! No independent test covers them all yet, so the page names no winner: each card says what its agent is good for.
use crate::{
    bits::{Tile, out, tile},
    frame::{Page, Section},
};
use facts::{AGENTS, APPS, Agent, AgentPlan, Runs, source};
use maud::{Html, html};
use rules::words::money;

pub const PATH: &str = "/agents";

/// The agent's maker's logo, or a short mark of its name for makers whose logos we don't carry.
pub fn agent_tile(a: &Agent, size: Tile) -> Html {
    let logo = match a.id.0 {
        "chatgpt-dots" => Some(("openai", "#0F8A6B")),
        "claude-duet" => Some(("claude", "#CC623F")),
        "gemini-agent" => Some(("gemini", "#2563EB")),
        "grok-bot" => Some(("grok", "currentColor")),
        "meta-muse" => Some(("meta", "#0866FF")),
        "perplexity-personal-computer" => Some(("perplexity", "#1F7F8C")),
        _ => None,
    };
    if let Some((name, color)) = logo {
        return tile(name, color, size);
    }
    html! {
        span class={ "brand-tile letter-mark" (if matches!(size, Tile::Large) { " lg" } else { "" }) }
            aria-hidden="true" { (a.mark.0) }
    }
}

/// Where the agent does its work, in a few words.
fn runs(r: Runs) -> &'static str {
    match r {
        Runs::Cloud => "The maker’s computers",
        Runs::Yours => "Your own computer or server",
        Runs::Both => "The maker’s computers, or yours if you let it",
    }
}

/// The app whose plans an agent comes with, by its id in data/apps.
fn app_name(a: &Agent) -> Option<&'static str> {
    a.app.and_then(|id| APPS.iter().find(|x| x.id == id)).map(|x| x.name.0)
}

/// The cheapest way in, in words: "Free" and what comes with it, or a monthly price and the plan it comes with.
fn cheapest(a: &Agent) -> (String, String) {
    let paid = a.plans.iter().find(|p| p.monthly_usd > 0.0);
    match (a.plans.first(), paid) {
        (Some(first), _) if first.monthly_usd > 0.0 => {
            let with = app_name(a).map_or_else(|| first.name.0.into(), |app| [app, " ", first.name.0].concat());
            (money(first.monthly_usd), format!("a month, with {with}"))
        }
        _ if a.code.is_some() => ("Free".into(), "to run, plus the model you choose".into()),
        (_, Some(p)) => (
            "Free".into(),
            format!("to start, then {} a month for more", money(p.monthly_usd)),
        ),
        _ => (
            "Free".into(),
            app_name(a).map_or_else(String::new, |app| format!("in the {app} app")),
        ),
    }
}

fn plan_row(p: &AgentPlan) -> Html {
    html! {
        li {
            strong { (p.name.0) }
            b { @if p.monthly_usd == 0.0 { "$0" } @else { (money(p.monthly_usd)) small { " a month" } } }
            @if let Some(n) = p.note { span { (n.0) } }
        }
    }
}

fn card(a: &Agent) -> Html {
    let (price, terms) = cheapest(a);
    html! {
        article.tool-card.agent-card id=(a.id.0) {
            div.tool-top {
                (agent_tile(a, Tile::Large))
                div { h3.display { (a.name.0) } p { "By " (a.maker.0) } }
            }
            p.tool-price { strong.display { (price) } span { (terms) } }
            p.tool-billing { (a.summary.0) }
            p.agent-good { strong { "Good for " } (a.good_for.0) }
            ul.plan-list aria-label={ (a.name.0) " plans" } {
                @for p in a.plans.iter() { (plan_row(p)) }
            }
            dl {
                dt { "Use it on" }
                dd { (list(a.apps.iter().map(|t| t.0))) }
                dt { "Works on" }
                dd { (runs(a.runs)) }
                dt { "Asks first" }
                dd { (a.asks.0) }
                dt { "Offered in" }
                dd { (a.regions.0) }
                @if let Some(c) = a.code {
                    dt { "Code" }
                    dd { (c.license.0) " licence, " (out(c.url.0, html! { "on GitHub" })) }
                }
            }
            @if crate::agent_guide::of(a.id.0).is_some() {
                p.agent-plans {
                    a.text-link href=(crate::agent_guide::path(a.id.0)) { "Read the full " (a.name.0) " guide" }
                }
            }
            @if let Some(id) = a.app {
                p.agent-plans {
                    a.text-link href={ "/apps/" (id) } { "Compare every " (app_name(a).unwrap_or(id.0)) " plan" }
                }
            }
            p.card-source {
                "From "
                @for (i, s) in a.sources.iter().filter_map(|k| source(k)).enumerate() {
                    @if i > 0 { ", " }
                    (out(&s.url, html! { (s.title.0) }))
                }
            }
        }
    }
}

/// Words joined for reading: "Mac, iPhone and the web".
fn list<'a>(words: impl Iterator<Item = &'a str>) -> String {
    let all: Vec<&str> = words.collect();
    match all.split_last() {
        Some((end, rest)) if !rest.is_empty() => [rest.join(", ").as_str(), " and ", end].concat(),
        _ => all.concat(),
    }
}

/// The agents a group holds: the ones the AI apps run for you, or the ones you run yourself.
fn group(yours: bool) -> impl Iterator<Item = &'static Agent> {
    AGENTS.iter().filter(move |a| (a.runs == Runs::Yours) == yours)
}

fn section(id: &str, title: &str, lead: Html, yours: bool) -> Html {
    let heading = ["h-", id].concat();
    html! {
        section.agent-group aria-labelledby=(heading) {
            div.section-head {
                h2.display id=(heading) { (title) }
                p { (lead) }
            }
            div.tool-grid.pair-grid id=(id) {
                @for a in group(yours) { (card(a)) }
            }
        }
    }
}

pub fn page() -> Page {
    let body = html! {
        section.page-hero {
            div.container {
                h1.page-title { "AI agents, compared" }
                p.page-lead {
                    "An agent does the work, not just the talking: it books, buys, fills in forms and follows up, "
                    "often on a computer of its own. Here is what each one costs, where you use it and when it "
                    "stops to ask you first."
                }
                p.agent-honest {
                    "No independent test covers all of them yet, so we don’t name a winner. Each card says what "
                    "its agent is good for, from what its maker says it does."
                }
                nav.agent-jump aria-label="Jump to a group" {
                    a.chip href="#hosted" { "From the AI apps" }
                    a.chip href="#yours" { "Run it yourself" }
                }
            }
        }
        div.container {
            div.table-shell.summary-table {
                table.data-table {
                    caption.sr-only { "AI agents at a glance" }
                    thead {
                        tr {
                            th scope="col" { "Agent" }
                            th scope="col" { "From" }
                            th scope="col" { "Use it on" }
                            th scope="col" { "Works on" }
                        }
                    }
                    tbody {
                        @for a in AGENTS.iter() {
                            @let (price, terms) = cheapest(a);
                            tr {
                                th scope="row" { a href={ "#" (a.id.0) } { (a.name.0) } }
                                td data-label="From" { span { (price) " " small { (terms) } } }
                                td data-label="Use it on" { span { (list(a.apps.iter().map(|t| t.0))) } }
                                td data-label="Works on" { span { (runs(a.runs)) } }
                            }
                        }
                    }
                }
            }
            (section(
                "hosted",
                "From the AI apps",
                html! {
                    "These run on their makers’ computers, so they keep working when your phone is off. Most come "
                    "with a plan you may already pay for."
                },
                false,
            ))
            (section(
                "yours",
                "Run it yourself",
                html! {
                    "Open-source agents that run on a computer or server you control. The software is free, and you "
                    "pay for the machine and the model. To choose one, see "
                    a.text-link.inline-wrap-link href="/best/agents" { "the best API models for agents" }
                    "."
                },
                true,
            ))
            p.page-note {
                "Prices are each maker’s own, for the cheapest plan that includes the agent. Agents change every "
                "few weeks, so each card links the pages we read."
            }
        }
    };
    Page {
        path: PATH.into(),
        title: "AI agents compared: what each costs and where it works".into(),
        description: format!(
            "{} AI agents compared on price, where you use them and when they ask first, including {} you run \
             yourself.",
            AGENTS.len(),
            group(true).count()
        ),
        section: Section::Apps,
        active: PATH,
        styles: &["tools", "cards", "agents"],
        terms: &[],
        tool: None,
        body,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_agent_falls_in_one_group() {
        assert_eq!(group(false).count() + group(true).count(), AGENTS.len());
        assert!(
            group(true).all(|a| a.code.is_some()),
            "an agent you run yourself links its code"
        );
    }

    #[test]
    fn the_cheapest_way_in_reads_plainly() {
        let by = |id: &str| AGENTS.iter().find(|a| a.id == id).unwrap();
        assert_eq!(
            cheapest(by("chatgpt-dots")),
            ("$20".into(), "a month, with ChatGPT Plus".into())
        );
        assert_eq!(cheapest(by("meta-muse")).1, "to start, then $20 a month for more");
        assert_eq!(cheapest(by("openclaw")).1, "to run, plus the model you choose");
        assert_eq!(list(["Mac", "iPhone", "Web"].into_iter()), "Mac, iPhone and Web");
    }
}
