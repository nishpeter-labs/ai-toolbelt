//! Shortlists: the API models we'd try for each kind of work, in order.
use crate::{
    bits::{Tile, icon, stack},
    frame::{Page, Section},
    icon::Icon,
    model::{lab_tile, path},
    value_map::{Map, value_map},
};
use facts::{MODELS, Model, SHORTLISTS, Shortlist};
use maud::{Html, html};
use rules::{
    models::{is_new, price_at, sample_cost, score},
    review::on_hold,
    today,
    words::{fixed, price, rate},
};

fn art(id: &str) -> Html {
    let (i, layers) = match id {
        "everyday" => (Icon::MessageCircle, ["stone", "carbon", "jade"]),
        "coding" => (Icon::Code, ["stone", "stone", "carbon"]),
        "research" => (Icon::Search, ["jade", "carbon", "stone"]),
        "writing" => (Icon::Pencil, ["stone", "jade", "carbon"]),
        "documents" => (Icon::FileText, ["carbon", "jade", "stone"]),
        "agents" => (Icon::Bot, ["jade", "stone", "carbon"]),
        "volume" => (Icon::Layers, ["carbon", "stone", "jade"]),
        _ => (Icon::Image, ["jade", "jade", "carbon"]),
    };
    stack(layers, Some(i))
}
pub fn hold(t: &Shortlist) -> Option<&'static str> {
    on_hold(
        std::iter::once(["shortlist/", &t.id].concat().as_str()).chain(
            t.models
                .iter()
                .map(|m| ["rate/", m].concat())
                .collect::<Vec<_>>()
                .iter()
                .map(String::as_str),
        ),
    )
}
fn models_of(t: &Shortlist) -> Vec<&'static Model> {
    t.models
        .iter()
        .filter_map(|id| MODELS.iter().find(|m| m.id == *id))
        .collect()
}

/// A button that adds a model to the comparison, or takes it out.
pub fn compare_button(m: &Model) -> Html {
    html! {
        button.btn type="button" data-do="compare" data-id=(m.id.0) data-name=(m.name.0) aria-pressed="false" {
            (icon(Icon::GitCompareArrows, 15))
            " "
            span { "Compare" }
        }
    }
}

pub fn index() -> Page {
    let body = html! {
        section.page-hero {
            div.container {
                h1.page-title { "Model shortlists" }
                p.page-lead {
                    "Pick what you’re building to see the models we’d try, in order. For chat apps, "
                    a.text-link.inline-wrap-link href="/find" { "compare app plans" }
                    "."
                }
            }
        }
        div.container {
            div.guide-grid {
                @for t in SHORTLISTS.iter() {
                    @let held = hold(t);
                    @let models = if held.is_some() {vec![]} else {models_of(t)};
                    a href={ "/guide/" (t.id.0) } {
                        (art(&t.id))
                        h2.display { (t.name.0) }
                        p { (held.unwrap_or(&t.lead)) }
                        @if let Some(first) = models.first() {
                            span.guide-first {
                                (lab_tile(&first.lab, Tile::Medium))
                                span { small { "Start with" } strong { (first.name.0) } }
                                @if models.len() > 1 { em { "+" (models.len() - 1) } }
                            }
                        } @else {
                            span.guide-first { "Ranking under review" }
                        }
                    }
                }
            }
            p.guide-note {
                "We work from official specifications and Artificial Analysis benchmarks, and haven’t tested every "
                "model on each task. Running a model on your own computer? "
                a href="/local" { "See what fits" }
                "."
            }
        }
    };
    Page {
        path: "/guide".into(),
        title: "Best AI models by task".into(),
        description: format!(
            "Shortlists of the best API models for {} kinds of work, ranked on independent benchmarks and official \
                prices.",
            SHORTLISTS.len()
        ),
        section: Section::Models,
        active: "",
        styles: &["art", "guide", "map"],
        terms: &[],
        tool: None,
        body,
    }
}

pub fn page(t: &'static Shortlist) -> Page {
    let held = hold(t);
    let picks = models_of(t);
    let ids: Vec<&str> = if held.is_some() {
        vec![]
    } else {
        t.models.iter().map(|m| m.0).collect()
    };
    let facts = |m: &'static Model| {
        html! {
            dl {
                @if let Some(a) = score(m) { div { dt { "Score" } dd { (fixed(a.index, 1)) } } }
                @if let Some(c) = sample_cost(m, today()) { div { dt { "Sample request" } dd { (price(c)) } } }
                div {
                    dt { "Input and output, per 1M" }
                    dd {
                        @match price_at(m, today()) {
                            Some(p) => { (rate(p.input)) " and " (rate(p.output)) },
                            None => "No token price",
                        }
                    }
                }
            }
        }
    };
    let body = html! {
        section.page-hero {
            div.container {
                h1.page-title { "Best API models for " (t.name.to_lowercase()) }
                p.page-lead { (held.unwrap_or(&t.lead)) }
                nav.guide-switch aria-label="Switch shortlist" {
                    @for s in SHORTLISTS.iter() {
                        a.chip href={ "/guide/" (s.id.0) } aria-current=[(s.id == t.id).then_some("page")] {
                            (s.name.0)
                        }
                    }
                }
            }
        }
        div.container {
            ol.guide-picks {
                @for (i, m) in picks.iter().enumerate() {
                    li class={ "guide-pick" @if held.is_none() && i == 0 { " is-first" } } {
                        (lab_tile(&m.lab, Tile::Large))
                        div.guide-pick-name {
                            small {
                                @if held.is_some() {
                                    (m.lab.0)
                                } @else if i == 0 {
                                    "Start with"
                                } @else {
                                    (i + 1)
                                    ". If that doesn’t suit"
                                }
                            }
                            h2.display {
                                a href=(path(m)) { (m.name.0) }
                                @if is_new(m) { span.pill.pill-emerald { "New" } }
                            }
                        }
                        (facts(m))
                        p { (m.summary.0) @if held.is_none() && i == 0 { " " (t.advice.0) } }
                        div.guide-pick-side {
                            a class={ "btn" @if i == 0 { " btn-primary" } } href=(path(m)) {
                                "Model details "
                                (icon(Icon::ArrowRight, 15))
                            }
                            (compare_button(m))
                        }
                    }
                }
            }
            section.band aria-labelledby="h-place" {
                div.section-head {
                    div {
                        h2 #h-place { "Where they sit" }
                        p { "Higher is smarter, and further right costs more. The numbers match the list above." }
                    }
                    a.text-link href={ "/pro?task=" (t.id.0) } { "Explore on the map " (icon(Icon::ArrowRight, 14)) }
                }
                (value_map(&Map {focus: &ids, ..Map::default()}))
            }
        }
    };
    Page {
        path: ["/guide/", &t.id].concat(),
        title: ["Best API models for ", &t.name.to_lowercase()].concat(),
        description: held.map_or_else(|| [t.lead.0, " ", t.advice.0].concat(), String::from),
        section: Section::Models,
        active: "/guide",
        styles: &["guide", "map"],
        terms: &[],
        tool: None,
        body,
    }
}
