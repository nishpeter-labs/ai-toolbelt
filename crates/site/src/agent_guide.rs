//! A long guide to one agent: how to start at every level, what it can do, what it costs, where it runs,
//! how it keeps you safe, and what each stable release changed. Every fact links the maker's page it came from.
use crate::{
    agents::{PATH as AGENTS, agent_tile},
    bits::{Tile, icon, out},
    frame::{Page, Section},
    icon::Icon,
};
use facts::{AGENTS as ALL, Agent, AgentGuide, GUIDES, GuideCommand, GuideRelease, source};
use maud::{Html, html};
use rules::words::{date, money};

/// Where an agent's guide lives: "/agents/hermes-agent".
pub fn path(id: &str) -> String {
    [AGENTS, "/", id].concat()
}

/// The guide written for an agent, if there is one.
pub fn of(id: &str) -> Option<&'static AgentGuide> {
    GUIDES.iter().find(|g| g.agent.0 == id)
}

/// A link to a page the guide read, by its key in data/sources.
fn cite(key: &str) -> Html {
    html! {
        @if let Some(s) = source(key) { p.ag-source { "From " (out(&s.url, html! { (s.title.0) })) } }
    }
}

/// A command with a button that copies it.
fn command(c: &GuideCommand) -> Html {
    html! {
        div.ag-command {
            span { (c.label.0) }
            div.ag-code {
                pre { code { (c.text.0) } }
                button.btn.btn-sm
                    type="button"
                    data-do="copy"
                    data-copy=(c.text.0)
                    data-said="Copied"
                    aria-label={ "Copy the command: " (c.label.0) } {
                    (icon(Icon::Copy, 12))
                    " Copy"
                }
            }
        }
    }
}

fn release(r: &GuideRelease, newest: bool) -> Html {
    let id = ["v", &r.version.0.replace('.', "-")].concat();
    html! {
        li.ag-release id=(id) {
            div.ag-when {
                strong.display { (r.version.0) }
                time datetime=(r.date.0) { (date(r.date.0)) }
                @if newest { span.pill { "Latest" } }
            }
            div {
                @if let Some(n) = r.name { h3 { (n.0) } }
                p.ag-lead { (r.lead.0) }
                ul { @for p in r.points.iter() { li { (p.0) } } }
                (cite(r.source.0))
            }
        }
    }
}

fn head(id: &str, title: &str, lead: Html) -> Html {
    html! {
        div.section-head {
            h2.display id=(id) { (title) }
            p { (lead) }
        }
    }
}

fn body(a: &Agent, g: &AgentGuide) -> Html {
    let latest = g.releases.first();
    let site = g.sources.first().and_then(|k| source(k));
    html! {
        section.page-hero {
            div.container {
                a.text-link.model-back href=(AGENTS) { (icon(Icon::ArrowLeft, 15)) " All agents" }
                div.model-title {
                    (agent_tile(a, Tile::Large))
                    div {
                        h1.page-title { (a.name.0) }
                        div.model-meta {
                            span { "By " (a.maker.0) }
                            @if let Some(r) = latest {
                                span { "Latest " (r.version.0) ", " (date(r.date.0)) }
                            }
                            @if let Some(c) = a.code { span { (c.license.0) " licence" } }
                        }
                    }
                }
                p.page-lead { (g.lead.0) }
                div.model-actions {
                    @if let Some(s) = site {
                        a.btn.btn-primary.is-wide href=(s.url.0) target="_blank" rel="noopener noreferrer" {
                            (a.name.0) "’s official site " (icon(Icon::ExternalLink, 14))
                        }
                    }
                    @if let Some(c) = a.code {
                        a.btn href=(c.url.0) target="_blank" rel="noopener noreferrer" { "Code on GitHub" }
                    }
                    button.btn.btn-ghost type="button" data-do="share" { (icon(Icon::Share2, 14)) " Share" }
                }
                nav.agent-jump aria-label="On this page" {
                    a.chip href="#start" { "Start" }
                    a.chip href="#can" { "What it can do" }
                    a.chip href="#cost" { "Cost" }
                    a.chip href="#runs" { "Where it runs" }
                    a.chip href="#safe" { "Safety" }
                    a.chip href="#releases" { "Every release" }
                }
            }
        }
        div.container {
            section.ag-part #start aria-labelledby="h-start" {
                (head("h-start", "Start in a few minutes", html! {
                    "Three ways in, from the simplest. Each one leads to the same agent, so you can begin with the "
                    "app and move to a server later."
                }))
                ol.ag-starts {
                    @for s in g.starts.iter() {
                        li.ag-start {
                            small { (s.who.0) }
                            h3 { (s.title.0) }
                            p { (s.text.0) }
                            @for c in s.commands.iter() { (command(c)) }
                            @if let Some((l, u)) = s.link.and_then(|l| source(l.source.0).map(|u| (l, u))) {
                                a.btn.btn-primary.ag-go href=(u.url.0) target="_blank" rel="noopener noreferrer" {
                                    (l.label.0) " " (icon(Icon::ExternalLink, 14))
                                }
                            }
                            (cite(s.source.0))
                        }
                    }
                }
            }
            section.ag-part #can aria-labelledby="h-can" {
                (head("h-can", "What it can do", html! {
                    "What " (a.maker.0) " says it does, in plain words, each linked to the page it comes from."
                }))
                ul.ag-abilities {
                    @for x in g.abilities.iter() {
                        li {
                            h3 { (x.title.0) }
                            p { (x.text.0) }
                            (cite(x.source.0))
                        }
                    }
                }
            }
            section.ag-part #cost aria-labelledby="h-cost" {
                (head("h-cost", "What it costs", html! {
                    "The software is free. You pay for the model it uses: the plans below, or your own key from "
                    "OpenRouter, OpenAI or any other provider."
                }))
                ul.ag-plans {
                    @for p in a.plans.iter() {
                        li {
                            strong { (p.name.0) }
                            b.display {
                                @if p.monthly_usd == 0.0 { "$0" } @else { (money(p.monthly_usd)) small { " a month" } }
                            }
                            @if let Some(n) = p.note { span { (n.0) } }
                        }
                    }
                }
            }
            section.ag-part #runs aria-labelledby="h-runs" {
                (head("h-runs", "Where it runs", html! {
                    "Your computer, a server, a phone or its maker’s cloud. The desktop app has the strictest needs, "
                    "and the command line covers the rest."
                }))
                ul.ag-places {
                    @for p in g.places.iter() {
                        li {
                            h3 { (p.name.0) }
                            p { (p.needs.0) }
                            p.ag-how { (p.how.0) }
                        }
                    }
                }
            }
            section.ag-part #safe aria-labelledby="h-safe" {
                (head("h-safe", "How it keeps you safe", html! {
                    "It runs real commands on real machines, so these are worth knowing before you leave it running."
                }))
                ul.ag-safety {
                    @for s in g.safety.iter() { li { (icon(Icon::CircleCheck, 16)) span { (s.0) } } }
                }
            }
            section.ag-part #releases aria-labelledby="h-releases" {
                (head("h-releases", "Every stable release", html! {
                    (a.maker.0)
                    " ships a tested stable release every few weeks and a test build almost every day. Installs "
                    "follow the stable releases unless you choose otherwise."
                }))
                ol.ag-releases {
                    @for (i, r) in g.releases.iter().enumerate() { (release(r, i == 0)) }
                }
            }
            p.card-source.ag-sources {
                "Also read: "
                @for (i, s) in g.sources.iter().skip(1).filter_map(|k| source(k)).enumerate() {
                    @if i > 0 { ", " }
                    (out(&s.url, html! { (s.title.0) }))
                }
            }
        }
    }
}

/// A page for every agent that has a guide.
pub fn all() -> Vec<Page> {
    GUIDES
        .iter()
        .filter_map(|g| ALL.iter().find(|a| a.id == g.agent).map(|a| (a, g)))
        .map(|(a, g)| Page {
            path: path(a.id.0),
            title: format!("{}: how to start, what it can do and every release", a.name.0),
            description: format!(
                "A plain guide to {} by {}: how to install it, what it can do, what it costs, where it runs and \
                 what changed in each release{}.",
                a.name.0,
                a.maker.0,
                g.releases
                    .first()
                    .map_or_else(String::new, |r| format!(", up to {}", r.version.0))
            ),
            section: Section::Apps,
            active: AGENTS,
            styles: &["title", "cards", "agents"],
            terms: &[],
            tool: None,
            body: body(a, g),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_guide_has_its_agent_and_a_page() {
        assert_eq!(all().len(), GUIDES.len());
        for g in GUIDES {
            assert!(ALL.iter().any(|a| a.id == g.agent), "{} has no agent", g.agent);
            assert!(!g.releases.is_empty() && !g.starts.is_empty());
        }
    }

    #[test]
    fn releases_run_newest_first() {
        for g in GUIDES {
            assert!(g.releases.windows(2).all(|w| w[0].date.0 > w[1].date.0), "{}", g.agent);
        }
    }
}
