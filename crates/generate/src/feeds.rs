//! Files beside the pages: the site map, robots.txt, the plain-text sheets for AI assistants, and the open data.
use crate::meta::{clip, full_title, listed, modified, url};
use facts::{APPS, CHANGES, Change, DATES, HARDWARE, LOCAL_MODELS, MODELS, ModelKind, News, source};
use serde_json::{Map, Value, json};
use site::{
    frame::{Page, SITE, SPECIALISTS},
    info::change_id,
    local_answers::{SETUP_FIXES, machine_answer, memory_hold, model_answer, quick_setup},
    local_kit::machine,
    model::{path, slug},
    plans::{plan_hold, summary},
};
use std::{fmt::Write, fs, path::Path};

const CC_BY: &str = "CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/)";
const AI_CRAWLERS: [&str; 16] = [
    "GPTBot",
    "OAI-SearchBot",
    "ChatGPT-User",
    "ClaudeBot",
    "Claude-SearchBot",
    "Claude-User",
    "PerplexityBot",
    "Perplexity-User",
    "Google-Extended",
    "Applebot",
    "Applebot-Extended",
    "Bingbot",
    "CCBot",
    "meta-externalagent",
    "DuckAssistBot",
    "MistralAI-User",
];

pub fn sitemap(pages: &[Page]) -> String {
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for p in pages.iter().filter(|p| p.path != "/404") {
        out += &format!(
            "  <url><loc>{}</loc><lastmod>{}</lastmod></url>\n",
            url(&p.path),
            modified(&p.path)
        );
    }
    out + "</urlset>\n"
}
/// The changes that have happened, newest first: announced ones wait until their day.
fn happened() -> Vec<&'static Change> {
    let mut all: Vec<_> = CHANGES.iter().filter(|c| c.date.0 <= rules::today()).collect();
    all.sort_by(|a, b| b.date.0.cmp(a.date.0));
    all
}

fn xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// What's new as an Atom feed, for feed readers. Each entry links to its place on What's new and to its source.
pub fn atom() -> String {
    let all = happened();
    let updated = all.first().map_or(DATES.updated.0, |c| c.date.0);
    let mut out = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<feed xmlns=\"http://www.w3.org/2005/Atom\">\n\
        <title>{FEED_TITLE}</title>\n<subtitle>{}</subtitle>\n<id>{SITE}/changelog</id>\n\
        <link rel=\"alternate\" type=\"text/html\" href=\"{SITE}/changelog\"/>\n\
        <link rel=\"self\" type=\"application/atom+xml\" href=\"{SITE}/feed.xml\"/>\n\
        <updated>{updated}T00:00:00Z</updated>\n<author><name>AI Toolbelt</name><uri>{SITE}/</uri></author>\n\
        <rights>CC BY 4.0</rights>\n",
        xml(FEED_ABOUT)
    );
    for c in all {
        let link = format!("{SITE}/changelog#{}", change_id(c));
        let _ = write!(
            out,
            "<entry>\n<id>{link}</id>\n<title>{}</title>\n\
            <link rel=\"alternate\" type=\"text/html\" href=\"{link}\"/>\n",
            xml(&clean(c))
        );
        if let Some(src) = c.source.and_then(|k| source(&k)) {
            let _ = writeln!(
                out,
                "<link rel=\"related\" href=\"{}\" title=\"{}\"/>",
                xml(src.url.0),
                xml(src.title.0)
            );
        }
        let _ = write!(
            out,
            "<updated>{}T00:00:00Z</updated>\n<category term=\"{}\"/>\n<summary>{}</summary>\n</entry>\n",
            c.date.0,
            kind(c),
            xml(c.body.0)
        );
    }
    out + "</feed>\n"
}

/// The same changes as a JSON Feed (jsonfeed.org, version 1.1). `external_url` is the source each change was read from.
pub fn json_feed() -> String {
    let items: Vec<Value> = happened()
        .into_iter()
        .map(|c| {
            let mut item = json!({
                "id": format!("{SITE}/changelog#{}", change_id(c)),
                "url": format!("{SITE}/changelog#{}", change_id(c)),
                "title": clean(c),
                "content_text": c.body.0,
                "date_published": format!("{}T00:00:00Z", c.date.0),
                "tags": std::iter::once(kind(c).to_string())
                    .chain(
                        c.models
                            .iter()
                            .filter_map(|id| MODELS.iter().find(|m| m.id == *id))
                            .map(|m| m.name.0.into()),
                    )
                    .collect::<Vec<String>>(),
            });
            if let Some(src) = c.source.and_then(|k| source(&k)) {
                item["external_url"] = json!(src.url.0);
            }
            item
        })
        .collect();
    let feed = json!({
        "version": "https://jsonfeed.org/version/1.1",
        "title": FEED_TITLE,
        "description": FEED_ABOUT,
        "home_page_url": format!("{SITE}/changelog"),
        "feed_url": format!("{SITE}/feed.json"),
        "language": "en",
        "authors": [{ "name": "AI Toolbelt", "url": format!("{SITE}/") }],
        "items": items,
    });
    serde_json::to_string_pretty(&feed).expect("a feed is plain JSON") + "\n"
}

pub const FEED_TITLE: &str = "AI Toolbelt: what’s new";
const FEED_ABOUT: &str =
    "Model releases, price changes and updates to AI Toolbelt, each checked against the company’s own page.";

fn clean(c: &Change) -> String {
    c.title.0.replace(" (sources disagree)", " (sources disagree on this)")
}

fn kind(c: &Change) -> &'static str {
    if c.kind == News::Atlas { "Site update" } else { "Models" }
}

pub fn robots() -> String {
    if !listed() {
        return format!(
            "# A working copy of AI Toolbelt. The site itself is at {SITE}/\n\nUser-agent: *\nDisallow: /\n"
        );
    }
    let mut l = vec![
        "# AI Toolbelt welcomes search engines and AI assistants. Data is CC BY 4.0.".to_string(),
        format!("# Site map for AI assistants: {SITE}/llms.txt (full fact sheet: {SITE}/llms-full.txt)"),
        String::new(),
        "User-agent: *".into(),
        "Allow: /".into(),
        String::new(),
    ];
    l.extend(AI_CRAWLERS.iter().map(|a| format!("User-agent: {a}")));
    l.extend([
        "Allow: /".into(),
        String::new(),
        format!("Sitemap: {SITE}/sitemap.xml"),
        String::new(),
    ]);
    l.join("\n")
}

fn header() -> Vec<String> {
    vec![
        "# AI Toolbelt".into(),
        String::new(),
        "> Compare AI subscriptions, API pricing and models that run on your computer. Prices come from providers. \
            Index scores come from Artificial Analysis."
            .into(),
        String::new(),
        format!(
            "Site updated {}. Every API price and app plan last checked {}. Local AI research last checked {} \
                (new models, tool versions) / {} (rest). US prices before tax. Data is free to reuse under CC BY \
                4.0 with a link to {SITE}/, apart from Artificial Analysis scores, which are theirs to license.",
            DATES.updated.0,
            DATES.full_review.0,
            DATES.local.0,
            earlier_research(),
        ),
        String::new(),
    ]
}
/// A section of llms.txt, and which pages belong in it.
type Section<'a> = (&'a str, &'a dyn Fn(&str) -> bool);

/// The last day of each earlier round of Local AI research, newest first: "2026-11-29 and 2026-11-24".
fn earlier_research() -> String {
    let runs = rules::words::runs(&DATES.local_snapshots);
    let ends: Vec<String> = runs.iter().rev().skip(1).map(|(_, last)| last.iso()).collect();
    ends.join(" and ")
}

pub fn llms(pages: &[Page]) -> String {
    let mut l = header();
    l.extend([
        format!("A plain-text fact sheet with every price, score and memory figure: {SITE}/llms-full.txt"),
        format!(
            "Machine-readable open data (CC BY 4.0): {SITE}/data/models.json · {SITE}/data/benchmarks.json · \
                {SITE}/data/sources.json"
        ),
        String::new(),
    ]);
    let sections: [Section; 10] = [
        ("Choose an AI app or agent", &|p| {
            p == "/"
                || p == "/find"
                || p.starts_with("/for/")
                || p.starts_with("/apps")
                || p == "/agents"
                || p.starts_with("/agents/")
        }),
        ("API models and costs", &|p| {
            ["/models", "/pro", "/compare", "/cost"]
                .iter()
                .any(|s| p == *s || p.starts_with(&format!("{s}/")))
        }),
        ("Coding: tools, app builders and picks", &|p| {
            p == "/coding" || p.starts_with("/coding/")
        }),
        ("Images, video and voice", &|p| p == "/make"),
        ("Model shortlists by task", &|p| p.starts_with("/best")),
        ("Local AI: run AI on your own computer", &|p| {
            p == "/local"
                || (p.starts_with("/local/") && !p.starts_with("/local/models/") && !p.starts_with("/local/hardware/"))
        }),
        ("Local AI: open models", &|p| p.starts_with("/local/models/")),
        ("Local AI: hardware", &|p| p.starts_with("/local/hardware/")),
        ("Official benchmarks and sources", &|p| {
            p == "/benchmarks" || p == "/sources"
        }),
        ("About", &|p| p == "/methods" || p == "/changelog"),
    ];
    for (name, test) in sections {
        let list: Vec<&Page> = pages.iter().filter(|p| p.path != "/404" && test(&p.path)).collect();
        if list.is_empty() {
            continue;
        }
        l.extend([format!("## {name}"), String::new()]);
        for p in list {
            l.push(format!(
                "- [{}]({}): {}",
                full_title(p).trim_end_matches(" | AI Toolbelt"),
                url(&p.path),
                clip(&p.description, 158)
            ));
        }
        l.push(String::new());
    }
    l.join("\n")
}
pub fn llms_full() -> String {
    let mut l = header();
    let sec = |l: &mut Vec<String>, name: String, page: &str| {
        l.extend([
            format!("## {name}"),
            String::new(),
            format!("Source page: {}", url(page)),
            String::new(),
        ]);
    };
    sec(
        &mut l,
        format!(
            "AI app plans (US$ a month, allowances reviewed {})",
            DATES.plan_limits.0
        ),
        "/apps",
    );
    for a in APPS {
        let p = facts::PLANS.iter().find(|p| p.id == a.id).unwrap_or(&facts::PLANS[0]);
        let plans = p
            .plans
            .iter()
            .filter(|t| plan_hold(&a.id, &t.name).is_none())
            .map(|t| format!("{} ${}", t.name.0, rules::words::trim(t.price)))
            .collect::<Vec<_>>()
            .join("; ");
        l.extend([
            format!("### {} ({})", a.name.0, a.lab.0),
            String::new(),
            format!("{} Plans: {plans}.", summary(p)),
            format!("More: {}", url(&format!("/apps/{}", a.id.0))),
            String::new(),
        ]);
    }
    sec(
        &mut l,
        format!(
            "API models (official prices per 1M tokens, last checked in full on {})",
            DATES.full_review.0
        ),
        "/models",
    );
    let today = rules::today();
    for m in MODELS.iter().filter(|m| m.kind == ModelKind::General) {
        let p = rules::models::price_at(m, today);
        let next = m
            .superseded
            .and_then(|s| MODELS.iter().find(|x| x.id == s))
            .map_or("", |x| x.name.0);
        let facts: Vec<String> = [
            rules::models::retired(m, today).then(|| {
                format!(
                    "RETIRED on {}{}",
                    rules::words::date(m.retired.map_or("", |d| d.0)),
                    if next.is_empty() {
                        String::new()
                    } else {
                        format!(", replaced by {next}")
                    }
                )
            }),
            Some(p.map_or("pricing not published".into(), |p| {
                format!(
                    "{} input, {} output per 1M tokens",
                    rules::words::rate(p.input),
                    rules::words::rate(p.output)
                )
            })),
            rules::models::score(m).map(|a| {
                format!(
                    "Artificial Analysis Intelligence Index {}",
                    rules::words::fixed(a.index, 0)
                )
            }),
            m.context
                .map(|c| format!("context {} tokens", rules::words::ctx(Some(c)))),
        ]
        .into_iter()
        .flatten()
        .collect();
        l.push(format!(
            "- {} ({}): {}. {} {}",
            m.name.0,
            m.lab.0,
            facts.join("; "),
            m.summary.0,
            url(&path(m))
        ));
    }
    l.push(String::new());
    sec(&mut l, "Specialist models, each built for one job".into(), SPECIALISTS);
    for m in MODELS.iter().filter(|m| m.kind == ModelKind::Specialist) {
        l.push(format!(
            "- {} ({}): {} Cost: {} Who can use it: {}",
            m.name.0,
            m.lab.0,
            m.summary.0,
            m.cost.map_or("", |c| c.0),
            m.access.0
        ));
    }
    l.push(String::new());
    sec(
        &mut l,
        format!("Local AI: common questions (checked {})", DATES.local.0),
        "/local",
    );
    for (q, a) in site::local_page::questions() {
        l.extend([
            format!("### {}", q.replace('`', "")),
            String::new(),
            a.replace('`', ""),
            String::new(),
        ]);
    }
    sec(
        &mut l,
        format!(
            "Local AI: open models and the memory they need (checked {})",
            DATES.local.0
        ),
        "/local/models",
    );
    l.extend([
        "Memory figures are decimal GB for a short (8K-token) chat with a 3-bit or better build. A Mac can use about \
            three quarters of its memory for a model by default."
            .to_string(),
        String::new(),
    ]);
    for m in LOCAL_MODELS {
        l.push(format!(
            "- {} ({}): {} {}",
            m.name.0,
            m.lab.0,
            model_answer(m).replace('`', ""),
            url(&format!("/local/models/{}", m.id.0))
        ));
    }
    l.push(String::new());
    sec(
        &mut l,
        format!("Local AI: hardware (US prices before tax, checked {})", DATES.local.0),
        "/local/hardware",
    );
    for h in HARDWARE {
        let price = h.offer.usd.map_or(String::new(), |u| {
            format!(" US price: {} ({}).", site::local_kit::usd(u), h.offer.label.0)
        });
        l.push(format!(
            "- {}{} {}",
            machine_answer(h),
            price,
            url(&format!("/local/hardware/{}", h.id.0))
        ));
    }
    l.push(String::new());
    sec(&mut l, "Local AI: run your first model".into(), "/local/setup");
    let starter = LOCAL_MODELS
        .iter()
        .find(|m| m.id == "qwen3-5-4b")
        .unwrap_or(&LOCAL_MODELS[LOCAL_MODELS.len() - 1]);
    for (i, (n, t)) in quick_setup(starter).iter().enumerate() {
        l.push(format!("{}. {}: {}", i + 1, n, t.replace('`', "")));
    }
    l.extend([String::new(), "If something is wrong:".into(), String::new()]);
    for (q, a) in SETUP_FIXES {
        l.push(format!("- {}: {}", q.replace('`', ""), a.replace('`', "")));
    }
    l.push(String::new());
    l.extend([
        "## Official benchmarks and sources".to_string(),
        String::new(),
        format!(
            "Transcribed official lab benchmark tables ({}): {} ({SITE}/data/benchmarks.json)",
            crate::meta::tables_span(true),
            url("/benchmarks")
        ),
        format!(
            "All primary and independent sources with last-verified dates: {} ({SITE}/data/sources.json)",
            url("/sources")
        ),
        format!("Structured API and Local AI model catalogue: {SITE}/data/models.json"),
        String::new(),
        "## Methods".into(),
        String::new(),
        format!(
            "How prices, scores, memory fit and speed estimates are worked out: {}",
            url("/methods")
        ),
        String::new(),
    ]);
    let _ = machine;
    l.join("\n")
}

/// Reads a JSON file from data/, keeping its key order.
fn read(root: &Path, file: &str) -> Value {
    serde_json::from_str(&fs::read_to_string(root.join("data").join(file)).unwrap_or_default()).unwrap_or(Value::Null)
}
fn folder(root: &Path, dir: &str) -> Vec<Value> {
    read(root, &format!("{dir}/_order.json"))
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| f.as_str())
        .map(|f| read(root, &format!("{dir}/{f}.json")))
        .collect()
}
fn norm(s: &str) -> String {
    let mut o = String::new();
    for c in s.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            o.push(c);
        } else if !o.ends_with(' ') {
            o.push(' ');
        }
    }
    o.trim().into()
}
fn phrase(hay: &str, needle: &str) -> bool {
    !needle.is_empty() && format!(" {hay} ").contains(&format!(" {needle} "))
}
fn variants(name: &str) -> Vec<String> {
    let mut out = vec![norm(name)];
    let mut np = String::new();
    let mut skip = false;
    for c in name.chars() {
        if c == '(' {
            skip = true;
        } else if c == ')' {
            skip = false;
        } else if !skip {
            np.push(c);
        }
    }
    let np = norm(&np);
    if !np.is_empty() && !out.contains(&np) {
        out.push(np);
    }
    for part in name.split(" / ") {
        let p = norm(part);
        if p.len() >= 6 && !out.contains(&p) {
            out.push(p);
        }
    }
    out
}
fn benchmark_ids(tables: &[Value], name: &str, id: &str) -> Vec<String> {
    let vars = variants(name);
    let nid = norm(id);
    let other = |t: &str| t.to_lowercase().contains("preview") && !name.to_lowercase().contains("preview");
    tables
        .iter()
        .filter(|s| {
            let model = s["model"].as_str().unwrap_or("");
            let sm = norm(model);
            (!other(model)
                && (vars.iter().any(|v| phrase(&sm, v))
                    || (nid.len() >= 8 && phrase(&norm(s["id"].as_str().unwrap_or("")), &nid))))
                || s["columns"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|c| c.as_str())
                    .any(|c| !other(c) && vars.iter().any(|v| phrase(&norm(c), v)))
        })
        .filter_map(|s| s["id"].as_str().map(String::from))
        .collect()
}
fn n(v: f64) -> Value {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        json!(v as i64)
    } else {
        json!(v)
    }
}
fn opt<T>(v: Option<T>, f: impl Fn(T) -> Value) -> Value {
    v.map_or(Value::Null, f)
}

/// The three open data files, in the shape and key order they've always had.
pub fn data(root: &Path) -> [(String, String); 3] {
    let tables_raw = folder(root, "benchmarks/tables");
    // In the files the long table comes last. The download keeps the order it has always had.
    let tables: Vec<Value> = tables_raw
        .iter()
        .map(|t| {
            let mut out = Map::new();
            for (k, v) in t.as_object().into_iter().flatten() {
                if ![
                    "modelPage",
                    "localPage",
                    "columns",
                    "rows",
                    "notes",
                    "second_source_url",
                    "verification",
                ]
                .contains(&k.as_str())
                {
                    out.insert(k.clone(), v.clone());
                }
            }
            for k in ["columns", "rows", "notes", "second_source_url", "verification"] {
                if let Some(v) = t.get(k) {
                    out.insert(k.into(), v.clone());
                }
            }
            Value::Object(out)
        })
        .collect();
    let today = rules::today();
    let sources = |keys: &facts::List<facts::Text>| {
        keys.iter()
            .filter_map(|k| {
                facts::source(k).map(|s| json!({ "id": k.0, "title": s.title.0, "url": s.url.0, "type": s.covers.0 }))
            })
            .collect::<Vec<_>>()
    };
    let api: Vec<Value> = MODELS
        .iter()
        .map(|m| {
            let p = rules::models::price_at(m, today);
            // Prices announced for a later date, listed only beside a current price.
            let future: Vec<Value> = match (p, m.prices) {
                (Some(_), Some(all)) => all
                    .iter()
                    .filter(|x| x.from.0 > today)
                    .map(|x| {
                        json!({
                            "from": x.from.0,
                            "input": n(x.input),
                            "output": n(x.output),
                            "cached_input": opt(x.cached, n),
                        })
                    })
                    .collect(),
                _ => vec![],
            };
            json!({
                "id": m.id.0,
                "slug": slug(m),
                "url": format!("{SITE}{}", path(m)),
                "name": m.name.0,
                "lab": m.lab.0,
                "kind": m.kind.word(),
                "released": opt(m.released, |d| json!(d.0)),
                "access": m.access.0,
                "approved_partners_only": m.restricted,
                "cost_note": opt(m.cost, |c| json!(c.0)),
                "superseded_by": opt(m.superseded, |s| json!(s.0)),
                "retired_on": opt(m.retired, |r| json!(r.0)),
                "price_usd_per_1m": opt(p, |p| json!({
                    "input": n(p.input),
                    "output": n(p.output),
                    "cached_input": opt(p.cached, n),
                    "from": p.from.0,
                })),
                "scheduled_prices": future,
                "context_tokens": opt(m.context, |c| json!(c)),
                "max_input_tokens": opt(m.max_input, |c| json!(c)),
                "max_output_tokens": opt(m.max_output, |c| json!(c)),
                "modalities": m.modalities.0,
                "artificial_analysis": opt(m.aa, |a| json!({
                    "index": n(a.index),
                    "effort": a.effort.0,
                    "index_version": m.score_version.map_or(DATES.score_version.0, |v| v.0),
                    "cost_per_task_usd": n(a.task_cost),
                    "minutes_per_task": opt(a.task_minutes, n),
                    "url": opt(m.aa_url, |u| json!(u.0)),
                    "tier": "independent",
                })),
                "official_benchmark_sources": benchmark_ids(&tables, &m.name, &m.id),
                "sources": sources(&m.sources),
                "last_verified": m.verified.filter(|v| v.0 > DATES.full_review.0).map_or(DATES.full_review.0, |v| v.0),
            })
        })
        .collect();
    let local: Vec<Value> = LOCAL_MODELS
        .iter()
        .map(|m| {
            let builds: Vec<Value> = m
                .builds
                .iter()
                .map(|b| {
                    json!({
                        "id": b.id.0,
                        "label": b.label.0,
                        "publisher": b.publisher.0,
                        "format": b.format.word(),
                        "quant": b.quant.0,
                        "download_gb": opt(b.download_gb, n),
                        "runtimes": b.runtimes.iter().map(|r| r.word()).collect::<Vec<_>>(),
                        "repo": opt(b.repo, |r| json!(r.0)),
                        "ollama_tag": opt(b.ollama_tag, |t| json!(t.0)),
                        "needs": opt(b.needs, |t| json!(t.0)),
                    })
                })
                .collect();
            let srcs: Vec<Value> = m
                .sources
                .iter()
                .filter_map(|k| {
                    facts::local_source(k)
                        .map(|s| json!({ "id": k.0, "title": s.title.0, "url": s.url.0, "checked": s.date.0 }))
                })
                .collect();
            let mut dates: Vec<&str> = m
                .sources
                .iter()
                .filter_map(|k| facts::local_source(k))
                .map(|s| s.date.0)
                .filter(|d| d.len() == 10)
                .collect();
            dates.sort_unstable();
            json!({
                "id": m.id.0,
                "url": format!("{SITE}/local/models/{}", m.id.0),
                "name": m.name.0,
                "lab": m.lab.0,
                "released": opt(m.released, |d| json!(d.0)),
                "released_basis": m.released_basis.0,
                "total_params_b": opt(m.total_b, n),
                "active_params_b": opt(m.active_b, n),
                "architecture": m.arch.0,
                "context_tokens": m.ctx,
                "inputs": m.inputs.iter().map(|i| i.word()).collect::<Vec<_>>(),
                "license": m.license.0,
                "license_url": opt(m.license_url, |u| json!(u.0)),
                "model_card": m.card.0,
                "min_memory_gb_8k": if memory_hold(&m.id) { Value::Null } else { opt(m.min_gb, n) },
                "kv_cache_gb_per_8k_estimate": opt(m.kv_per8k, n),
                "size_class": m.size.word(),
                "artificial_analysis_index_rounded": opt(m.aa, |a| n(a.score)),
                "artificial_analysis_index_version": opt(m.aa, |a| json!(a.version.unwrap_or(DATES.score_version).0)),
                "agentic": opt(m.agentic, |a| json!({
                    "automation_bench_aa": n(a.automation_bench),
                    "terminal_bench": n(a.terminal_bench),
                    "terminal_bench_version": a.terminal_bench_version.map_or("4.0", |v| v.0),
                    "effort": opt(a.effort, |e| json!(e.0)),
                })),
                "official_benchmark_sources": benchmark_ids(&tables, &m.name, &m.id),
                "builds": builds,
                "sources": srcs,
                "last_verified": dates.last().copied().unwrap_or(DATES.updated.0),
            })
        })
        .collect();
    let pretty = |v: Value| serde_json::to_string_pretty(&v).unwrap_or_default();
    [
        (
            "data/models.json".into(),
            pretty(json!({
                "site": SITE,
                "generated": DATES.updated.0,
                "license": CC_BY,
                "license_exceptions": "Artificial Analysis scores, costs per task and speeds aren’t covered. Ask \
                    Artificial Analysis before reusing them. Product names belong to their owners.",
                "notes": format!(
                    "Prices from each lab’s own pricing page. Artificial Analysis scores are an independent (tier 2) \
                        source (Intelligence Index {}). Official lab benchmark tables are in benchmarks.json.",
                    DATES.score_version.0,
                ),
                "api_models": api,
                "local_models": local,
            })),
        ),
        (
            "data/benchmarks.json".into(),
            pretty(json!({
                "site": SITE,
                "generated": DATES.evidence.0,
                "license": CC_BY,
                "notes": "Official benchmark tables and charts transcribed from each lab’s own release post, \
                    evaluation PDF, or model card (tier 1). Conflicts across tables are preserved explicitly.",
                "benchmark_sources": tables,
                "conflicts": read(root, "benchmarks/conflicts.json"),
            })),
        ),
        (
            "data/sources.json".into(),
            pretty(json!({
                "site": SITE,
                "generated": DATES.evidence.0,
                "license": CC_BY,
                "notes": "All primary and independent sources behind AI Toolbelt’s API models, consumer app plans, \
                    Local AI specs/hardware, and transcribed official benchmark tables.",
                "sources": read(root, "benchmarks/reading-list.json"),
            })),
        ),
    ]
}
