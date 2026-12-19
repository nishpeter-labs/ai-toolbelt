//! The small pieces pages share.
use crate::{
    frame::{REPO, SITE},
    icon::Icon,
    logo::logo,
};
use maud::{Html, html};

/// A line icon. Decorative: the words beside it carry the meaning.
///
/// This and [`icon_with`] are inlined so each call looks up its own icon, and a tool carries only the icons it
/// draws instead of all of them. The drawing itself is shared.
#[allow(clippy::inline_always, reason = "looking up a constant icon where it's used drops the unused ones")]
#[inline(always)]
pub fn icon(icon: Icon, size: u32) -> Html {
    line_icon(icon.shapes(), size, "", "2")
}
#[allow(clippy::inline_always, reason = "looking up a constant icon where it's used drops the unused ones")]
#[inline(always)]
pub fn icon_with(icon: Icon, size: u32, class: &str, stroke: &str) -> Html {
    line_icon(icon.shapes(), size, class, stroke)
}
fn line_icon(shapes: &'static str, size: u32, class: &str, stroke: &str) -> Html {
    html! {
        svg
            class=[(!class.is_empty()).then_some(class)]
            width=(size)
            height=(size)
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width=(stroke)
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true" {
            (raw(shapes))
        }
    }
}

/// Markup of our own, put on the page as it is.
pub const fn raw(html: &'static str) -> Html {
    Html::from_already_escaped_const(html)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tile {
    Small,
    Medium,
    Large,
}
const fn brand(id: &str) -> (&'static str, &'static str) {
    match id.as_bytes() {
        b"chatgpt" => ("openai", "#0F8A6B"),
        b"claude" => ("claude", "#CC623F"),
        b"gemini" => ("gemini", "#2563EB"),
        b"grok" => ("grok", "currentColor"),
        b"copilot" => ("copilot", "#6355D8"),
        b"meta-ai" => ("metaai", "#0866FF"),
        b"perplexity" => ("perplexity", "#1F7F8C"),
        _ => ("", "currentColor"),
    }
}
/// An app's icon on its tile.
pub fn app_tile(id: &str, size: Tile) -> Html {
    let (name, color) = brand(id);
    tile(name, color, size)
}
pub fn tile(name: &str, color: &str, size: Tile) -> Html {
    html! {
        span
            class={ "brand-tile" (match size {Tile::Small => " sm", Tile::Medium => "", Tile::Large => " lg"}) }
            style={ "color:" (color) }
            aria-hidden="true" {
            svg viewBox="0 0 24 24" fill="currentColor" fill-rule="evenodd" { (raw(logo(name))) }
        }
    }
}

/// The logo's three layers as an object. With an icon it stands for a task; without one it's the logo itself.
pub fn stack(layers: [&str; 3], top: Option<Icon>) -> Html {
    let turned = matches!(top, Some(Icon::Search | Icon::Code));
    html! {
        span.tool-art aria-hidden="true" {
            span.facets {
                span class={ "layer " (layers[0]) } {}
                span class={ "layer " (layers[1]) } {}
                span class={ "layer " (layers[2]) } {
                    @match top {
                        Some(i) => (icon_with(i, 24, if turned {"turned"} else {""}, "2.1")),
                        None => span.stamp { i {} },
                    }
                }
            }
        }
    }
}
pub fn task_art(task: &str) -> Html {
    let (icon, layers) = match task {
        "writing" => (Icon::Pencil, ["stone", "jade", "carbon"]),
        "learning" => (Icon::BookOpen, ["carbon", "stone", "jade"]),
        "search" => (Icon::Search, ["jade", "carbon", "stone"]),
        "coding" => (Icon::Code, ["stone", "stone", "carbon"]),
        "images" => (Icon::Image, ["jade", "stone", "carbon"]),
        "work" => (Icon::FileText, ["carbon", "jade", "stone"]),
        "planning" => (Icon::CalendarDays, ["stone", "carbon", "jade"]),
        _ => (Icon::MessageCircle, ["jade", "jade", "carbon"]),
    };
    stack(layers, Some(icon))
}

/// A word with a definition one tap away. The definition is a popover at the end of the page (`frame::terms`).
pub fn term(id: &str, words: &str) -> Html {
    html! { button.gl-btn type="button" popovertarget={ "term-" (id) } { (words) } }
}

/// Text made safe for an address.
pub fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for b in text.bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'*' => out.push(b as char),
            b' ' => out.push('+'),
            _ => {
                out.push('%');
                for n in [b >> 4, b & 15] {
                    out.push(b"0123456789ABCDEF"[n as usize] as char);
                }
            }
        }
    }
    out
}
pub fn decode(text: &str) -> String {
    let mut bytes = text.bytes();
    let mut out = Vec::with_capacity(text.len());
    let hex = |b: Option<u8>| b.and_then(|b| (b as char).to_digit(16)).unwrap_or(0) as u8;
    while let Some(b) = bytes.next() {
        out.push(match b {
            b'+' => b' ',
            b'%' => hex(bytes.next()) << 4 | hex(bytes.next()),
            b => b,
        });
    }
    String::from_utf8_lossy(&out).into_owned()
}
/// The settings in an address: "job=writing&budget=20".
pub fn settings(query: &str) -> Vec<(String, String)> {
    query
        .trim_start_matches('?')
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            (decode(k), decode(v))
        })
        .collect()
}
/// An address with settings, or the plain one when there are none.
pub fn address(path: &str, query: &str) -> String {
    if query.is_empty() {
        path.into()
    } else {
        [path, "?", query].concat()
    }
}

/// A long table behind one tap. Its content is always in the page; it opens for anyone who chose "Always show
/// full details", and for a link straight to it.
pub fn fold(id: Option<&str>, lead: Option<Icon>, title: &str, note: &str, body: Html) -> Html {
    fold_with(id, lead.map(|i| icon(i, 20)).unwrap_or_default(), title, note, body)
}
pub fn fold_with(id: Option<&str>, lead: Html, title: &str, note: &str, body: Html) -> Html {
    html! {
        details.full-details id=[id] {
            summary {
                (lead)
                span { strong { (title) } @if !note.is_empty() { small { (note) } } }
                (icon(Icon::ChevronDown, 20))
            }
            div { (body) }
        }
    }
}
/// A link that leaves the site, in a new tab.
pub fn out(url: &str, body: Html) -> Html {
    html! { a href=(url) target="_blank" rel="noopener noreferrer" { (body) } }
}
/// Opens a form on GitHub with this page's address filled in (.github/ISSUE_TEMPLATE/wrong-fact.yml).
pub fn report(path: &str) -> Html {
    let form = [REPO, "/issues/new?template=wrong-fact.yml&page=", SITE, path].concat();
    out(&form, html! { "Report a mistake" })
}
/// "Sources disagree" before text that says so.
pub fn disputed(text: &str) -> Html {
    let lower = text.to_ascii_lowercase();
    if !lower.split(|c: char| !c.is_ascii_alphabetic()).any(|w| w == "disagree") {
        return html! { (text) };
    }
    let clean = match lower.find(" (sources disagree)") {
        Some(at) => [&text[..at], &text[at + 19..]].concat(),
        None => text.into(),
    };
    html! { span.pill.pill-amber style="margin-right:6px" { "Sources disagree" } (clean) }
}
/// A day, for people and for machines.
pub fn day(iso: &str, words: String) -> Html {
    html! { time datetime=(iso) { (words) } }
}

/// Credit for the independent scores, beside the scores themselves.
pub fn credit() -> Html {
    html! {
        span.score-credit {
            "Scores: "
            a href="https://artificialanalysis.ai/" target="_blank" rel="noopener noreferrer" { "Artificial Analysis" }
        }
    }
}
