//! Images, video and voice: one page that starts from what you want to make. Each pick comes from data/picks.json,
//! with its runner-up, the independent test behind it, where you can use it without code and what its API costs.
//! The four leaderboards behind the picks are drawn below, the picks lit.
use crate::{
    bits::{Tile, icon, out},
    board::{bars, label, score, value},
    frame::{Page, Section},
    icon::Icon,
    model::{lab_tile, path},
};
use facts::{BOARDS, MEDIA, MODELS, Makes, Media, Model, PICKS, Pick, board_source, source};
use maud::{Html, html};
use rules::{
    models::slug,
    words::{LABS, date},
};

pub const PATH: &str = "/make";

/// The jobs, in the order a newcomer meets them, each with the heading over its leaderboard.
const JOBS: [(&str, Makes, &str); 4] = [
    ("make-images", Makes::Images, "Which model makes the best images"),
    ("make-video", Makes::Video, "Which model makes the best video"),
    ("make-voice", Makes::Voice, "Which voice sounds the most natural"),
    (
        "make-transcripts",
        Makes::Transcripts,
        "Which model transcribes the most accurately",
    ),
];

/// What a board measures, in a line under its heading.
fn measures(makes: Makes) -> &'static str {
    match makes {
        Makes::Images => "People compare two images made from the same prompt without knowing which model made which.",
        Makes::Video => {
            "People compare two clips made from the same prompt, with sound, without knowing who made them."
        }
        Makes::Voice => "People compare two voices reading the same text without knowing which model made which.",
        Makes::Transcripts => {
            "The share of words each model gets wrong in real recordings, such as calls and meetings. Lower is better."
        }
    }
}

/// A pick as the page shows it: from data/media, or a model with its own page.
enum Named {
    Media(&'static Media),
    Model(&'static Model),
}

fn named(key: &str) -> Option<Named> {
    MEDIA
        .iter()
        .find(|m| m.id == key)
        .map(Named::Media)
        .or_else(|| MODELS.iter().find(|m| slug(&m.name) == key).map(Named::Model))
}

impl Named {
    fn name(&self) -> &'static str {
        match self {
            Named::Media(m) => m.name.0,
            Named::Model(m) => m.name.0,
        }
    }
    /// Where its name leads: its maker's page for it, or its page here.
    fn href(&self) -> Option<String> {
        match self {
            Named::Media(m) => m.sources.first().and_then(|k| source(k)).map(|s| s.url.0.into()),
            Named::Model(m) => Some(path(m)),
        }
    }
    fn outside(&self) -> bool {
        matches!(self, Named::Media(_))
    }
    fn tile(&self) -> Html {
        match self {
            Named::Media(m) if LABS.contains(&m.maker.0) => lab_tile(&m.maker, Tile::Large),
            Named::Media(m) => html! { span.brand-tile.letter-mark.lg aria-hidden="true" { (m.mark.0) } },
            Named::Model(m) => lab_tile(&m.lab, Tile::Large),
        }
    }
    fn link(&self, body: Html) -> Html {
        match (self.href(), self.outside()) {
            (Some(h), true) => out(&h, body),
            (Some(h), false) => html! { a href=(h) { (body) } },
            (None, _) => body,
        }
    }
}

/// Where you can use a model without writing code.
fn apps(m: &Media) -> String {
    if m.apps.is_empty() {
        "Its API only".into()
    } else {
        m.apps.iter().map(|a| a.0).collect::<Vec<_>>().join("; ")
    }
}

/// Where a pick's evidence lives, and when it was decided.
fn evidence(p: &Pick) -> Html {
    let page = p.source.and_then(|k| board_source(&k));
    html! {
        p.coding-source {
            @if let Some(s) = page { "From " (out(&s.url, html! { (s.title.0) })) ". " }
            @if let Some(day) = p.decided { "Picked on " (date(&day)) "." }
        }
    }
}

fn pick_card(p: &'static Pick) -> Html {
    let (Some(ours), Some(why)) = (p.pick, p.why) else {
        return html! {};
    };
    let Some(first) = named(&ours) else {
        return html! {};
    };
    let on = p.board.and_then(|k| BOARDS.iter().find(|b| b.board == k));
    let runner = p
        .runner_up
        .and_then(|k| Some((named(&k)?, on.and_then(|b| score(b, &k)))));
    let facts = match &first {
        Named::Media(m) => Some(m),
        Named::Model(_) => None,
    };
    html! {
        article.coding-pick id=(p.job.0) {
            h2.coding-job { (p.label.0) }
            div.coding-winner {
                (first.tile())
                div {
                    small { "Our pick" }
                    strong.display { (first.link(html! { (first.name()) })) }
                }
                @if let Some((b, s)) = on.and_then(|b| Some((b, score(b, &ours)?))) {
                    b.coding-score {
                        (value(b, s))
                        small { @if b.lower_is_better { "words wrong" } @else { "score" } }
                    }
                }
            }
            p.coding-why { (why.0) }
            @if let Some(m) = facts {
                dl.make-facts {
                    dt { "Use it in" }
                    dd { (apps(m)) }
                    dt { "Price" }
                    dd { (m.cost.0) }
                }
            }
            @if let Some((r, s)) = runner {
                p.coding-runner {
                    "Runner-up: "
                    (r.link(html! { (r.name()) }))
                    @if let (Some(s), Some(b)) = (s, on) { ", " (value(b, s)) }
                }
            }
            @if let Some(also) = p.also { p.coding-also { (also.0) } }
            (evidence(p))
        }
    }
}

fn job(id: &str) -> Option<&'static Pick> {
    PICKS.iter().find(|p| p.job == id)
}

/// How an entry on a board is named: by its page here or its maker's, or by the board's own name for it.
fn entry_name(b: &'static facts::Board, key: &str) -> (String, Option<String>) {
    match named(key) {
        Some(n) if !n.outside() => (n.name().into(), n.href()),
        Some(n) => (n.name().into(), None),
        None => (label(b, key).unwrap_or(key).into(), None),
    }
}

pub fn page() -> Page {
    let jobs: Vec<(&'static Pick, Makes, &str)> = JOBS
        .iter()
        .filter_map(|(id, makes, heading)| Some((job(id)?, *makes, *heading)))
        .collect();
    let body = html! {
        section.page-hero {
            div.container {
                h1.page-title { "Make images, video and voice" }
                p.page-lead {
                    "Start with what you want to make. Each pick comes from an independent test, names a runner-up, "
                    "and says where you can use it without writing code."
                }
                nav.coding-jump aria-label="Jump to a pick" {
                    @for (p, _, _) in &jobs { a.chip href={ "#" (p.job.0) } { (p.label.0) } }
                }
            }
        }
        div.container {
            div.coding-picks {
                @for (p, _, _) in &jobs { (pick_card(p)) }
            }
            @for (p, makes, heading) in &jobs {
                @if let Some(b) = p.board.and_then(|k| BOARDS.iter().find(|b| b.board == k)) {
                    @let id = ["h-", p.job.0].concat();
                    section.band aria-labelledby=(id) {
                        div.section-head {
                            div {
                                h2 id=(id) { (heading) }
                                p { (measures(*makes)) }
                            }
                        }
                        (bars(b, &[p.pick.map_or("", |k| k.0)], |k| entry_name(b, k)))
                    }
                }
            }
            nav.coding-more aria-label="More on making things with AI" {
                @for (to, name, note) in [
                    ("/models/specialist-models", "Specialist models", "Models built for one job"),
                    ("/apps", "All plans", "Every plan of the AI apps, side by side"),
                    ("/benchmarks", "Benchmarks", "Results the labs published themselves"),
                ] {
                    a href=(to) { strong { (name) } span { (note) } }
                }
            }
            p.page-note {
                "Prices are each maker’s own where it publishes them. Where it doesn’t, the card says the price is "
                "Artificial Analysis’s. These models change every few weeks, so each card links the pages we read. "
                a href="/methods" { "How we pick " (icon(Icon::ArrowRight, 14)) }
            }
        }
    };
    Page {
        path: PATH.into(),
        title: "The best AI for images, video and voice".into(),
        description: "The best AI model for making images, making video, turning text into speech and turning speech \
            into text, each with a runner-up, where you can use it and what it costs."
            .into(),
        section: Section::Models,
        active: "",
        styles: &["coding", "cards", "make"],
        terms: &[],
        tool: None,
        body,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_job_has_a_pick_that_is_on_its_board() {
        for (id, _, _) in JOBS {
            let p = job(id).unwrap_or_else(|| panic!("{id} isn't in data/picks.json"));
            let ours = p.pick.expect("a pick");
            let b = BOARDS.iter().find(|b| Some(b.board) == p.board).expect("a board");
            assert!(score(b, &ours).is_some(), "{id}: {ours} isn't on {}", b.board);
            assert!(
                named(&ours).is_some(),
                "{id}: {ours} isn't in data/media or data/models"
            );
        }
    }

    #[test]
    fn an_error_rate_reads_as_a_share_of_words() {
        let at = |id: &str| BOARDS.iter().find(|b| b.board == id).unwrap();
        assert_eq!(value(at("aa-transcription"), 2.0), "2.00%");
        assert_eq!(value(at("aa-image"), 1266.0), "1,266");
    }
}
