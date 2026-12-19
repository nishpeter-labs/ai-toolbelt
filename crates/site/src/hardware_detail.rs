//! One machine (`/local/hardware/…`): what it can run, how fast, and what it costs.
use crate::{
    bits::{icon, report},
    frame::{Page, Section},
    icon::Icon,
    local_answers::{machine_answer, machine_fits, model_of},
    local_kit::{
        badge, device_art, fresh_line, installed, keep_units, local_mark, machine, memory_share, pools, shape,
        source_links, usd,
    },
    local_page::rich,
    marks::lab_mark,
};
use facts::{HARDWARE, Hardware, LOCAL_MODELS, OfferKind};
use maud::html;
use rules::{
    local::{Pace, gb, speed},
    say,
};

/// Rows shown before "Show all". The rest are in the page, hidden.
pub const FIRST: usize = 8;
fn usable_of(h: &Hardware) -> Option<f64> {
    machine(h).map(|m| m.usable())
}
/// "Cheaper than 18 of 24". Lower is better for prices.
pub fn cheaper_than(value: f64, all: &[f64]) -> String {
    let others = all.len().saturating_sub(1);
    let beaten = all.iter().filter(|v| **v > value).count();
    if beaten == others {
        say!("Cheapest of ", all.len().to_string())
    } else if beaten > 0 {
        say!("Cheaper than ", beaten.to_string(), " of ", others.to_string())
    } else {
        say!("Highest of ", all.len().to_string())
    }
}
fn pool_text(h: &Hardware) -> String {
    pools(h).replace(" unified", " unified memory")
}

pub fn page(h: &'static Hardware) -> Page {
    let fits = machine_fits(h);
    let pc = machine(h);
    let usable = pc.map(|m| m.usable());
    let per_gb = h.offer.usd.zip(usable).map(|(p, u)| p / u);
    let all_usable: Vec<f64> = HARDWARE.iter().filter_map(usable_of).collect();
    let all_speed: Vec<f64> = HARDWARE.iter().filter_map(|x| x.bandwidth_gbs).collect();
    let all_price: Vec<f64> = HARDWARE.iter().filter_map(|x| x.offer.usd).collect();
    let all_per: Vec<f64> = HARDWARE
        .iter()
        .filter_map(|x| x.offer.usd.zip(usable_of(x)).map(|(p, u)| p / u))
        .collect();
    let kind = match h.offer.kind {
        OfferKind::Store => "Maker’s store",
        OfferKind::Retailer => "Retailer",
        OfferKind::Msrp => "Launch price",
        OfferKind::Reported => "Reported",
        OfferKind::Converted => "Converted from C$",
        OfferKind::None => "",
    };
    let src = h.offer.src.and_then(|k| facts::local_source(&k));
    let picker = say!(
        "/local?pc=",
        h.device.word(),
        "&mem=",
        gb(installed(h)).replace(',', ""),
        if h.split_pools {
            String::new()
        } else {
            say!("&hw=", h.id.0)
        }
    );
    let mut sources: Vec<&str> = h.offer.src.iter().map(|s| s.0).collect();
    if let Some(u) = h.usable_gb {
        sources.push(u.src.0);
    }
    sources.extend(h.sources.iter().map(|s| s.0));
    let body = html! {
        section.page-hero {
            div.container {
                a.text-link.model-back href="/local/hardware" { (icon(Icon::ArrowLeft, 14)) " All hardware" }
                div.hero-split {
                    div {
                        h1.page-title { "What AI can the " (keep_units(&h.name)) " run?" }
                        p.model-plain {
                            (if h.split_pools {
                                "What fits depends on how you set it up.".to_string()
                            } else if !fits.is_empty() {
                                say!(
                                    "It runs ",
                                    fits.len().to_string(),
                                    " of the ",
                                    LOCAL_MODELS.len().to_string(),
                                    " open models we track."
                                )
                            } else {
                                "None of the open models we track runs well on it.".into()
                            })
                        }
                        p.local-answer { (rich(&machine_answer(h))) }
                        div.model-actions {
                            a.btn.btn-primary href=(picker) { "Check a model on it " (icon(Icon::ArrowRight, 15)) }
                            a.btn href={ "/local/hardware?cmp=" (h.id.0) } { (icon(Icon::Scale, 15)) " Compare" }
                        }
                    }
                    div.hw-figure {
                        (device_art(shape(h), false))
                        @if let Some(u) = usable {
                            (crate::local::stack_art(
                                "machine",
                                installed(h),
                                u,
                                fits.first().map(|v| v.model.name.0),
                                fits.first().and_then(|v| v.range).map_or(0.0, |r| r.1),
                            ))
                        }
                    }
                }
                dl.hw-facts {
                    div {
                        dt { "US price" }
                        dd { @match h.offer.usd { Some(p) => (usd(p)), None => "—" } }
                        dd {
                            @match h.offer.usd {
                                Some(p) => { (cheaper_than(p, &all_price)) ". " (kind) },
                                None => (h.offer.label.0),
                            }
                            @if let Some(s) = src {
                                ", "
                                a href=(s.url.0) target="_blank" rel="noopener noreferrer" { "source" }
                            }
                        }
                    }
                    div {
                        dt { "Usable memory" }
                        dd { @match usable { Some(u) => { "~" (gb(u)) " GB" }, None => "Split" } }
                        dd {
                            @match usable {
                                Some(u) => {
                                    (if pc.and_then(|m| m.preset).and_then(|p| p.usable).is_some() {
                                        "The maker’s figure".to_string()
                                    } else {
                                        say!("Of ", gb(installed(h)), " GB")
                                    })
                                    ". More than "
                                    (all_usable.iter().filter(|v| **v < u).count())
                                    " of "
                                    (all_usable.len() - 1)
                                },
                                None => (pool_text(h)),
                            }
                        }
                    }
                    div {
                        dt { "Memory speed" }
                        dd { @match h.bandwidth_gbs { Some(b) => { (gb(b)) " GB/s" }, None => "—" } }
                        @if let Some(b) = h.bandwidth_gbs {
                            dd {
                                "Faster than "
                                (all_speed.iter().filter(|v| **v < b).count())
                                " of "
                                (all_speed.len() - 1)
                            }
                        }
                    }
                    div {
                        dt { "Price per usable GB" }
                        dd { @match per_gb { Some(p) => (usd(p.round())), None => "—" } }
                        @if let Some(p) = per_gb { dd { (cheaper_than(p, &all_per)) } }
                    }
                }
                p.local-hint {
                    (h.category.0)
                    " with "
                    (pool_text(h))
                    @if let Some(w) = h.watts { ", " (gb(w.value)) " W " (w.basis.0) }
                    "."
                    @if let Some(n) = h.offer.note { " " (n.0) }
                }
                (fresh_line())
            }
        }
        div.container {
            section.band aria-labelledby="h-fits" {
                div.section-head {
                    div {
                        h2 #h-fits { "Models that run on it" }
                        p {
                            "Biggest first, for a short chat (8K context) with a 3-bit or better build. The bar shows "
                            "how much of its usable memory each one takes. Speeds are estimates unless marked measured."
                        }
                    }
                }
                @if h.split_pools {
                    p.local-note {
                        (h.note.map_or(
                            "Its memory is split across pools, so what fits depends on how the model is spread across \
                                                                                            them.",
                            |n| n.0,
                        ))
                    }
                } @else if fits.is_empty() {
                    p.local-note {
                        "None of the models in our catalog runs well on it. Try a smaller build in the picker."
                    }
                } @else {
                    div.table-shell {
                        table.data-table.local-table.phone-rows.compact {
                            thead {
                                tr { th { "Model" } th.num { "Needs" } th { "Speed" } th { "Fit" } th { "Build" } }
                            }
                            tbody {
                                @for (i, v) in fits.iter().enumerate() {
                                    @let m = model_of(v.model);
                                    tr hidden[i >= FIRST] data-more[i >= FIRST] {
                                        td {
                                            div.directory-name {
                                                (local_mark(lab_mark(&m.lab), &m.lab, "sm"))
                                                div {
                                                    a href={ "/local/models/" (m.id.0) } { (m.name.0) }
                                                    small { (m.good_for.0) }
                                                }
                                            }
                                        }
                                        td.num.mono data-label="Needs" {
                                            @match v.range {
                                                Some((lo, hi)) => {
                                                    (gb(lo))
                                                    "–"
                                                    (gb(hi))
                                                    " GB"
                                                    @if let Some(u) = usable { (memory_share(hi / u)) }
                                                },
                                                None => "—",
                                            }
                                        }
                                        td data-label="Speed" {
                                            @if let Some(r) = v.run {
                                                span.mono { (gb(r.decode_tps)) " tokens/s, measured" }
                                            } @else if let Some(s) =
                                                v.build.and_then(|b| speed(v.model, b, h.bandwidth_gbs))
                                            {
                                                @let p = Pace::of(s.middle());
                                                span class={ "local-speed is-" (p.word()) } title=(s.words()) {
                                                    (p.label())
                                                    ", ~"
                                                    (s.words())
                                                }
                                            } @else {
                                                "—"
                                            }
                                        }
                                        td data-label="Fit" { (badge(v.fit)) }
                                        td.is-extra data-label="Build" {
                                            span.mono {
                                                (v.build.map_or("—", |b| b.ollama_tag.map_or(b.label.0, |t| t.0)))
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        @if fits.len() > FIRST {
                            button.show-all type="button" data-do="showall" { "Show all " (fits.len()) }
                        }
                    }
                }
                (source_links(&sources, "Sources"))
                p.local-sources { (report(&["/local/hardware/", &h.id].concat())) }
            }
        }
    };
    Page {
        path: say!("/local/hardware/", h.id.0),
        title: say!("What AI can the ", h.name.0, " run?"),
        description: say!(
            "Which open AI models run on the ",
            h.name.0,
            ": its usable memory, every model that fits, estimated speed and US price, from AI Toolbelt’s Local AI \
                catalog."
        ),
        section: Section::Local,
        active: "/local/hardware",
        styles: &["local", "title", "local-tables", "hardware", "memory", "device"],
        terms: &[],
        tool: None,
        body,
    }
}
pub fn all() -> Vec<Page> {
    HARDWARE.iter().map(page).collect()
}
