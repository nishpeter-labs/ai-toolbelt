//! The small pieces the Local AI pages share.
use crate::{bits::icon, icon::Icon, marks::wide};
use facts::{DATES, Device, Hardware, LOCAL_SOURCES, MachineKind, Offer, OfferKind, PRESETS, Pool, Status};
use maud::{Html, html};
use rules::{
    local::{Fit, Machine, gb, length},
    say,
    words::{fixed, grouped, reviewed_on},
};

/// One letter for a single-word name, two for a multi-word one: "Jan" is J, "Thinking Machines" is TM.
pub fn initials(name: &str) -> String {
    let clean: String = {
        let mut out = String::new();
        let mut skip = false;
        for c in name.chars() {
            if c == '(' {
                skip = true;
            } else if c == ')' {
                skip = false;
            } else if !skip {
                out.push(c);
            }
        }
        out
    };
    let words: Vec<&str> = clean
        .split(|c: char| c.is_whitespace() || c == '/' || c == '+')
        .filter(|w| w.chars().any(|c| c.is_ascii_alphanumeric()))
        .collect();
    match words[..] {
        [a, b, ..] => [a.chars().next(), b.chars().next()]
            .into_iter()
            .flatten()
            .collect::<String>()
            .to_ascii_uppercase(),
        [a] => a
            .chars()
            .next()
            .map_or("?".into(), |c| c.to_ascii_uppercase().to_string()),
        [] => "?".into(),
    }
}
/// A brand tile: the maker's mark, or its initials when there is no usable mark. The name is always written beside it.
pub fn local_mark(mark: &str, name: &str, size: &str) -> Html {
    html! {
        span
            class={
                "brand-tile local-mark"
                @if size != "md" { " " (size) }
                @if !mark.is_empty() && wide(mark) { " is-wide" }
            }
            aria-hidden="true" {
            @if mark.is_empty() {
                span.local-mark-initials { (initials(name)) }
            } @else {
                i.local-mark-img style={ "--mark:url(/local-marks/" (mark) ")" } {}
            }
        }
    }
}
/// Mark and name inline: "[mark] Qwen".
pub fn local_brand(mark: &str, name: &str) -> Html {
    html! { span.local-brand { (local_mark(mark, name, "xs")) span { (name) } } }
}

pub fn badge(f: Fit) -> Html {
    html! {
        span
            class={
                "pill fit-badge"
                (match f {
                    Fit::Verified | Fit::Estimated => " pill-emerald",
                    Fit::Tight | Fit::Exceeds => " pill-amber",
                    Fit::Unknown => " pill-sky",
                    Fit::Setup => "",
                })
            } {
            (f.label())
        }
    }
}
pub fn evidence(status: Status, note: Option<&str>) -> Html {
    let (class, label) = match status {
        Status::Confirmed => ("pill pill-emerald", "Confirmed"),
        Status::Community => ("pill pill-emerald", "Community run"),
        Status::Vendor => ("pill pill-sky", "Vendor figure"),
        Status::Snapshot => ("pill", "Dated snapshot"),
        Status::Estimate => ("pill", "Our estimate"),
        Status::Unresolved => ("pill pill-amber", "Unresolved"),
        Status::Watchlist => ("pill", "Watchlist"),
    };
    html! { span class=(class) title=[note] { (label) } }
}
pub fn usd(v: f64) -> String {
    if v.fract() == 0.0 {
        say!("$", grouped(v as u64))
    } else {
        say!("$", fixed(v, 2))
    }
}
/// A machine's price, what kind of price it is, and where it came from.
pub fn offer_cell(o: &Offer, compact: bool) -> Html {
    let Some(v) = o.usd else {
        return html! { span.offer-cell { span.offer-none { (o.label.0) } } };
    };
    let word = match o.kind {
        OfferKind::Store => "Maker’s store",
        OfferKind::Retailer => "Retailer",
        OfferKind::Msrp => "Launch price",
        OfferKind::Reported => "Reported",
        OfferKind::Converted => "Converted",
        OfferKind::None => "",
    };
    let src = o.src.and_then(|k| facts::local_source(&k));
    html! {
        span.offer-cell title={ (o.label.0) @if let Some(n) = o.note { ". " (n.0) } } {
            b.mono { (usd(v)) }
            @if !compact {
                small {
                    (word)
                    @if o.kind == OfferKind::Converted { " from C$" }
                    @if let Some(s) = src {
                        ", "
                        a
                            href=(s.url.0)
                            target="_blank"
                            rel="noopener noreferrer"
                            aria-label={ "Source: " (o.label.0) } {
                            "source"
                        }
                    }
                }
            }
        }
    }
}
fn log_at(v: f64, min: f64, max: f64) -> f64 {
    (v.ln() - min.ln()) / (max.ln() - min.ln())
}
pub fn pct(v: f64) -> String {
    say!(fixed(v.clamp(0.0, 1.0) * 100.0, 2).replace(',', ""), "%")
}
/// Memory on one scale for every Local AI page, so bars can be compared from page to page. `need` marks what a model
/// takes.
pub fn memory_track(gb_: f64, need: Option<f64>) -> Html {
    let at = |g: f64| log_at(g.max(2.0), 2.0, 640.0);
    html! {
        span.mem-track aria-hidden="true" {
            i style={ "width:" (pct(at(gb_))) } {}
            @if let Some(n) = need { b style={ "left:" (pct(at(n))) } {} }
        }
    }
}
/// How much of the memory a model would take, from none to all of it.
pub fn memory_share(share: f64) -> Html {
    html! {
        span
            class={ "mem-track is-share" @if share > 1.0 { " is-over" } @else if share > 0.9 { " is-tight" } }
            aria-hidden="true"
            style={ "--v:" (pct(share)) } {
            i style={ "width:" (pct(share)) } {}
        }
    }
}
/// The drawing that stands for a machine. Shapes are generic on purpose, not portraits of a product.
pub fn shape(h: &Hardware) -> &'static str {
    let c = h.category.to_ascii_lowercase();
    if h.kind == MachineKind::Gpu {
        "card"
    } else if c.contains("laptop") || c.contains("tablet") {
        "laptop"
    } else if c.contains("mini pc") || c.contains("strix halo workstation") {
        "mini"
    } else if c.contains("supercomputer") || c.contains("spark desktop") {
        "tower"
    } else {
        "desktop"
    }
}
include!(concat!(env!("OUT_DIR"), "/drawings.rs"));

pub fn device_art(shape: &str, small: bool) -> Html {
    html! {
        img
            class=(if small {"device-mark"} else {"device-art"})
            src=(drawing(shape))
            width="480"
            height="368"
            alt=""
            loading=[small.then_some("lazy")]
            decoding="async"
            fetchpriority="low";
    }
}
/// "64 GB" stays on one line.
pub fn keep_units(text: &str) -> String {
    text.replace(" GB", "\u{a0}GB").replace(" TB", "\u{a0}TB")
}
/// "2 × 32 GB VRAM + 128 GB system RAM"
pub fn pools(h: &Hardware) -> String {
    h.pools
        .iter()
        .map(|p| {
            say!(
                p.count.map_or(String::new(), |c| say!(grouped(c.into()), " × ")),
                gb(p.gb),
                " GB ",
                match p.kind {
                    Pool::Vram => "VRAM",
                    Pool::Unified => "unified",
                    Pool::System => "system RAM",
                }
            )
        })
        .collect::<Vec<_>>()
        .join(" + ")
}
/// What a person would name as the memory: a card's own, or everything a shared machine has.
pub fn installed(h: &Hardware) -> f64 {
    match h.pools.iter().find(|p| p.kind == Pool::Vram) {
        Some(v) if h.device == Device::Gpu => v.gb,
        _ => h.pools.iter().map(|p| p.gb * f64::from(p.count.unwrap_or(1))).sum(),
    }
}
/// The machine as the fit rules see it, when its memory is one pool.
pub fn machine(h: &Hardware) -> Option<Machine> {
    (!h.split_pools).then(|| Machine {
        device: h.device,
        gb: installed(h),
        reserve: None,
        preset: PRESETS.iter().find(|p| p.id == h.id),
    })
}
pub fn ctx_words(ctx: u32) -> String {
    say!(length(ctx), " tokens")
}
pub fn checked_line() -> Html {
    html! { span.mono.local-checked { "Research checked " (reviewed_on(&DATES.local)) ". US prices before tax." } }
}
pub fn fresh_line() -> Html {
    html! {
        p.local-fresh.mono {
            "Checked "
            (reviewed_on(&DATES.local))
            ". "
            a href="/methods#local-ai" { "How we estimate this" }
        }
    }
}
/// Questions and answers. Answers are in the page even while folded, so search engines read them.
pub fn qa_list(id: &str, title: &str, items: &[(String, String)]) -> Html {
    html! {
        section.band aria-labelledby=(id) {
            div.section-head { div { h2 id=(id) { (title) } } }
            div.local-faq { @for (q, a) in items { details { summary { (q) } p { (crate::local_page::rich(a)) } } } }
        }
    }
}
pub fn source_links(ids: &[&str], label: &str) -> Html {
    let mut seen: Vec<&str> = vec![];
    let list: Vec<_> = ids
        .iter()
        .filter(|k| {
            let fresh = !seen.contains(k);
            seen.push(k);
            fresh
        })
        .filter_map(|k| facts::local_source(k).map(|s| (*k, s)))
        .collect();
    if list.is_empty() {
        return html! {};
    }
    html! {
        p.local-sources {
            (label)
            ": "
            @for (i, (_, s)) in list.iter().enumerate() {
                @if i > 0 { " · " }
                a href=(s.url.0) target="_blank" rel="noopener noreferrer" { (s.title.0) }
            }
        }
    }
}
/// "I'm not sure what I have": short steps for finding the number to enter.
pub fn not_sure() -> Html {
    html! {
        details.local-notsure {
            summary { (icon(Icon::CircleQuestionMark, 14)) " I’m not sure what I have" }
            dl {
                dt { "Mac" }
                dd { "Apple menu → About This Mac. The “Memory” line is the number to pick." }
                dt { "Windows" }
                dd {
                    "Press Ctrl+Shift+Esc → Performance → GPU. “Dedicated GPU memory” is your graphics card’s VRAM. If "
                    "you only see “Shared GPU memory”, choose shared graphics and use the Memory tab’s total."
                }
                dt { "Linux" }
                dd {
                    "Run "
                    code { "nvidia-smi" }
                    " for an NVIDIA card’s memory, or "
                    code { "free -h" }
                    " for system memory."
                }
            }
        }
    }
}
pub fn _unused() -> usize {
    LOCAL_SOURCES.len()
}
