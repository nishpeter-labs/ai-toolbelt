//! What quick search looks through: every page, model, app, computer, tool, shortlist and term, as one small file
//! the browser fetches the first time someone opens search.
use facts::{
    AGENTS, APPS, BUILDERS, GLOSSARY, HARDWARE, JOBS, LOCAL_MODELS, MEDIA, MODELS, MachineKind, ModelKind, SHORTLISTS,
    TOOLS,
};
use rules::models::{comparisons, eff_at, retired};
use site::model::path;

fn q(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out += "\\\"",
            '\\' => out += "\\\\",
            '\n' => out += " ",
            '<' => out += "\\u003c",
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
/// One entry: kind, title, words under it, address, words to match, and a model's id when it can be compared.
fn entry(kind: &str, title: &str, sub: &str, to: &str, find: &str, model: &str) -> String {
    format!(
        "[{},{},{},{},{},{}]",
        q(kind),
        q(title),
        q(sub),
        q(to),
        q(find),
        q(model)
    )
}
/// A model's entry also carries its score at each effort level, so search shows the one the visitor picked.
fn model_entry(kind: &str, title: &str, sub: &str, to: &str, find: &str, model: &str, scores: &str) -> String {
    format!(
        "[{},{},{},{},{},{},{}]",
        q(kind),
        q(title),
        q(sub),
        q(to),
        q(find),
        q(model),
        q(scores)
    )
}

/// Everyday words for each task, which its own name and advice don't use.
const EVERYDAY: [(&str, &str); 8] = [
    ("writing", "email letter essay blog edit rewrite grammar"),
    (
        "learning",
        "student students school college university homework exam tutor",
    ),
    ("search", "facts news report paper"),
    ("coding", "programming programmer developer software app website"),
    ("images", "picture photo logo art video design"),
    ("work", "office excel word powerpoint spreadsheet pdf meeting"),
    ("planning", "travel trip holiday vacation itinerary recipe"),
    ("advice", "decision opinion chat question"),
];

pub fn index(today: &str) -> String {
    let active = MODELS.iter().filter(|m| !retired(m, today)).count();
    let mut all = vec![
        entry(
            "Page",
            "Find an app",
            "Plans that fit your task and budget",
            "/find",
            "home picker apps budget find my ai compare best cheapest free chatbot assistant which",
            "",
        ),
        entry(
            "Page",
            "Capability map",
            "Every scored model by Intelligence Index and API cost",
            "/pro",
            "map capability cost chart frontier pro",
            "",
        ),
        entry(
            "Page",
            "API models",
            &format!("{active} models with prices and scores"),
            "/models",
            "models api prices index table",
            "",
        ),
        entry(
            "Page",
            "Benchmarks",
            "Results published by the labs, with table downloads",
            "/benchmarks",
            "benchmarks official tables evals scores swe terminal bench conflicts",
            "",
        ),
        entry(
            "Page",
            "Sources",
            "Every source we use and when we last checked it",
            "/sources",
            "sources citations references links verified json",
            "",
        ),
        entry(
            "Page",
            "Cost calculator",
            "Estimate your monthly API bill",
            "/cost",
            "cost calculator bill tokens estimate",
            "",
        ),
        entry(
            "Page",
            "Compare models",
            "Compare up to 4 API models",
            "/compare",
            "compare models side by side",
            "",
        ),
        entry(
            "Page",
            "All plans",
            &format!("{} side by side", site::find::app_names()),
            "/apps",
            "apps plans compare matrix every plan",
            "",
        ),
        entry(
            "Page",
            "AI for coding",
            "The best coding tool, free start, app builder and front-end model",
            site::coding::PATH,
            "coding code programming developer vibe coding best ai for coding front end web",
            "",
        ),
        entry(
            "Page",
            "Coding tools",
            &TOOLS
                .iter()
                .map(|t| t.name.0.split(" (").next().unwrap_or(""))
                .collect::<Vec<_>>()
                .join(", "),
            site::tools_page::PATH,
            "coding tools cli ide agent",
            "",
        ),
        entry(
            "Page",
            "AI agents",
            &AGENTS.iter().map(|a| a.name.0).collect::<Vec<_>>().join(", "),
            site::agents::PATH,
            "agents ai agent assistant errands automation personal computer use open source",
            "",
        ),
        entry(
            "Page",
            "Images, video and voice",
            "The best model for images, video, speech and transcripts",
            site::make::PATH,
            "image images picture photo art video clip voice speech text to speech tts transcribe transcription \
                audio dictation make create generate",
            "",
        ),
        entry(
            "Page",
            "App builders",
            &BUILDERS.iter().map(|b| b.name.0).collect::<Vec<_>>().join(", "),
            site::builders::PATH,
            "app builders vibe coding no code website builder credits tokens",
            "",
        ),
        entry(
            "Page",
            "What’s new",
            "Model releases, price changes and site updates",
            "/changelog",
            "changelog news updates prices",
            "",
        ),
        entry(
            "Page",
            "How it works",
            "How we work out scores and costs",
            "/methods",
            "methods sources privacy about how it works open source github contact",
            "",
        ),
        entry(
            "Local",
            "What AI can I run on my computer?",
            "Find open models that fit your Mac, PC or graphics card",
            "/local",
            "local ai run runs on my computer laptop offline private mac pc gpu vram ram memory fit ollama lm studio \
             8gb 16gb 24gb 32gb 64gb 128gb",
            "",
        ),
        entry(
            "Local",
            "Local AI hardware",
            "Macs, mini PCs and graphics cards by usable memory and price",
            "/local/hardware",
            "local hardware buy gpu graphics card mac studio dgx spark strix halo vram",
            "",
        ),
        entry(
            "Local",
            "Local AI setup guides",
            "LM Studio, Ollama, llama.cpp, and coding agents with a local model",
            "/local/setup",
            "local setup install guide ollama lm studio llama.cpp vllm claude code codex hermes openclaw",
            "",
        ),
        entry(
            "Local",
            "Local vs cloud cost",
            "Electricity, hardware and break-even against an API",
            "/local/cost",
            "local cloud cost break even electricity power calculator",
            "",
        ),
    ];
    for (_, label, names, ids) in comparisons() {
        all.push(entry(
            "Action",
            &format!("Compare: {}", label.replacen("The ", "the ", 1)),
            &names,
            &format!("/compare?m={}", ids.join(",")),
            &format!("action compare preset {label} {names}"),
            "",
        ));
    }
    all.push(entry(
        "Action",
        "Estimate a coding agent’s monthly bill",
        "Opens the calculator with 1,500 requests a month",
        "/cost?p=agent",
        "action estimate coding agent monthly bill cost calculator preset",
        "",
    ));
    all.push(entry(
        "Action",
        "Download every API model’s data",
        "Prices and scores as JSON, under CC BY 4.0",
        "/data/models.json",
        "action download export json csv all models data",
        "",
    ));
    for m in LOCAL_MODELS {
        all.push(entry(
            "Local model",
            &m.name,
            &format!("{} · {}", m.lab.0, m.good_for.0),
            &format!("/local/models/{}", m.id.0),
            &format!("local open weight {} {} {} {}", m.name.0, m.id.0, m.lab.0, m.good_for.0),
            "",
        ));
    }
    for h in HARDWARE {
        all.push(entry(
            "Local hardware",
            &h.name,
            &format!("{} · what AI it can run", h.maker.0),
            &format!("/local/hardware/{}", h.id.0),
            &format!(
                "local hardware {} {} {} {}",
                h.name.0,
                h.id.0,
                h.maker.0,
                if h.kind == MachineKind::Gpu {
                    "graphics card gpu vram"
                } else {
                    "computer system"
                }
            ),
            "",
        ));
    }
    for a in APPS {
        all.push(entry(
            "App",
            &a.name,
            &format!(
                "{} · {}{} paid plans",
                a.lab.0,
                if a.free_tier.is_some() { "Free + " } else { "" },
                a.paid_tiers.len()
            ),
            &format!("/apps/{}", a.id.0),
            &format!("{} {} {} app plan subscription", a.name.0, a.lab.0, a.id.0),
            "",
        ));
    }
    for m in MODELS {
        let score = eff_at(m, "").map(|e| format!("Index {}", rules::words::fixed(e.index, 0)));
        let sub = [
            Some(m.lab.0.to_string()),
            Some(m.role.0.to_string()),
            m.restricted.then(|| "Approved partners only".to_string()),
            score,
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");
        let current = if m.score_version.is_none() { m.efforts.0 } else { &[] };
        let scores = current
            .iter()
            .map(|e| format!("{}:{}", e.level.0, rules::words::fixed(e.index, 0)))
            .collect::<Vec<_>>()
            .join(" ");
        all.push(model_entry(
            if m.kind == ModelKind::Specialist {
                "Specialist"
            } else {
                "Model"
            },
            &m.name,
            &sub,
            &path(m),
            &format!(
                "{} {} {} {} {} {}",
                m.name.0,
                m.id.0,
                m.lab.0,
                m.role.0,
                m.summary.0,
                m.tasks.iter().map(|t| t.0).collect::<Vec<_>>().join(" ")
            ),
            if m.kind == ModelKind::General && !retired(m, today) {
                &m.id
            } else {
                ""
            },
            &scores,
        ));
    }
    for a in AGENTS {
        all.push(entry(
            "AI agent",
            &a.name,
            &format!("{} · {}", a.maker.0, a.summary.0),
            &site::agent_guide::of(a.id.0).map_or_else(
                || format!("{}#{}", site::agents::PATH, a.id.0),
                |_| site::agent_guide::path(a.id.0),
            ),
            &format!("{} {} agent {}", a.name.0, a.maker.0, a.summary.0),
            "",
        ));
    }
    for m in MEDIA {
        all.push(entry(
            "Media model",
            &m.name,
            &format!("{} · {}", m.maker.0, m.summary.0),
            site::make::PATH,
            &format!("{} {} {}", m.name.0, m.maker.0, m.makes.word()),
            "",
        ));
    }
    for b in BUILDERS {
        all.push(entry(
            "App builder",
            &b.name,
            &format!("{} · {}", b.maker.0, b.summary.0),
            &format!("{}#{}", site::builders::PATH, b.id.0),
            &format!("{} {} app builder {}", b.name.0, b.maker.0, b.summary.0),
            "",
        ));
    }
    for t in TOOLS {
        all.push(entry(
            "Coding tool",
            &t.name,
            &format!(
                "{} · {}",
                t.maker.0,
                t.surfaces.iter().take(3).map(|s| s.0).collect::<Vec<_>>().join(", ")
            ),
            &format!("{}#{}", site::tools_page::PATH, t.id.0),
            &format!(
                "{} {} {} {}",
                t.name.0,
                t.maker.0,
                t.surfaces.iter().map(|s| s.0).collect::<Vec<_>>().join(" "),
                t.note.map_or("", |n| n.0)
            ),
            "",
        ));
    }
    for s in SHORTLISTS {
        all.push(entry(
            "Shortlist",
            &s.name,
            &s.lead,
            &format!("/best/{}", s.id.0),
            &format!("shortlist guide {} {} {}", s.name.0, s.lead.0, s.advice.0),
            "",
        ));
    }
    for t in &rules::apps::TASKS {
        let name = JOBS.iter().find(|j| j.id == t.id).map_or(t.phrase, |j| j.name.0);
        let everyday = EVERYDAY.iter().find(|w| w.0 == t.id).map_or("", |w| w.1);
        all.push(entry(
            "Use case",
            &format!("Best AI for {}", name.to_lowercase()),
            t.phrase,
            &format!("/for/{}", t.id),
            &format!("for job {} {} {} {everyday}", name, t.short, t.phrase),
            "",
        ));
    }
    for g in GLOSSARY {
        let short: String = g.def.chars().take(78).collect();
        all.push(entry(
            "Glossary",
            &g.name,
            &format!("{short}…"),
            &format!("/methods#term-{}", g.id.0),
            &format!("glossary define {} {}", g.name.0, g.def.0),
            "",
        ));
    }
    format!("[{}]", all.join(",\n"))
}
