//! A page for each open model you can run yourself (`/local/models/…`).
use crate::{
    bits::{encode, fold_with, icon, icon_with, report, term},
    frame::{Page, Section},
    icon::Icon,
    local::Local,
    local_answers::{
        SHORT_CHAT, alternatives, fits_of, memory_hold, model_answer, model_faq, ollama_tag, runs_well, sized,
    },
    local_kit::{
        badge, checked_line, ctx_words, device_art, evidence, keep_units, local_brand, local_mark, machine,
        memory_share, offer_cell, qa_list, shape, source_links,
    },
    local_page::rich,
    marks::lab_mark,
};
use facts::{DATES, Device, HARDWARE, Input, LOCAL_MODELS, LocalModel, LocalTask, MachineKind, RUNS};
use maud::{Html, html};
use rules::{
    local::{Fit, Pace, SIZES, Verdict, gb, judge, length, runtime_name, speed, usable_run},
    say,
    words::date,
};

pub const DEVICES: [(Device, &str, &str); 4] = [
    (Device::Mac, "mac", "Mac"),
    (Device::Gpu, "gpu", "Graphics card"),
    (Device::Shared, "shared", "Shared"),
    (Device::Cpu, "cpu", "CPU only"),
];
pub const TASKS: [(LocalTask, &str); 6] = [
    (LocalTask::Chat, "Chat"),
    (LocalTask::Documents, "Documents"),
    (LocalTask::Coding, "Coding"),
    (LocalTask::Vision, "Images in"),
    (LocalTask::Agents, "Agents"),
    (LocalTask::Automation, "Automation"),
];
fn device_noun(d: Device) -> &'static str {
    match d {
        Device::Mac => "Mac",
        Device::Gpu => "graphics card",
        Device::Shared => "shared-memory PC",
        Device::Cpu => "PC without a graphics card",
    }
}
fn setup_url(model: &str, build: Option<&str>, query: &str) -> String {
    let mut q = say!("model=", model);
    if let Some(b) = build {
        q += &say!("&build=", b);
    }
    if !query.is_empty() {
        q += &say!("&from=", encode(query));
    }
    say!("/local/setup?", q)
}
fn moe(m: &LocalModel) -> bool {
    m.active_b.is_some() && m.active_b != m.total_b
}

/// The part of a model's page that follows the visitor's own computer, when they've saved one.
pub fn parts(m: &'static facts::Fits, l: &Local, shared: bool) -> Html {
    let pc = l.machine();
    let want = l.asked();
    let v = judge(m, &pc, &want);
    let tps = v.run.map(|r| r.decode_tps).or_else(|| {
        v.build
            .and_then(|b| speed(v.model, b, l.bandwidth()))
            .map(|s| s.middle())
    });
    let query = l.query();
    html! {
        template data-part="mine" {
            div.local-mine role="status" {
                (icon(Icon::MonitorCheck, 15))
                span {
                    (if l.is_example() {"Example"} else {"On your"})
                    " "
                    strong { (l.words()) }
                    @if shared { " · " (TASKS.iter().find(|t| t.0 == l.task()).map_or("", |t| t.1)) }
                }
                (badge(v.fit))
                @if v.fit.passes() {
                    @if let Some(t) = tps {
                        @let p = Pace::of(t);
                        span class={ "local-speed is-" (p.word()) } {
                            (p.label())
                            (if v.run.is_some() {", measured"} else {", est."})
                        }
                    }
                    a href=(setup_url(&m.id, v.build.map(|b| b.id.0), &query)) { "Set it up" }
                } @else {
                    span.local-mine-why { (v.reason(&pc, &want)) }
                }
                a.local-mine-change href={ "/local?" (query) } { "Change computer" }
            }
        }
        template data-part="check" {
            a.btn.btn-primary.is-wide href={ "/local?" (query) } { "See what else fits " (icon(Icon::ArrowRight, 15)) }
        }
    }
}

pub fn page(m: &'static LocalModel) -> Page {
    let f = fits_of(m);
    let ladders: Vec<(Device, Vec<(u32, Verdict)>)> = DEVICES
        .iter()
        .map(|(d, _, _)| {
            (
                *d,
                SIZES
                    .iter()
                    .map(|s| (*s, judge(f, &sized(*d, *s), &SHORT_CHAT)))
                    .collect(),
            )
        })
        .collect();
    let first_fit = |d: Device| {
        ladders
            .iter()
            .find(|l| l.0 == d)
            .and_then(|l| l.1.iter().find(|x| x.1.fit.passes()))
    };
    let runs: Vec<_> = RUNS
        .iter()
        .filter(|r| usable_run(r) && f.builds.iter().any(|b| b.id == r.build))
        .collect();
    let tag = ollama_tag(m);
    let (smaller, bigger) = alternatives(m);
    let mut machines: Vec<_> = HARDWARE
        .iter()
        .filter(|h| !h.split_pools && h.offer.usd.is_some())
        .filter_map(|h| {
            let v = judge(f, &machine(h)?, &SHORT_CHAT);
            runs_well(&v).then_some((h, v))
        })
        .collect();
    rules::sort(&mut machines, |a, b| {
        a.0.offer.usd.unwrap_or(0.0).total_cmp(&b.0.offer.usd.unwrap_or(0.0))
    });
    let builds = &m.builds;
    let held = memory_hold(&m.id);
    let task_word = TASKS
        .iter()
        .find(|t| m.tasks.first() == Some(&t.0))
        .map_or("this job".to_string(), |t| t.1.to_ascii_lowercase());
    let body = html! {
        div data-parts="local" data-saved="local" {
            section.page-hero {
                div.container {
                    a.text-link.model-back href="/local/models" { (icon(Icon::ArrowLeft, 14)) " All open models" }
                    div class=[first_fit(Device::Mac).is_some().then_some("hero-split")] {
                        div {
                            div.model-title {
                                (local_mark(lab_mark(&m.lab), &m.lab, "lg"))
                                div {
                                    h1.page-title { (m.name.0) }
                                    p.model-meta {
                                        (m.lab.0)
                                        @if let Some(r) = m.released {
                                            span { "Released " (date(&r)) " (" (m.released_basis.0) ")" }
                                        }
                                        @if let Some(s) = m.status {
                                            span.pill.pill-emerald {
                                                (if s == facts::Freshness::New {"New"} else {"Preview"})
                                            }
                                        }
                                    }
                                }
                            }
                            p.model-plain { (m.good_for.0) "." }
                            p.local-answer { (rich(&model_answer(m))) }
                            div data-part="mine" {}
                            div.model-actions {
                                div data-part="check" {
                                    a.btn.btn-primary.is-wide
                                        href={
                                            "/local?pc=mac&mem="
                                            (first_fit(Device::Mac).map_or(16, |x| x.0))
                                            "&task="
                                            (m.tasks.first().map_or("chat", |t| t.word()))
                                        } {
                                        "Check my computer "
                                        (icon(Icon::ArrowRight, 15))
                                    }
                                }
                                a.btn href=(setup_url(&m.id, None, "")) { (icon(Icon::Download, 15)) " Set it up" }
                                button.btn type="button" data-do="share" { (icon(Icon::Share2, 15)) " Share" }
                            }
                        }
                        @for (d, _, _) in DEVICES {
                            @if let Some((size, v)) = first_fit(d) {
                                div.hw-figure data-device=(d.word()) hidden[d != Device::Mac] {
                                    (crate::local::stack_art(
                                        d.word(),
                                        f64::from(*size),
                                        sized(d, *size).usable(),
                                        Some(&m.name),
                                        v.range.map_or(0.0, |r| r.1),
                                    ))
                                    p.hw-caption { "The smallest " (device_noun(d)) " that runs it: " (size) " GB" }
                                }
                            }
                        }
                    }
                    dl.hw-facts {
                        div {
                            dt { "Least memory" }
                            dd { @if held { "—" } @else if let Some(g) = m.min_gb { "~" (gb(g)) " GB" } @else { "—" } }
                            dd {
                                (if held {
                                    "Minimum under review"
                                } else if m.min_gb.is_some() {
                                    "Smallest build, short chat"
                                } else if !builds.is_empty() {
                                    "Needs a special setup"
                                } else if m.size == facts::Size::Server {
                                    "Needs a server"
                                } else {
                                    "No build traced"
                                })
                            }
                        }
                        div {
                            dt { "Can keep in mind" }
                            dd { (length(m.ctx)) }
                            dd {
                                (term("context-window", "Tokens of context"))
                                ", "
                                (rules::cost::in_words(f64::from(m.ctx)))
                                @if m.ev.ctx.is_some_and(|e| e.status == facts::Status::Unresolved) {
                                    ". Sources disagree"
                                }
                            }
                        }
                        div {
                            dt { "Size" }
                            dd { @match m.total_b { Some(t) => { (gb(t)) "B" }, None => "—" } }
                            dd {
                                "Parameters"
                                @if moe(m) {
                                    ", "
                                    (gb(m.active_b.unwrap_or(0.0)))
                                    "B "
                                    (term("active-parameters", "active"))
                                    " ("
                                    (term("moe", "MoE"))
                                    ")"
                                }
                            }
                        }
                        div {
                            dt { "Licence" }
                            dd.is-text {
                                @match m.license_url {
                                    Some(u) => a href=(u.0) target="_blank" rel="noopener noreferrer" { (m.license.0) },
                                    None => (m.license.0),
                                }
                            }
                            @if let Some(u) = m.aup_url {
                                dd { a href=(u.0) target="_blank" rel="noopener noreferrer" { "Acceptable use" } }
                            }
                        }
                    }
                    @if let Some(w) = m.watch {
                        div.watch-box { (icon_with(Icon::TriangleAlert, 16, "watch-icon", "2")) span { (w.0) } }
                    }
                    @if let Some(r) = m.recipe {
                        div.newer-box {
                            span { strong { "A specific recipe: " } (r.text.0) }
                            @if let Some(s) = facts::local_source(&r.src) {
                                a.text-link href=(s.url.0) target="_blank" rel="noopener noreferrer" {
                                    "Read it "
                                    (icon(Icon::ExternalLink, 12))
                                }
                            }
                        }
                    }
                }
            }
        }
        div.container {
            section.band aria-labelledby="h-ladder" {
                div.section-head {
                    div {
                        h2 #h-ladder { "Will it run on my computer?" }
                        p { "A short chat (8K context) on each memory size. Longer chats need more." }
                    }
                }
                div.directory-order.is-fit role="group" aria-label="Kind of computer" {
                    @for (d, id, label) in DEVICES {
                        button
                            type="button"
                            data-do="show"
                            data-show={ "device=" (id) }
                            aria-pressed=(if d == Device::Mac {"true"} else {"false"}) {
                            (label)
                        }
                    }
                }
                @for (d, ladder) in &ladders {
                    ol.local-ladder data-device=(d.word()) hidden[*d != Device::Mac] {
                        @for (size, v) in ladder {
                            @let usable = sized(*d, *size).usable();
                            li class={ "local-rung is-" (fit_word(v.fit)) } {
                                b.mono { (size) " GB" }
                                @if let Some((_, hi)) = v.range { (memory_share(hi / usable)) }
                                (badge(v.fit))
                                small {
                                    @if v.fit.passes() {
                                        @if let Some(b) = v.build { (b.ollama_tag.map_or(b.label.0, |t| t.0)) }
                                    } @else if v.fit == Fit::Exceeds {
                                        "Too close"
                                    }
                                }
                            }
                        }
                    }
                    @if first_fit(*d).is_none() {
                        p.local-note data-device=(d.word()) hidden[*d != Device::Mac] {
                            @if let Some((size, v)) = ladder.last() { (v.reason(&sized(*d, *size), &SHORT_CHAT)) }
                        }
                    }
                }
                @if smaller.is_some() || bigger.is_some() {
                    div.local-alts aria-label={ "Other sizes for " (task_word) } {
                        @for (label, alt, up) in [
                            ("Needs less memory", smaller, false),
                            ("If you have more", bigger, true),
                        ] {
                            @if let Some(x) = alt {
                                a.local-alt href={ "/local/models/" (x.id.0) } {
                                    span.local-alt-label {
                                        (icon(if up {Icon::ArrowUp} else {Icon::ArrowDown}, 13))
                                        " "
                                        (label)
                                    }
                                    strong { (x.name.0) }
                                    span.local-alt-meta {
                                        (local_brand(lab_mark(&x.lab), &x.lab))
                                        span.mono {
                                            @if memory_hold(&x.id) {
                                                "Under review"
                                            } @else {
                                                "~"
                                                (gb(x.min_gb.unwrap_or(0.0)))
                                                " GB"
                                            }
                                        }
                                    }
                                    span.local-alt-use { (x.good_for.0) }
                                }
                            }
                        }
                    }
                }
            }
            section.band aria-labelledby="h-hw" {
                div.section-head {
                    div {
                        h2 #h-hw { "Computers that can run it" }
                        p {
                            "The cheapest systems and graphics cards in our list that fit it for a short chat, with US "
                            "prices."
                        }
                    }
                    @if !machines.is_empty() {
                        a.text-link href={ "/local/hardware?model=" (m.id.0) } {
                            "See all "
                            (machines.len())
                            " "
                            (icon(Icon::ArrowRight, 14))
                        }
                    }
                }
                @if machines.is_empty() {
                    p.local-note {
                        "Nothing in our hardware list runs a 3-bit or better build of it. It needs a server or several "
                        "graphics cards."
                    }
                } @else {
                    div.local-hw-picks {
                        @for kind in [MachineKind::System, MachineKind::Gpu] {
                            @let list: Vec<_> = machines.iter().filter(|x| x.0.kind == kind).take(3).collect();
                            @if !list.is_empty() {
                                div {
                                    h3.control-label {
                                        (if kind == MachineKind::System {
                                            "Complete systems"
                                        } else {
                                            "Graphics cards (for a desktop PC)"
                                        })
                                    }
                                    ul {
                                        @for (h, v) in list {
                                            li {
                                                (device_art(shape(h), true))
                                                span.local-hw-pick-name {
                                                    a href={ "/local/hardware/" (h.id.0) } {
                                                        strong { (keep_units(&h.name)) }
                                                    }
                                                    span {
                                                        (badge(v.fit))
                                                        @if let Some(s) =
                                                            v.build.and_then(|b| speed(f, b, h.bandwidth_gbs))
                                                        {
                                                            @let p = Pace::of(s.middle());
                                                            span class={ "local-speed is-" (p.word()) } {
                                                                (p.label())
                                                                ", est."
                                                            }
                                                        }
                                                    }
                                                }
                                                (offer_cell(&h.offer, false))
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div.fold-stack {
                (fold_with(
                    None,
                    icon(Icon::Download, 20),
                    "Downloads",
                    &if builds.is_empty() {
                        "None traced yet".to_string()
                    } else {
                        say!(
                            builds.len().to_string(),
                            if builds.len() == 1 {
                                " build"
                            } else {
                                " builds"
                            },
                            ", best first"
                        )
                    },
                    html! {
                        p.local-hint {
                            "The order is the one our picker prefers. Names like Q4_K_M describe the "
                            (term("quantization", "quantization"))
                            ". Sizes are decimal GB. Running memory is higher: it adds the conversation and the app’s "
                            "own needs."
                        }
                        @if builds.is_empty() {
                            p.local-note { "No downloadable build is traced yet." }
                        } @else {
                            div.table-shell {
                                table.data-table.phone-rows {
                                    thead {
                                        tr { th { "Build" } th.num { "Download" } th { "Runs in" } th { "Evidence" } }
                                    }
                                    tbody {
                                        @for b in sorted_builds(m) {
                                            tr {
                                                td {
                                                    @match b.repo {
                                                        Some(r) => {
                                                            a href=(r.0) target="_blank" rel="noopener noreferrer" {
                                                                strong { (b.label.0) }
                                                            }
                                                        },
                                                        None => strong { (b.label.0) },
                                                    }
                                                    span.local-row-use {
                                                        (b.format.word())
                                                        @if let Some(n) = b.needs { " · needs " (n.0) }
                                                        @if let Some(t) = b.vendor_target { " · " (t.text.0) }
                                                        @if let Some(v) = b.vendor_min { " · " (v.text.0) }
                                                    }
                                                }
                                                td.num.mono data-label="Download" {
                                                    @match b.download_gb { Some(g) => { (gb(g)) " GB" }, None => "—" }
                                                }
                                                td data-label="Runs in" {
                                                    @if b.runtimes.is_empty() {
                                                        "Not confirmed"
                                                    } @else {
                                                        (b
                                                            .runtimes
                                                            .iter()
                                                            .map(|r| runtime_name(*r))
                                                            .collect::<Vec<_>>()
                                                            .join(", "))
                                                    }
                                                    @if b.only_on.0 == [Device::Mac] { " · Apple silicon only" }
                                                }
                                                td data-label="Evidence" {
                                                    (evidence(b.ev.status, b.ev.note.map(|n| n.0)))
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    },
                ))
                (fold_with(
                    None,
                    icon(Icon::Clock, 20),
                    "Measured speed",
                    &if runs.is_empty() {
                        "No traced runs yet".to_string()
                    } else {
                        say!(
                            runs.len().to_string(),
                            " traced ",
                            if runs.len() == 1 { "run" } else { "runs" }
                        )
                    },
                    html! {
                        p.local-hint {
                            "Only runs that name the build and the engine are listed. One metric: "
                            (term("decode", "decode speed"))
                            ", in tokens per second."
                        }
                        @if runs.is_empty() {
                            p.local-note { "No traced runs yet." }
                        } @else {
                            div.table-shell {
                                table.data-table.phone-rows {
                                    thead {
                                        tr {
                                            th { "Hardware" }
                                            th { "Build and engine" }
                                            th.num { "Tokens/s" }
                                            th { "Evidence" }
                                        }
                                    }
                                    tbody {
                                        @for r in &runs {
                                            tr {
                                                td {
                                                    a href={ "/local/hardware/" (r.hardware.0) } {
                                                        (HARDWARE
                                                            .iter()
                                                            .find(|h| h.id == r.hardware)
                                                            .map_or(r.hardware.0, |h| h.name.0))
                                                    }
                                                }
                                                td data-label="Build and engine" {
                                                    (builds.iter().find(|b| b.id == r.build).map_or("", |b| b.label.0))
                                                    ", "
                                                    (r.runtime.0)
                                                    @if let Some(c) = r.ctx { ", " (ctx_words(c)) }
                                                }
                                                td.num.mono data-label="Tokens/s" { (gb(r.decode_tps)) }
                                                td data-label="Evidence" {
                                                    (evidence(r.status, r.note.map(|n| n.0)))
                                                    " "
                                                    @if let Some(s) = facts::local_source(&r.src) {
                                                        a.local-src-link
                                                            href=(s.url.0)
                                                            target="_blank"
                                                            rel="noopener noreferrer" {
                                                            "source"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        @if let Some(n) = m.speed_note {
                            p.local-hint { "Reported, not yet traced to individual runs: " (n.0) }
                        }
                    },
                ))
                (fold_with(
                    None,
                    icon(Icon::HardDrive, 20),
                    "Full details",
                    "Architecture, scores, tool calling, links and sources",
                    html! {
                        div.specs-grid {
                            div.spec-card {
                                h3 { "Model" }
                                div.spec-row { span.k { "Architecture" } span.v { (m.arch.0) } }
                                div.spec-row {
                                    span.k { "Good for" }
                                    span.v {
                                        (TASKS
                                            .iter()
                                            .filter(|t| m.tasks.contains(&t.0))
                                            .map(|t| t.1)
                                            .collect::<Vec<_>>()
                                            .join(", "))
                                    }
                                }
                                div.spec-row {
                                    span.k { "Takes in" }
                                    span.v {
                                        (m
                                            .inputs
                                            .iter()
                                            .map(|i| match i {
                                                Input::Text => "Text",
                                                Input::Image => "Images",
                                                Input::Video => "Video",
                                                Input::Audio => "Audio",
                                            })
                                            .collect::<Vec<_>>()
                                            .join(", "))
                                    }
                                }
                                div.spec-row {
                                    span.k { "Context" }
                                    span.v { (ctx_words(m.ctx)) @if let Some(n) = m.ctx_note { ". " (n.0) } }
                                }
                                @if let Some(n) = m.ev.params.and_then(|e| e.note) {
                                    div.spec-row { span.k { "Parameters" } span.v { (n.0) } }
                                }
                            }
                            div.spec-card {
                                h3 { "Scores and memory" }
                                div.spec-row {
                                    span.k { (term("intelligence-index", "Intelligence Index")) }
                                    span.v {
                                        @match m.aa {
                                            Some(a) => {
                                                (gb(a.score))
                                                " (Artificial Analysis "
                                                (a.version.unwrap_or(DATES.score_version).0)
                                                @if let Some(e) = a.effort { ", " (e.0) " effort" }
                                                @if a.status == facts::Status::Snapshot { ", dated snapshot" }
                                                "). Scored through an API, not on these builds."
                                            },
                                            None => "Not scored yet",
                                        }
                                    }
                                }
                                div.spec-row {
                                    span.k { (term("tool-calling", "Tool calling")) }
                                    span.v { (m.ev.tools.and_then(|e| e.note).map_or("Not checked yet", |n| n.0)) }
                                }
                                @if let Some(a) = m.agentic {
                                    div.spec-row {
                                        span.k { "Agent benchmarks" }
                                        span.v {
                                            (gb(a.automation_bench))
                                            "% on AutomationBench-AA (business workflows) and "
                                            (gb(a.terminal_bench))
                                            "% on Terminal-Bench "
                                            (a.terminal_bench_version.map_or("4.0", |v| v.0))
                                            " (terminal tasks), Artificial Analysis"
                                            @if let Some(e) = a.effort { ", " (e.0) " effort" }
                                            ". Scored through an API, not on these builds."
                                        }
                                    }
                                }
                                div.spec-row {
                                    span.k { (term("kv-cache", "KV cache")) " per 8K tokens" }
                                    span.v {
                                        @match m.kv_per8k {
                                            Some(k) => {
                                                "About "
                                                (gb(k))
                                                " GB (report’s figure; we scale it with context)"
                                            },
                                            None => "Not published",
                                        }
                                    }
                                }
                            }
                            div.spec-card {
                                h3 { "Links" }
                                div.spec-row {
                                    span.k { "Model card" }
                                    span.v {
                                        a.local-break href=(m.card.0) target="_blank" rel="noopener noreferrer" {
                                            (m.card.trim_start_matches("https://"))
                                        }
                                    }
                                }
                                @if let Some(t) = tag {
                                    div.spec-row {
                                        span.k { "Ollama" }
                                        span.v.local-cmd-inline {
                                            code { "ollama run " (t) }
                                            button.local-copy-cmd
                                                type="button"
                                                data-do="copy"
                                                data-copy={ "ollama run " (t) }
                                                aria-label={ "Copy ollama run " (t) }
                                                title={ "Copy \"ollama run " (t) "\"" } {
                                                (icon(Icon::Copy, 11))
                                            }
                                        }
                                    }
                                }
                                @if let Some(t) = m.benchmark_table {
                                    div.spec-row {
                                        span.k { "Official benchmarks" }
                                        span.v { a href={ "/benchmarks#" (t.0) } { "View the lab’s own table" } }
                                    }
                                }
                            }
                        }
                        (source_links(&m.sources.iter().map(|s| s.0).collect::<Vec<_>>(), "Sources"))
                        (checked_line())
                        p.local-sources { (report(&["/local/models/", &m.id].concat())) }
                    },
                ))
            }
            (qa_list("h-faq", &say!("Common questions about ", m.name.0), &model_faq(m)))
        }
    };
    let description = say!(
        if held {
            "Memory requirements are under review.".to_string()
        } else if let Some(g) = m.min_gb {
            say!(
                m.name.0,
                " needs about ",
                rules::words::trim(g),
                " GB of memory to run locally."
            )
        } else {
            say!(m.name.0, " needs server-class hardware to run locally.")
        },
        " By ",
        m.lab.0,
        ": ",
        lower_first(&m.good_for),
        ". Which Macs and graphics cards run it, its builds and a setup guide."
    );
    Page {
        path: say!("/local/models/", m.id.0),
        title: say!("Run ", m.name.0, " locally: memory and setup"),
        description,
        section: Section::Local,
        active: "/local/models",
        styles: &[
            "device",
            "local",
            "title",
            "local-tables",
            "hardware",
            "local-model",
            "memory",
        ],
        terms: &[
            "context-window",
            "active-parameters",
            "moe",
            "quantization",
            "decode",
            "intelligence-index",
            "tool-calling",
            "kv-cache",
        ],
        tool: Some("local"),
        body,
    }
}
/// Builds in the order the picker prefers.
pub fn sorted_builds(m: &LocalModel) -> Vec<&'static facts::Build> {
    let mut all: Vec<&'static facts::Build> = m.builds.0.iter().collect();
    rules::sort(&mut all, |a, b| a.pref.total_cmp(&b.pref));
    all
}
pub fn fit_word(f: Fit) -> &'static str {
    match f {
        Fit::Verified => "verified",
        Fit::Estimated => "estimated",
        Fit::Tight => "tight",
        Fit::Exceeds => "exceeds",
        Fit::Setup => "setup",
        Fit::Unknown => "unknown",
    }
}
/// Lower-case a leading capital, but not an acronym ("MIT-licensed" stays).
pub fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    match (c.next(), c.next()) {
        (Some(a), Some(b)) if a.is_ascii_uppercase() && b.is_ascii_lowercase() => {
            say!(a.to_ascii_lowercase().to_string(), &s[1..])
        }
        _ => s.into(),
    }
}
pub fn all() -> Vec<Page> {
    LOCAL_MODELS.iter().map(page).collect()
}
