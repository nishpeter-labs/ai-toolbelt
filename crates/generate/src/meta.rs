//! What each page says about itself to search engines and link previews: head tags and one schema.org graph.
use facts::{
    AGENTS, APPS, BUILDERS, DATES, HARDWARE, LOCAL_MODELS, MEDIA, MODELS, ModelKind, PLANS, READING, SHORTLISTS, TABLES,
};
use serde_json::{Value, json};
use site::{
    frame::{Page, SITE},
    local_answers::{SETUP_FIXES, machine_answer, memory_hold, model_answer, model_faq, quick_setup},
    local_kit::{installed, machine},
    model::{path, slug},
};

const NAME: &str = "AI Toolbelt";
const CC_BY: &str = "https://creativecommons.org/licenses/by/4.0/";
fn image(p: &str) -> (&'static str, &'static str) {
    if p == "/local" || p.starts_with("/local/") {
        (
            "/og-local.png",
            "AI Toolbelt: what AI can your computer run? Drawings of a laptop, a desktop and a graphics card.",
        )
    } else if p == "/benchmarks" || p == "/sources" {
        (
            "/og-benchmarks.png",
            "AI Toolbelt: AI benchmarks, as published. A grid of which labs published results each month.",
        )
    } else {
        (
            "/og.png",
            "AI Toolbelt: which AI should you use? The logo drawn as a stack of stone, green and black layers.",
        )
    }
}
/// When the page's facts were last checked.
/// When the official benchmark tables were published, first to last: "June to December 2026".
pub fn tables_span(long: bool) -> String {
    let released = || TABLES.iter().map(|t| t.released.0);
    rules::words::month_span(
        released().min().unwrap_or_default(),
        released().max().unwrap_or_default(),
        long,
    )
}

pub fn modified(p: &str) -> String {
    if p == "/local" || p.starts_with("/local/") {
        return DATES.local.0.into();
    }
    if p == "/" {
        return facts::advice("writing").updated.0.into();
    }
    if let Some(job) = p.strip_prefix("/for/") {
        return facts::ADVICE
            .iter()
            .find(|(k, _)| *k == job)
            .map_or(DATES.updated.0, |(_, a)| a.updated.0)
            .into();
    }
    if p.starts_with("/apps") {
        return DATES.apps.0.into();
    }
    if p == "/benchmarks" || p == "/sources" {
        return DATES.evidence.0.into();
    }
    if let Some(s) = p.strip_prefix("/models/")
        && let Some(m) = MODELS.iter().find(|m| m.kind == ModelKind::General && slug(m) == s)
    {
        let full = DATES.full_review.0;
        return m.verified.filter(|v| v.0 > full).map_or(full, |v| v.0).into();
    }
    DATES.updated.0.into()
}
/// Fit a description in n characters without cutting a sentence.
pub fn clip(s: &str, n: usize) -> String {
    let len = |t: &str| t.chars().count();
    if len(s) <= n {
        return s.into();
    }
    let mut sentences: Vec<&str> = vec![];
    let mut start = 0;
    let b = s.as_bytes();
    for i in 0..b.len() {
        if matches!(b[i], b'.' | b'!' | b'?') && i + 1 < b.len() && b[i + 1] == b' ' {
            sentences.push(&s[start..=i]);
            start = i + 2;
        }
    }
    sentences.push(&s[start..]);
    let mut out = String::new();
    for x in &sentences {
        let next = if out.is_empty() {
            x.to_string()
        } else {
            [out.as_str(), " ", x].concat()
        };
        if len(&next) > n {
            break;
        }
        out = next;
    }
    if !out.is_empty() {
        return out;
    }
    let first = sentences[0];
    let mut clauses: Vec<&str> = first.split_inclusive([',', ':', ';']).collect();
    while clauses.len() > 1 && len(&clauses.concat()) > n - 1 {
        clauses.pop();
    }
    let joined = clauses
        .concat()
        .trim_end()
        .trim_end_matches([',', ':', ';'])
        .to_string()
        + if clauses.len() > 1 || first.ends_with([',', ':', ';']) {
            "."
        } else {
            ""
        };
    if len(&joined) <= n {
        return joined;
    }
    let cut: String = s.chars().take(n - 1).collect();
    cut.rsplit_once(char::is_whitespace)
        .map_or(cut.clone(), |(a, _)| a.to_string())
        + "…"
}
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
pub fn full_title(p: &Page) -> String {
    if p.path == "/" {
        p.title.clone()
    } else {
        [p.title.as_str(), " | ", NAME].concat()
    }
}
pub fn url(path: &str) -> String {
    [SITE, if path == "/" { "/" } else { path }].concat()
}

fn crumbs(items: &[(&str, String)]) -> Value {
    json!({"@type": "BreadcrumbList", "itemListElement": items.iter().enumerate().map(
        |(i, (n, p))| json!({ "@type": "ListItem", "position": i + 1, "name": n, "item": url(p) }),
    ).collect::<Vec<_>>()})
}
fn item_list(u: &str, name: &str, items: impl IntoIterator<Item = (String, String)>) -> Value {
    let items: Vec<_> = items.into_iter().collect();
    json!({
        "@type": "ItemList",
        "@id": format!("{u}#list"),
        "name": name,
        "numberOfItems": items.len(),
        "itemListElement": items.iter().enumerate().map(
            |(i, (n, p))| json!({ "@type": "ListItem", "position": i + 1, "name": n, "url": url(p) }),
        ).collect::<Vec<_>>(),
    })
}
fn faq(u: &str, list: &[(String, String)]) -> Value {
    json!({"@type": "FAQPage", "@id": format!("{u}#faq"), "mainEntity": list.iter().map(
        |(q, a)| json!({
            "@type": "Question",
            "name": q.replace('`', ""),
            "acceptedAnswer": { "@type": "Answer", "text": a.replace('`', "") },
        }),
    ).collect::<Vec<_>>()})
}
fn num(v: f64) -> Value {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        json!(v as i64)
    } else {
        json!(v)
    }
}
fn dataset(u: &str, name: &str, description: &str, modified: &str, download: Option<&str>) -> Value {
    let mut d = json!({
        "@type": "Dataset",
        "@id": format!("{u}#dataset"),
        "name": name,
        "description": description,
        "url": u,
        "license": CC_BY,
        "creator": { "@id": format!("{SITE}/#organization") },
        "dateModified": modified,
        "isAccessibleForFree": true,
    });
    if let Some(f) = download {
        d["distribution"] = json!([{
            "@type": "DataDownload",
            "encodingFormat": "application/json",
            "contentUrl": format!("{SITE}/data/{f}"),
        }]);
    }
    d
}

/// The page's type, what it's about, and its own nodes.
fn nodes(
    p: &Page,
    u: &str,
    description: &str,
    modified: &str,
) -> (&'static str, Option<Value>, Vec<Value>, Option<Value>) {
    let parts: Vec<&str> = p.path.split('/').filter(|x| !x.is_empty()).collect();
    let org = |n: &str| json!({ "@type": "Organization", "name": n });
    let free = json!({ "@type": "Offer", "price": 0, "priceCurrency": "USD" });
    let crumb = |items: &[(&str, String)]| Some(crumbs(items));
    match (p.path.as_str(), parts.as_slice()) {
        ("/apps", _) => (
            "CollectionPage",
            None,
            vec![item_list(
                u,
                "AI apps compared",
                APPS.iter().map(|a| (a.name.0.into(), format!("/apps/{}", a.id.0))),
            )],
            None,
        ),
        ("/best", _) => (
            "CollectionPage",
            None,
            vec![item_list(
                u,
                "Model shortlists by task",
                SHORTLISTS
                    .iter()
                    .map(|t| (t.name.0.into(), format!("/best/{}", t.id.0))),
            )],
            None,
        ),
        (site::agents::PATH, _) => (
            "CollectionPage",
            None,
            vec![item_list(
                u,
                "AI agents compared",
                AGENTS
                    .iter()
                    .map(|a| (a.name.0.into(), format!("{}#{}", site::agents::PATH, a.id.0))),
            )],
            None,
        ),
        (site::make::PATH, _) => (
            "CollectionPage",
            None,
            vec![item_list(
                u,
                "The best AI for images, video and voice",
                MEDIA.iter().map(|m| (m.name.0.into(), site::make::PATH.into())),
            )],
            None,
        ),
        (site::builders::PATH, _) => (
            "CollectionPage",
            None,
            vec![item_list(
                u,
                "AI app builders compared",
                BUILDERS
                    .iter()
                    .map(|b| (b.name.0.into(), format!("{}#{}", site::builders::PATH, b.id.0))),
            )],
            None,
        ),
        ("/methods", _) => ("AboutPage", None, vec![], None),
        ("/models", _) => (
            "WebPage",
            None,
            vec![json!({
                "@id": format!("{u}#dataset"),
                "@type": "Dataset",
                "name": "AI Toolbelt API model prices and benchmark scores",
                "description": format!(
                    "Official API prices, limits and Artificial Analysis Intelligence Index scores for {} AI models.",
                    rules::models::active().count(),
                ),
                "url": u,
                "license": CC_BY,
                "creator": { "@type": "Organization", "name": NAME, "url": format!("{SITE}/") },
                "dateModified": DATES.updated.0,
                "isAccessibleForFree": true,
                "distribution": [{
                    "@type": "DataDownload",
                    "encodingFormat": "application/json",
                    "contentUrl": format!("{SITE}/data/models.json"),
                }],
            })],
            None,
        ),
        ("/benchmarks", _) => {
            let mut cites: Vec<&str> = vec![];
            for t in TABLES {
                if t.url.starts_with("https://") && !cites.contains(&t.url.0) {
                    cites.push(t.url.0);
                }
            }
            let mut d = dataset(
                u,
                &format!(
                    "AI Toolbelt: official AI lab benchmark results ({})",
                    tables_span(false)
                ),
                description,
                modified,
                Some("benchmarks.json"),
            );
            d["citation"] = json!(cites);
            (
                "CollectionPage",
                None,
                vec![d],
                crumb(&[(NAME, "/".into()), ("Official benchmarks", "/benchmarks".into())]),
            )
        }
        ("/sources", _) => (
            "CollectionPage",
            None,
            vec![dataset(
                u,
                "AI Toolbelt: sources and citations",
                &format!(
                    "All {} primary and independent sources behind AI Toolbelt, with last-verified dates.",
                    READING.len()
                ),
                modified,
                Some("sources.json"),
            )],
            crumb(&[(NAME, "/".into()), ("Sources and citations", "/sources".into())]),
        ),
        ("/local", _) => (
            "WebPage",
            Some(json!({
                "@type": "WebApplication",
                "@id": format!("{u}#app"),
                "name": "AI Toolbelt Local AI",
                "url": u,
                "applicationCategory": "UtilitiesApplication",
                "operatingSystem": "Any (runs in the browser)",
                "description": description,
                "isAccessibleForFree": true,
                "offers": free,
                "publisher": { "@id": format!("{SITE}/#organization") },
            })),
            vec![faq(u, &site::local_page::questions())],
            None,
        ),
        ("/local/models", _) => (
            "CollectionPage",
            None,
            vec![
                dataset(
                    u,
                    "AI Toolbelt Local AI: open models and the memory they need",
                    &format!(
                        "Open-weight AI models with their exact downloadable builds, download sizes, memory needed, \
                            licences and context, checked {modified}."
                    ),
                    modified,
                    Some("models.json"),
                ),
                item_list(
                    u,
                    "Open AI models you can run locally",
                    LOCAL_MODELS
                        .iter()
                        .map(|m| (m.name.0.into(), format!("/local/models/{}", m.id.0))),
                ),
            ],
            crumb(&[("Local AI", "/local".into()), ("Models", "/local/models".into())]),
        ),
        ("/local/hardware", _) => (
            "CollectionPage",
            None,
            vec![
                dataset(
                    u,
                    "AI Toolbelt Local AI: hardware for running AI models",
                    &format!(
                        "Macs, mini PCs, laptops and graphics cards with usable memory, memory bandwidth, US prices \
                            and the biggest open model each runs, checked {modified}."
                    ),
                    modified,
                    None,
                ),
                item_list(
                    u,
                    "Hardware for running AI locally",
                    HARDWARE
                        .iter()
                        .map(|h| (h.name.0.into(), format!("/local/hardware/{}", h.id.0))),
                ),
            ],
            crumb(&[("Local AI", "/local".into()), ("Hardware", "/local/hardware".into())]),
        ),
        ("/local/setup", _) => {
            let starter = LOCAL_MODELS
                .iter()
                .find(|m| m.id == "qwen3-5-4b")
                .unwrap_or(&LOCAL_MODELS[LOCAL_MODELS.len() - 1]);
            let steps: Vec<Value> = quick_setup(starter)
                .iter()
                .enumerate()
                .map(|(i, (n, t))| {
                    json!({
                        "@type": "HowToStep",
                        "position": i + 1,
                        "name": n,
                        "text": t.replace('`', ""),
                        "url": format!("{u}#step-{}", i + 1),
                    })
                })
                .collect();
            (
                "WebPage",
                None,
                vec![
                    json!({
                        "@type": "HowTo",
                        "@id": format!("{u}#howto"),
                        "name": "How to run an AI model on your own computer",
                        "description": format!(
                            "Run {} locally with Ollama, check it is using your graphics, and test it.",
                            starter.name.0,
                        ),
                        "tool": [{ "@type": "HowToTool", "name": "Ollama" }],
                        "step": steps,
                    }),
                    faq(
                        u,
                        &SETUP_FIXES
                            .iter()
                            .map(|(q, a)| (q.to_string(), a.to_string()))
                            .collect::<Vec<_>>(),
                    ),
                ],
                crumb(&[("Local AI", "/local".into()), ("Setup", "/local/setup".into())]),
            )
        }
        ("/local/cost", _) => (
            "WebPage",
            Some(json!({
                "@type": "WebApplication",
                "@id": format!("{u}#app"),
                "name": "Local AI vs cloud API cost calculator",
                "url": u,
                "applicationCategory": "FinanceApplication",
                "operatingSystem": "Any (runs in the browser)",
                "isAccessibleForFree": true,
                "offers": free,
                "publisher": { "@id": format!("{SITE}/#organization") },
            })),
            vec![],
            crumb(&[("Local AI", "/local".into()), ("Local vs cloud", "/local/cost".into())]),
        ),
        (_, ["local", "models", id]) => match LOCAL_MODELS.iter().find(|m| m.id == *id) {
            Some(m) => {
                let mut about = json!({
                    "@type": "SoftwareApplication",
                    "@id": format!("{u}#model"),
                    "name": m.name.0,
                    "applicationCategory": "Open-weight AI model",
                    "description": model_answer(m).replace('`', ""),
                    "creator": org(&m.lab),
                });
                if let Some(r) = m.released {
                    about["datePublished"] = json!(r.0);
                }
                about["license"] = json!(m.license_url.map_or(m.license.0, |l| l.0));
                if !memory_hold(&m.id)
                    && let Some(g) = m.min_gb
                {
                    about["memoryRequirements"] = json!(format!(
                        "About {} GB for the smallest build at an 8K context",
                        rules::local::gb(g)
                    ));
                }
                about["sameAs"] = json!(m.card.0);
                about["isAccessibleForFree"] = json!(true);
                (
                    "WebPage",
                    Some(about),
                    vec![faq(u, &model_faq(m))],
                    crumb(&[
                        ("Local AI", "/local".into()),
                        ("Models", "/local/models".into()),
                        (&m.name, p.path.clone()),
                    ]),
                )
            }
            None => ("WebPage", None, vec![], None),
        },
        (_, ["local", "hardware", id]) => match HARDWARE.iter().find(|h| h.id == *id) {
            Some(h) => {
                let mut thing = json!({
                    "@id": format!("{u}#machine"),
                    "name": h.name.0,
                    "brand": { "@type": "Brand", "name": h.maker.0 },
                    "category": h.category.0,
                    "description": machine_answer(h),
                });
                if let Some(m) = machine(h) {
                    thing["additionalProperty"] = json!([{
                        "@type": "PropertyValue",
                        "name": "Usable memory for AI models",
                        "value": num(m.usable()),
                        "unitText": "GB",
                    }]);
                }
                let about = if let Some(usd) = h.offer.usd {
                    let mut o = json!({ "@type": "Offer", "price": num(usd), "priceCurrency": "USD" });
                    if let Some(s) = h.offer.src.and_then(|k| facts::local_source(&k)) {
                        o["url"] = json!(s.url.0);
                    }
                    o["description"] = json!(format!("{}, checked {}", h.offer.label.0, h.offer.checked.0));
                    let mut t = json!({ "@type": "Product" });
                    for (k, v) in thing.as_object().into_iter().flatten() {
                        t[k] = v.clone();
                    }
                    t["offers"] = o;
                    t
                } else {
                    let mut t = json!({ "@type": "Thing" });
                    for (k, v) in thing.as_object().into_iter().flatten() {
                        t[k] = v.clone();
                    }
                    t
                };
                let _ = installed(h);
                (
                    "WebPage",
                    Some(about),
                    vec![],
                    crumb(&[
                        ("Local AI", "/local".into()),
                        ("Hardware", "/local/hardware".into()),
                        (&h.name, p.path.clone()),
                    ]),
                )
            }
            None => ("WebPage", None, vec![], None),
        },
        (_, ["apps", id]) => {
            match PLANS.iter().find(|a| a.id == *id) {
                Some(a) => {
                    let lab = APPS.iter().find(|x| x.id == a.id).map_or("", |x| x.lab.0);
                    let offers: Vec<Value> = a
                        .plans
                        .iter()
                        .filter(|pl| site::plans::plan_hold(&a.id, &pl.name).is_none())
                        .map(|pl| json!({
                            "@type": "Offer",
                            "name": pl.name.0,
                            "price": num(pl.price),
                            "priceCurrency": "USD",
                            "priceSpecification": {
                                "@type": "UnitPriceSpecification",
                                "price": num(pl.price),
                                "priceCurrency": "USD",
                                "referenceQuantity": { "@type": "QuantitativeValue", "value": 1, "unitCode": "MON" },
                            },
                        })).collect();
                    (
                        "WebPage",
                        Some(json!({
                            "@type": "SoftwareApplication",
                            "@id": format!("{u}#app"),
                            "name": a.name.0,
                            "applicationCategory": "AI assistant",
                            "creator": org(lab),
                            "offers": offers,
                        })),
                        vec![],
                        crumb(&[("Apps", "/apps".into()), (&a.name, p.path.clone())]),
                    )
                }
                None => ("WebPage", None, vec![], None),
            }
        }
        (_, ["models", s]) if *s == "specialist-models" => (
            "WebPage",
            None,
            vec![],
            crumb(&[("Models", "/models".into()), ("Specialist models", p.path.clone())]),
        ),
        (_, ["models", s]) => match MODELS.iter().find(|m| m.kind == ModelKind::General && slug(m) == *s) {
            Some(m) => {
                let mut about = json!({
                    "@type": "SoftwareApplication",
                    "@id": format!("{u}#model"),
                    "name": m.name.0,
                    "applicationCategory": "AI model (API)",
                    "description": m.summary.0,
                    "creator": org(&m.lab),
                });
                if let Some(r) = m.released {
                    about["datePublished"] = json!(r.0);
                }
                (
                    "WebPage",
                    Some(about),
                    vec![],
                    crumb(&[("Models", "/models".into()), (&m.name, p.path.clone())]),
                )
            }
            None => ("WebPage", None, vec![], None),
        },
        (_, ["best", id]) => match SHORTLISTS.iter().find(|t| t.id == *id) {
            Some(t) if site::best::hold(t).is_none() => (
                "WebPage",
                None,
                vec![item_list(
                    u,
                    &format!("Best API models for {}", t.name.to_lowercase()),
                    t.models
                        .iter()
                        .filter_map(|id| MODELS.iter().find(|m| m.id == *id))
                        .map(|m| (m.name.0.into(), path(m))),
                )],
                crumb(&[("Shortlists", "/best".into()), (&t.name, p.path.clone())]),
            ),
            Some(t) => (
                "CollectionPage",
                None,
                vec![],
                crumb(&[("Shortlists", "/best".into()), (&t.name, p.path.clone())]),
            ),
            None => ("WebPage", None, vec![], None),
        },
        (_, ["for", id]) => match rules::apps::task(id) {
            Some(t) => {
                let picks = rules::apps::pick(
                    &rules::apps::Need::new(t, facts::Band::Occasional),
                    rules::apps::ANY_BUDGET,
                );
                (
                    "WebPage",
                    None,
                    vec![item_list(
                        u,
                        &format!("AI app plans for {}, cheapest first", t.short.to_lowercase()),
                        picks.fit.iter().map(|r| {
                            (
                                format!("{} ({} plan)", r.app.name.0, r.plan.name.0),
                                format!("/apps/{}", r.app.id.0),
                            )
                        }),
                    )],
                    None,
                )
            }
            None => ("WebPage", None, vec![], None),
        },
        _ => ("WebPage", None, vec![], None),
    }
}

/// Whether search engines should list this build. Vercel names the project's main address and says when a build
/// is only a preview; any build whose main address isn't the site's own, such as a working copy, stays unlisted.
pub fn listed() -> bool {
    listed_on(
        std::env::var("VERCEL_ENV").ok().as_deref(),
        std::env::var("VERCEL_PROJECT_PRODUCTION_URL").ok().as_deref(),
    )
}

fn listed_on(build: Option<&str>, address: Option<&str>) -> bool {
    let ours = SITE.trim_start_matches("https://");
    build != Some("preview") && address.is_none_or(|a| a == ours)
}

/// The head tags a page adds after the shared ones.
pub fn head(p: &Page) -> String {
    let found = p.path != "/404";
    let index = found && listed();
    let u = url(&p.path);
    let title = if found {
        full_title(p)
    } else {
        ["Page not found | ", NAME].concat()
    };
    let description = clip(&p.description, 158);
    let (img, alt) = image(&p.path);
    let modified = modified(&p.path);
    let mut tags = vec![
        format!("<title>{}</title>", esc(&title)),
        format!("<meta name=\"description\" content=\"{}\">", esc(&description)),
        if index {
            format!("<link rel=\"canonical\" href=\"{}\">", esc(&u))
        } else {
            "<meta name=\"robots\" content=\"noindex\">".into()
        },
    ];
    if index {
        tags.push("<meta name=\"robots\" content=\"index, follow, max-snippet:-1, max-image-preview:large\">".into());
    }
    if p.path == "/" || p.path == "/changelog" {
        tags.push(format!(
            "<link rel=\"alternate\" type=\"application/atom+xml\" title=\"{}\" href=\"/feed.xml\">",
            esc(crate::feeds::FEED_TITLE)
        ));
        tags.push(format!(
            "<link rel=\"alternate\" type=\"application/feed+json\" title=\"{}\" href=\"/feed.json\">",
            esc(crate::feeds::FEED_TITLE)
        ));
    }
    let image = format!("{SITE}{img}");
    for (k, v) in [
        ("og:site_name", NAME.to_string()),
        ("og:type", "website".into()),
        ("og:locale", "en_US".into()),
        ("og:title", title.clone()),
        ("og:description", description.clone()),
        ("og:url", u.clone()),
        ("og:image", image.clone()),
        ("og:image:width", "1200".into()),
        ("og:image:height", "630".into()),
        ("og:image:alt", alt.into()),
    ] {
        tags.push(format!("<meta property=\"{k}\" content=\"{}\">", esc(&v)));
    }
    for (k, v) in [
        ("twitter:card", "summary_large_image".to_string()),
        ("twitter:title", title.clone()),
        ("twitter:description", description.clone()),
        ("twitter:image", image.clone()),
        ("twitter:image:alt", alt.into()),
    ] {
        tags.push(format!("<meta name=\"{k}\" content=\"{}\">", esc(&v)));
    }
    if index {
        let (kind, about, own, crumb) = nodes(p, &u, &description, &modified);
        let mut page = json!({
            "@type": kind,
            "@id": format!("{u}#webpage"),
            "url": u,
            "name": title,
            "description": description,
            "isPartOf": { "@id": format!("{SITE}/#website") },
            "publisher": { "@id": format!("{SITE}/#organization") },
            "inLanguage": "en",
            "dateModified": modified,
            "primaryImageOfPage": {
                "@type": "ImageObject",
                "url": image,
                "width": 1200,
                "height": 630,
                "caption": alt,
            },
        });
        let crumb = crumb.map(|mut c| {
            let mut out = json!({ "@id": format!("{u}#breadcrumb") });
            for (k, v) in c.as_object_mut().into_iter().flatten() {
                out[k] = v.clone();
            }
            out
        });
        if crumb.is_some() {
            page["breadcrumb"] = json!({ "@id": format!("{u}#breadcrumb") });
        }
        if let Some(a) = &about {
            let id = a["@id"].clone();
            page["about"] = json!({ "@id": id });
            page["mainEntity"] = json!({ "@id": a["@id"].clone() });
        }
        let mut graph = vec![
            json!({
                "@type": "Organization",
                "@id": format!("{SITE}/#organization"),
                "name": NAME,
                "url": format!("{SITE}/"),
                "logo": {
                    "@type": "ImageObject",
                    "url": format!("{SITE}/apple-touch-icon.png"),
                    "width": 180,
                    "height": 180,
                },
                "description": "Compare AI subscriptions, estimate API costs and see which models fit your computer.",
            }),
            json!({
                "@type": "WebSite",
                "@id": format!("{SITE}/#website"),
                "name": NAME,
                "alternateName": SITE.trim_start_matches("https://"),
                "url": format!("{SITE}/"),
                "description": "A guide to choosing an AI app, an API model or a model to run locally.",
                "publisher": { "@id": format!("{SITE}/#organization") },
                "inLanguage": "en",
            }),
            page,
        ];
        graph.extend(crumb);
        graph.extend(about);
        graph.extend(own);
        let ld = serde_json::to_string(&json!({ "@context": "https://schema.org", "@graph": graph }))
            .unwrap_or_default()
            .replace('<', "\\u003c");
        tags.push(format!("<script type=\"application/ld+json\">{ld}</script>"));
    }
    tags.join("")
}

#[cfg(test)]
mod tests {
    use super::listed_on;

    #[test]
    fn only_the_site_itself_is_listed() {
        assert!(listed_on(None, None), "a build on a computer matches the site");
        assert!(listed_on(Some("production"), Some("aitoolbelt.site")));
        assert!(
            !listed_on(Some("production"), Some("copy.example.com")),
            "a copy elsewhere"
        );
        assert!(
            !listed_on(Some("preview"), Some("aitoolbelt.site")),
            "a preview of the site"
        );
    }
}
