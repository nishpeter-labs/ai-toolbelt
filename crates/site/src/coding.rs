//! AI for coding: one page that starts from what you want to make. Each pick comes from data/picks.json, with its
//! runner-up, the test behind it and the day it was decided, and the two leaderboards behind the picks are drawn below.
use crate::{
    bits::{Tile, icon, out},
    builders,
    frame::{Page, Section},
    icon::Icon,
    model::{lab_tile, path},
    tools_page::{self, tool_tile},
};
use facts::{BOARDS, BUILDERS, Board, MODELS, Model, Of, PICKS, Pick, SHORTLISTS, TOOLS, board_source, source};
use maud::{Html, html};
use rules::{
    models::slug,
    words::{date, trim},
};

pub const PATH: &str = "/coding";

/// The jobs shown as picks, in the order a newcomer meets them.
const JOBS: [&str; 4] = ["coding-agent", "coding-free", "app-builder", "frontend"];
/// Entries drawn on each leaderboard.
const SHOWN: usize = 10;

/// What a pick names, as the page shows it: its name, its page on the site and its tile.
struct Named {
    name: String,
    href: String,
    tile: Html,
}

fn model_by_slug(key: &str) -> Option<&'static Model> {
    MODELS.iter().find(|m| slug(&m.name) == key)
}

fn named(of: Option<Of>, key: &str) -> Option<Named> {
    match of.unwrap_or(Of::Model) {
        Of::Model => model_by_slug(key).map(|m| Named {
            name: m.name.0.into(),
            href: path(m),
            tile: lab_tile(&m.lab, Tile::Large),
        }),
        Of::ToolModel => {
            let (tool, model) = key.split_once('/')?;
            let t = TOOLS.iter().find(|t| t.id == tool)?;
            let m = model_by_slug(model)?;
            Some(Named {
                name: [t.name.0.split(" (").next()?, " with ", m.name.0].concat(),
                href: [tools_page::PATH, "#", t.id.0].concat(),
                tile: tool_tile(&t.id, Tile::Large),
            })
        }
        Of::Builder => BUILDERS.iter().find(|b| b.id == key).map(|b| Named {
            name: b.name.0.into(),
            href: [builders::PATH, "#", b.id.0].concat(),
            tile: builders::mark(b),
        }),
    }
}

/// The leaderboard behind a pick: the one it watches, or the one it cites when it was picked by hand.
fn board(p: &Pick) -> Option<&'static Board> {
    let key = p.board.or(p.source)?;
    BOARDS.iter().find(|b| b.board == key)
}
fn score(b: &Board, key: &str) -> Option<f64> {
    b.scores.iter().find(|(k, _)| *k == *key).map(|(_, s)| *s)
}

/// Where a pick's evidence lives, and when it was read or decided.
fn evidence(p: &Pick) -> Html {
    let page = p.source.and_then(|k| board_source(&k).or_else(|| source(&k)));
    html! {
        p.coding-source {
            @if let Some(s) = page { "From " (out(&s.url, html! { (s.title.0) })) ". " }
            @if let Some(day) = p.decided { "Picked on " (date(&day)) "." }
        }
    }
}

fn pick_card(p: &'static Pick, go: &str) -> Html {
    let (Some(ours), Some(why)) = (p.pick, p.why) else {
        return html! {};
    };
    let Some(first) = named(p.of, &ours) else {
        return html! {};
    };
    let on = board(p);
    let runner = p
        .runner_up
        .and_then(|k| Some((named(p.of, &k)?, on.and_then(|b| score(b, &k)))));
    html! {
        article.coding-pick id=(p.job.0) {
            h2.coding-job { (p.label.0) }
            div.coding-winner {
                (first.tile)
                div {
                    small { "Our pick" }
                    strong.display { a href=(first.href) { (first.name) } }
                }
                @if let Some(s) = on.and_then(|b| score(b, &ours)) {
                    b.coding-score { (trim(s)) small { "score" } }
                }
            }
            p.coding-why { (why.0) }
            @if let Some((r, s)) = runner {
                p.coding-runner {
                    "Runner-up: "
                    a href=(r.href) { (r.name) }
                    @if let Some(s) = s { ", " (trim(s)) }
                }
            }
            @if let Some(also) = p.also { p.coding-also { (also.0) } }
            (evidence(p))
            a.text-link href=(first.href) { (go) " " (icon(Icon::ArrowRight, 14)) }
        }
    }
}

/// The coding shortlist, for people who call a model through its API from their own tools.
fn shortlist_card() -> Html {
    let Some(t) = SHORTLISTS.iter().find(|t| t.id == "coding") else {
        return html! {};
    };
    let models: Vec<&Model> = t
        .models
        .iter()
        .filter_map(|id| MODELS.iter().find(|m| m.id == *id))
        .collect();
    let [first, second, ..] = models.as_slice() else {
        return html! {};
    };
    html! {
        article.coding-pick #api-model {
            h2.coding-job { "Use a model through its API" }
            div.coding-winner {
                (lab_tile(&first.lab, Tile::Large))
                div { small { "Start with" } strong.display { a href=(path(first)) { (first.name.0) } } }
            }
            p.coding-why {
                (t.lead.0)
                " These two lead our shortlist for calling a model from your own code or tools."
            }
            p.coding-runner { "Then try " a href=(path(second)) { (second.name.0) } }
            a.text-link href={ "/best/" (t.id.0) } { "See the coding shortlist " (icon(Icon::ArrowRight, 14)) }
        }
    }
}

/// Your own computer: the answer depends on its memory, so the page that knows it answers.
fn local_card() -> Html {
    html! {
        article.coding-pick #local {
            h2.coding-job { "Run a model on your own computer" }
            p.coding-why {
                "Which coding model runs well depends on how much memory your computer has. Tell us yours and we’ll "
                "match one to it, with the steps to connect it to a coding tool."
            }
            a.text-link href="/local?task=coding" { "Find one that fits " (icon(Icon::ArrowRight, 14)) }
        }
    }
}

/// A leaderboard's top entries as bars, the picks lit. Bars start from just below the last one shown, so the gaps
/// that decide a pick are visible; the numbers are the board's own.
fn bars(b: &Board, lit: &[&str], name: impl Fn(&str) -> (String, Option<String>)) -> Html {
    let shown = &b.scores[..b.scores.len().min(SHOWN)];
    let top = shown.iter().map(|(_, s)| *s).fold(f64::MIN, f64::max);
    let low = shown.iter().map(|(_, s)| *s).fold(f64::MAX, f64::min);
    let floor = low - (top - low) / 6.0;
    let page = board_source(&b.source);
    html! {
        figure.coding-board {
            ol {
                @for (key, s) in shown {
                    @let (label, href) = name(key);
                    li.is-lit[lit.contains(&key.0)] {
                        span.coding-bar-name {
                            @if let Some(h) = href { a href=(h) { (label) } } @else { (label) }
                        }
                        span.coding-bar style={ "--w:" (trim((s - floor) / (top - floor) * 100.0)) "%" } {
                            b { (trim(*s)) }
                        }
                    }
                }
            }
            figcaption {
                @if let Some(s) = page { (out(&s.url, html! { (s.title.0) })) } @else { (b.name.0) }
                ", read "
                (date(&b.read))
                ". Higher is better."
            }
        }
    }
}

fn job(id: &str) -> Option<&'static Pick> {
    PICKS.iter().find(|p| p.job == id)
}

pub fn page() -> Page {
    let picks: Vec<&'static Pick> = JOBS.iter().filter_map(|j| job(j)).collect();
    let go = |p: &Pick| match p.of.unwrap_or(Of::Model) {
        Of::ToolModel => "See the tool",
        Of::Builder => "Compare app builders",
        Of::Model => "See the model",
    };
    let lit = |id: &str| job(id).and_then(|p| p.pick).map(|k| k.0);
    let agents = BOARDS.iter().find(|b| b.board == "aa-coding-agents");
    let webdev = BOARDS.iter().find(|b| b.board == "arena-webdev");
    let body = html! {
        section.page-hero {
            div.container {
                h1.page-title { "Coding with AI" }
                p.page-lead {
                    "Start with what you want to make. Each pick names a runner-up, the test behind it and the day "
                    "we chose it."
                }
                nav.coding-jump aria-label="Jump to a pick" {
                    @for p in &picks { a.chip href={ "#" (p.job.0) } { (p.label.0) } }
                    a.chip href="#api-model" { "Use a model through its API" }
                    a.chip href="#local" { "Run it yourself" }
                }
            }
        }
        div.container {
            div.coding-picks {
                @for p in &picks { (pick_card(p, go(p))) }
                (shortlist_card())
                (local_card())
            }
            @if let Some(b) = agents {
                section.band aria-labelledby="h-agents" {
                    div.section-head {
                        div {
                            h2 #h-agents { "Coding tools, tested on real work" }
                            p {
                                "Each tool runs with one model on the same software tasks. The tool matters as much "
                                "as the model, so a model can score differently in another tool."
                            }
                        }
                        a.text-link href=(tools_page::PATH) { "Compare coding tools " (icon(Icon::ArrowRight, 14)) }
                    }
                    (bars(b, &[lit("coding-agent").unwrap_or(""), lit("coding-free").unwrap_or("")], |k| {
                        let label = b.labels.iter().find(|(x, _)| *x == *k).map_or(k, |(_, l)| l.0);
                        let tool = k.split_once('/').and_then(|(t, _)| TOOLS.iter().find(|x| x.id == t));
                        (label.into(), tool.map(|t| [tools_page::PATH, "#", t.id.0].concat()))
                    }))
                }
            }
            @if let Some(b) = webdev {
                section.band aria-labelledby="h-webdev" {
                    div.section-head {
                        div {
                            h2 #h-webdev { "Which model builds the best web page" }
                            p {
                                "People compare two pages built from the same request without knowing which model "
                                "made which."
                            }
                        }
                        a.text-link href="/best/coding" { "See the coding shortlist " (icon(Icon::ArrowRight, 14)) }
                    }
                    (bars(b, &[lit("frontend").unwrap_or("")], |k| match model_by_slug(k) {
                        Some(m) => (m.name.0.into(), Some(path(m))),
                        None => (k.into(), None),
                    }))
                }
            }
            nav.coding-more aria-label="More for coding" {
                @for (to, name, note) in [
                    (tools_page::PATH, "Coding tools", "Where each runs and what it costs"),
                    (builders::PATH, "App builders", "Build an app from a chat, priced in dollars"),
                    ("/best/coding", "Coding models", "Our shortlist for calling a model yourself"),
                    ("/local?task=coding", "On your computer", "A coding model that fits your memory"),
                ] {
                    a href=(to) { strong { (name) } span { (note) } }
                }
            }
        }
    };
    Page {
        path: PATH.into(),
        title: "AI for coding: the best tools, models and app builders".into(),
        description: "The best AI coding tool, free start, app builder and front-end model, each with a runner-up and \
            the independent test behind it."
            .into(),
        section: Section::Models,
        active: "",
        styles: &["coding", "cards"],
        terms: &[],
        tool: None,
        body,
    }
}
