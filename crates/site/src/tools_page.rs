//! Coding tools: where each runs, what it costs and which models it uses.
use crate::{
    bits::{Tile, disputed, icon, out, tile},
    frame::{Page, Section},
    icon::Icon,
    model::path,
};
use facts::{MODELS, Surface, TOOLS, source};
use maud::{Html, html};
use rules::words::money;

/// Tools with a verified recipe for running against a model on your own computer.
fn local_recipe(id: &str) -> Option<&'static str> {
    match id {
        "claude-code" => Some("/local/setup#claude-code-ollama"),
        "codex" => Some("/local/setup#codex-ollama"),
        _ => None,
    }
}
pub const PATH: &str = "/coding/tools";

pub fn tool_tile(id: &str, size: Tile) -> Html {
    let (name, color) = match id {
        "claude-code" => ("claude", "#CC623F"),
        "codex" => ("openai", "#0F8A6B"),
        "antigravity" => ("antigravity", "#2563EB"),
        "gemini-cli" => ("gemini", "#2563EB"),
        "github-copilot" => ("githubcopilot", "currentColor"),
        "grok-build" => ("grok", "currentColor"),
        "devin-desktop" => ("devin", "currentColor"),
        "kiro" => ("kiro", "currentColor"),
        "zed" => ("zed", "currentColor"),
        _ => ("", "currentColor"),
    };
    tile(name, color, size)
}
/// A model named in a tool's list, linked when we have its page.
fn model_link(label: &str) -> Html {
    let (base, rest) = match label.find('(') {
        Some(at) => (label[..at].trim(), label[at..].trim()),
        None => (label.trim(), ""),
    };
    let lower = base.to_lowercase();
    let hit = MODELS.iter().find(|m| m.name.to_lowercase() == lower).or_else(|| {
        MODELS
            .iter()
            .find(|m| base.len() >= 6 && m.name.to_lowercase().starts_with(&lower))
    });
    if let Some(m) = hit {
        html! { a href=(path(m)) { (base) } @if !rest.is_empty() { " " (rest) } }
    } else {
        html! { (label) }
    }
}

pub fn page() -> Page {
    let body = html! {
        section.page-hero {
            div.container {
                h1.page-title { "Coding tools, compared" }
                p.page-lead data-unless="budget=0" {
                    "Compare where each tool runs, which models it supports and what the provider charges. To build "
                    "an app without writing code, "
                    a.text-link.inline-wrap-link href=(crate::builders::PATH) { "compare app builders" }
                    "."
                }
                p.page-lead data-if="budget=0" hidden {
                    "A free chat plan may exclude project tools. Check the entry price and any API charges before "
                    "connecting a project."
                }
                div.tool-filter role="group" aria-label="Filter by surface" {
                    @for (v, label) in [("all", "All tools"), ("terminal", "In a terminal"), ("ide", "In an editor")] {
                        button.chip
                            type="button"
                            data-do="pick"
                            data-pick={ "tools=" (v) }
                            aria-pressed=(if v == "all" {"true"} else {"false"}) {
                            (label)
                        }
                    }
                }
            }
        }
        div.container {
            div.tool-grid #tools {
                @for t in TOOLS.iter() {
                    @let paid: Vec<f64> = t.pricing.iter().filter_map(|p| p.monthly_usd).filter(|v| *v > 0.0).collect();
                    @let free = t.pricing.iter().any(|p| p.monthly_usd == Some(0.0));
                    @let (low, high) = (
                        paid.iter().copied().fold(f64::MAX, f64::min),
                        paid.iter().copied().fold(0.0, f64::max),
                    );
                    @let kind = match t.surface {
                        Surface::Terminal => "terminal",
                        Surface::Editor => "ide",
                        Surface::Both => "terminal|ide",
                        Surface::Cloud => "cloud",
                    };
                    article.tool-card id=(t.id.0) data-find="" data-kind=(kind) {
                        div.tool-top {
                            (tool_tile(&t.id, Tile::Large))
                            div { h2.display { (t.name.0) } p { (t.maker.0) } }
                        }
                        p.tool-price {
                            strong.display {
                                @if free { "Free" } @else if !paid.is_empty() { (money(low)) } @else { "Pay as you go" }
                            }
                            @if !paid.is_empty() {
                                span {
                                    @if free {
                                        "Paid plans run from "
                                        (money(low))
                                        " to "
                                        (money(high))
                                        " a month"
                                    } @else if low == high {
                                        "a month"
                                    } @else {
                                        "to "
                                        (money(high))
                                        " a month"
                                    }
                                }
                            } @else if !free {
                                span { "Billed by the API for what you use" }
                            }
                        }
                        p.tool-billing data-if="budget=0" hidden {
                            (if free {
                                "Free tier listed. Check usage limits and API charges."
                            } else if !paid.is_empty() {
                                "No free tier listed. Check the subscription and usage fees."
                            } else {
                                "Usage billed separately through the API."
                            })
                        }
                        @if let Some(s) = t.status { div.tool-sunset-banner { (s.0) } }
                        @if let Some(n) = t.note { p.tool-billing { (n.0) } }
                        dl {
                            dt { "Works in" }
                            dd { (t.surfaces.iter().map(|s| s.0).collect::<Vec<_>>().join(", ")) }
                            dt { "Uses" }
                            dd { @for (i, m) in t.models.iter().enumerate() { @if i > 0 { ", " } (model_link(m)) } }
                        }
                        details data-full {
                            summary { "Plans and limits" }
                            ul {
                                @for p in t.pricing.iter() {
                                    li {
                                        strong { (p.name.0) }
                                        b { @match p.monthly_usd { Some(v) => (money(v)), None => "By use" } }
                                        @if let Some(n) = p.note { span { (n.0) } }
                                    }
                                }
                            }
                            @if !t.limits.is_empty() { p { (disputed(&t.limits)) } }
                            p {
                                "Sources: "
                                @for (i, s) in t.sources.iter().filter_map(|k| source(k)).enumerate() {
                                    @if i > 0 { ", " }
                                    (out(&s.url, html! {(s.title.0)}))
                                }
                            }
                        }
                        @if let Some(to) = local_recipe(&t.id) {
                            a.text-link href=(to) { "Run it with a local model " (icon(Icon::ArrowRight, 14)) }
                        }
                    }
                }
            }
        }
    };
    Page {
        path: PATH.into(),
        title: "AI coding tools compared".into(),
        description: format!(
            "{} AI coding agents and CLIs compared: where each runs, what it costs, which models it uses and how its \
                rate limits work.",
            TOOLS.len()
        ),
        section: Section::Models,
        active: crate::coding::PATH,
        styles: &["tools"],
        terms: &[],
        tool: None,
        body,
    }
}
