//! The parts of `/local` that never change, around the interactive one.
use crate::{
    bits::{icon, stack, term},
    frame::{Page, Section},
    icon::Icon,
    local::{Local, view},
};
use facts::{LOCAL_FAQ, LOCAL_MODELS, LocalTask};
use maud::{Html, html};
use rules::{local::by_size, say, words::date};

fn sizes(task: LocalTask) -> String {
    by_size(task)
        .iter()
        .map(|(n, m)| format!("from {n} GB, {}", m.name))
        .collect::<Vec<_>>()
        .join("; ")
}
/// Text with `commands` in backticks, shown as code.
pub fn rich(text: &str) -> Html {
    html! { @for (i, part) in text.split('`').enumerate() { @if i % 2 == 1 { code { (part) } } @else { (part) } } }
}

pub fn questions() -> Vec<(String, String)> {
    let chat = by_size(LocalTask::Chat);
    let (first, last) = (chat.first().map_or(8, |x| x.0), chat.last().map_or(512, |x| x.0));
    let mut all = vec![
        (
            "How much memory do I need to run AI locally?".into(),
            format!(
                "About the size of the model’s download, plus room for the conversation and the app. Small models run \
                    on {first} GB; the strongest that fit one computer need {last} GB. On a Mac (macOS keeps about a \
                    quarter of memory for itself by default), the highest-scoring model on Artificial Analysis’ \
                    Intelligence Index that runs well at each size is: {}. On a PC with a graphics card, the model \
                    has to fit in the card’s VRAM to run at full speed.",
                sizes(LocalTask::Chat)
            ),
        ),
        (
            "Can a Mac run AI models locally?".into(),
            "Yes. Apple silicon Macs share one pool of fast memory between the processor and graphics, so they run \
                open models well. The memory size decides which ones fit: see the answer above, or pick your Mac in \
                the checker."
                .into(),
        ),
        (
            "What’s the best local model for coding?".into(),
            format!(
                "It depends on your memory. The highest-scoring coding model on Artificial Analysis’ Intelligence \
                    Index that runs well on a Mac of each size: {}. For coding agents, use one with tool calling and \
                    at least 64K of context.",
                sizes(LocalTask::Coding)
            ),
        ),
        (
            "Should I use Ollama or LM Studio?".into(),
            "Both are free and run the same kinds of builds. LM Studio is a desktop app with a model browser, the \
                easiest place to try a model. Ollama runs in the background with a simple command line, and is the \
                usual choice when other apps and agents, such as Claude Code or Codex, use the model."
                .into(),
        ),
        (
            "Can I use Claude Code with a local model?".into(),
            "Yes. Ollama and LM Studio both offer an Anthropic-compatible endpoint, so you point Claude Code at it \
                with ANTHROPIC_BASE_URL and name a local model. Use a model with tool calling and at least 64K of \
                context. The setup page has the exact commands."
                .into(),
        ),
        (
            "Is running AI locally cheaper than a cloud API?".into(),
            "Not if you buy a computer just for it: it usually takes years to pay for itself against cloud API prices \
                for the same open models. On a computer you already own you pay only for electricity, so local often \
                costs less each month. Local also wins on privacy, offline use and no rate limits. The cost \
                calculator prices both for your workload."
                .into(),
        ),
    ];
    all.extend(LOCAL_FAQ.iter().map(|q| (q.q.to_string(), q.a.to_string())));
    all
}

pub fn page() -> Page {
    let next = |to: &str, top: Icon, layers: [&str; 3], title: &str, text: String| {
        html! { a.local-next-card href=(to) { (stack(layers, Some(top))) h3.display { (title) } p { (text) } } }
    };
    let versus = [
        (
            "Privacy",
            "Prompts can stay on your computer if you turn off cloud features",
            "Sent to the company’s servers",
        ),
        ("Works offline", "Yes, once downloaded", "No"),
        (
            "Cost",
            "Free models; you pay for the computer and power",
            "Free tier or a monthly plan",
        ),
        (
            "Quality",
            "Good for everyday work, below the very best",
            "The strongest models available",
        ),
        (
            "Getting started",
            "Install an app and download a model",
            "Sign in and start typing",
        ),
        ("Usage limits", "Only what your computer can do", "Caps on most plans"),
    ];
    let states = [
        (
            "pill pill-emerald",
            "Verified configuration",
            "Someone published a run of this exact build on this hardware.",
        ),
        (
            "pill pill-emerald",
            "Estimated fit",
            "Our estimate leaves at least 10% of your usable memory free.",
        ),
        (
            "pill pill-amber",
            "Tight fit",
            "It should fit, with little to spare. Close other apps.",
        ),
        (
            "pill pill-amber",
            "May exceed available memory",
            "The top of our estimate is more than you have, so it’s not recommended.",
        ),
        (
            "pill pill-sky",
            "Insufficient evidence",
            "Something we need, like a file size, isn’t published yet.",
        ),
    ];
    let body = html! {
        div data-tool="local" data-saved="local" { (view(&Local::read(""))) }
        section.band aria-labelledby="h-next" {
            div.container {
                div.section-head {
                    div {
                        h2 #h-next { "Setup and running costs" }
                        p { "Everything in Local AI, from first download to a cost check against the cloud." }
                    }
                }
                div.local-next-grid {
                    (next(
                        "/local/models",
                        Icon::LayoutList,
                        ["jade", "stone", "carbon"],
                        "Browse models",
                        say!(
                            "All ",
                            LOCAL_MODELS.len().to_string(),
                            " open models, with exact builds, licences and memory needs."
                        ),
                    ))
                    (next(
                        "/local/hardware",
                        Icon::HardDrive,
                        ["carbon", "jade", "stone"],
                        "Compare hardware",
                        "Macs, mini PCs and graphics cards by usable memory and US price.".into(),
                    ))
                    (next(
                        "/local/setup",
                        Icon::BookOpen,
                        ["stone", "carbon", "jade"],
                        "Setup guides",
                        "Desktop app, command line or local server, each ending with a quick test.".into(),
                    ))
                    (next(
                        "/local/cost",
                        Icon::Calculator,
                        ["stone", "jade", "carbon"],
                        "Local vs cloud cost",
                        "The same workload priced on your hardware and on an API.".into(),
                    ))
                }
            }
        }
        section.band aria-labelledby="h-usable" {
            div.container.local-explain-grid {
                div {
                    h2.local-h2 #h-usable { "Installed memory isn’t usable memory" }
                    p {
                        "A model has to fit in the memory it can actually use. On a Mac or a mini PC with "
                        (term("unified-memory", "shared memory"))
                        ", the system keeps part for itself: a 128 GB Mac gives a model about 96 GB by default, and a "
                        "128 GB Ryzen AI Max box can give its graphics up to 96 GB. On a PC with a graphics card, what "
                        "counts is the card’s "
                        (term("vram", "VRAM"))
                        ", not the computer’s RAM."
                    }
                    p {
                        "The model also needs room for the conversation "
                        span.nobr { "(" (term("kv-cache", "KV cache")) ")," }
                        " which grows with the context. That’s why a model that fits for a chat may not fit for a long "
                        "document."
                    }
                    p.local-answer {
                        "Examples of models that fit on a Mac by memory size: "
                        (sizes(LocalTask::Chat))
                        ". On a PC with a dedicated graphics card, check the card’s memory."
                    }
                    p.local-fresh.mono {
                        "Checked "
                        (date(&facts::DATES.local))
                        ". "
                        a href="/methods#local-ai" { "How we estimate this" }
                    }
                }
                dl.local-states {
                    @for (class, name, text) in states {
                        div { dt { span class={ (class) " fit-badge" } { (name) } } dd { (text) } }
                    }
                }
            }
        }
        section.band aria-labelledby="h-right" {
            div.container {
                div.section-head {
                    div {
                        h2 #h-right { "Is local AI right for you?" }
                        p {
                            "Once you’ve downloaded the model, you can run it offline. Its speed depends on your "
                            "hardware."
                        }
                    }
                    a.text-link href="/find" { "Compare cloud AI apps " (icon(Icon::ArrowRight, 14)) }
                }
                div.table-shell.local-vs {
                    table.data-table {
                        thead {
                            tr {
                                th scope="col" { span.sr-only { "Topic" } }
                                th scope="col" { "On your computer" }
                                th scope="col" { "A cloud app (ChatGPT, Claude, Gemini)" }
                            }
                        }
                        tbody { @for (k, a, b) in versus { tr { th scope="row" { (k) } td { (a) } td { (b) } } } }
                    }
                }
                h3.local-faq-title #faq { "Common questions" }
                div.local-faq { @for (q, a) in questions() { details { summary { (q) } p { (rich(&a)) } } } }
            }
        }
    };
    Page {
        path: "/local".into(),
        title: "What AI can I run on my computer?".into(),
        description: format!(
            "Pick your Mac, PC or graphics card and what you want to do, and see which of {} open AI models fit, how \
                fast they’ll run and how to set them up. Free, no sign-up.",
            LOCAL_MODELS.len()
        ),
        section: Section::Local,
        active: "",
        styles: &["local", "local-home", "device", "memory", "art"],
        tool: Some("local"),
        terms: &["tool-calling", "vram", "context-window", "unified-memory", "kv-cache"],
        body,
    }
}
