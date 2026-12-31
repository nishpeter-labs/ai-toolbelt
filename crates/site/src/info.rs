//! Pages about the site itself: what's new, how it works, and the page for an address that isn't here.
use crate::{
    bits::{day, disputed, fold, icon, out},
    frame::{Page, REPO, Section},
    icon::Icon,
    model::path,
};
use facts::{CAD_PER_USD, CHANGES, Change, DATES, GLOSSARY, MODELS, News, SOURCES};
use maud::{Html, html};
use rules::{
    models::RATINGS,
    prices::{effort_example, price_rules, recent_steps, speed_rules},
    say, today,
    words::{date, fixed, money, month, trim},
};

fn short_day(iso: &str) -> String {
    date(iso).rsplit_once(' ').map_or(String::new(), |(d, _)| d.into())
}

/// API prices that change on a known day: the old rate, the day it ends, and the new one.
pub fn price_steps() -> Html {
    let steps = recent_steps();
    if steps.is_empty() {
        return html! {};
    }
    let now = today();
    let dollars = |p: [f64; 2]| {
        p.map(|v| if v.fract() == 0.0 { say_n(v) } else { money(v) })
            .join(" / ")
    };
    html! {
        section.plate.price-steps data-theme="dark" aria-labelledby="steps-title" {
            h2 #steps-title .display { "Prices with a change date" }
            p { "Input / output, in US dollars per 1M tokens" }
            ul {
                @for s in &steps {
                    @let ahead = s.from.as_str() > now;
                    @let times = [s.after[0] / s.before[0], s.after[1] / s.before[1]];
                    @let what = if times.iter().all(|t| *t == 2.0) {
                        if ahead { "Doubles" } else { "Doubled" }
                    } else if times[0] > 1.0 {
                        if ahead { "Goes up" } else { "Went up" }
                    } else if ahead {
                        "Goes down"
                    } else {
                        "Went down"
                    };
                    li class=[ahead.then_some("is-ahead")] {
                        div {
                            a href=(path(s.model)) { (s.model.name.0) }
                            @if let Some(t) = s.tier { " (" (t) ")" }
                            small { (what) " on " (day(&s.from, date(&s.from))) }
                        }
                        span.steps-change {
                            (dollars(s.before))
                            " "
                            i aria-label="becomes" { "→" }
                            " "
                            strong { (dollars(s.after)) }
                        }
                    }
                }
            }
        }
    }
}
fn say_n(v: f64) -> String {
    ["$", &trim(v)].concat()
}

/// An entry's address on this page: its day and the first words of its title, as "2026-12-21-botdev-joins-the-local".
/// The feeds link to it, so it stays the same once published.
pub fn change_id(c: &Change) -> String {
    let words = rules::models::slug(&c.title.0.replace(" (sources disagree)", ""));
    let short: Vec<&str> = words.split('-').take(6).collect();
    [c.date.0, "-", &short.join("-")].concat()
}

fn entry(c: &Change) -> Html {
    let ahead = c.date.0 > today();
    html! {
        article.timeline-entry id=(change_id(c)) {
            div {
                (day(&c.date, short_day(&c.date)))
                span
                    class={
                        "pill"
                        (if ahead {" pill-amber"} else if c.kind == News::Atlas {""} else {" pill-emerald"})
                    } {
                    (if ahead {"Coming up"} else if c.kind == News::Atlas {"Site update"} else {"Models"})
                }
            }
            div {
                h3 { (disputed(&c.title)) }
                p { (c.body.0) }
                @let src = c.source.and_then(|k| facts::source(&k));
                @if !c.models.is_empty() || src.is_some() {
                    div.timeline-links {
                        @for id in c.models {
                            @if let Some(m) = MODELS.iter().find(|m| m.id == *id) {
                                a.pill href=(path(m)) { (m.name.0) }
                            }
                        }
                        @if let Some(s) = src {
                            a.text-link href=(s.url.0) target="_blank" rel="noopener noreferrer" {
                                "Source "
                                (icon(Icon::ExternalLink, 12))
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn changelog() -> Page {
    let mut months: Vec<(&str, Vec<&Change>)> = vec![];
    for c in CHANGES {
        let key = &c.date.0[..7];
        match months.iter_mut().find(|(k, _)| *k == key) {
            Some((_, list)) => list.push(c),
            None => months.push((key, vec![c])),
        }
    }
    let checked = &DATES.updated.0[..7];
    let name = |key: &str| month(&[key, "-01"].concat());
    let body = html! {
        section.page-hero {
            div.container {
                h1.page-title { "What’s new" }
                p.page-lead {
                    "Model releases, price changes and updates to this guide, newest first. Announced changes that "
                    "haven’t happened yet are at the top. To follow along in a feed reader, use the "
                    a href="/feed.xml" { "Atom feed" }
                    " or the "
                    a href="/feed.json" { "JSON feed" }
                    "."
                }
                (price_steps())
            }
        }
        div.container.timeline {
            @for (key, items) in months.iter().filter(|(k, _)| *k >= checked) {
                section.timeline-month { h2 { (name(key)) } div { @for c in items { (entry(c)) } } }
            }
            @let older: Vec<_> = months.iter().filter(|(k, _)| *k < checked).collect();
            @if !older.is_empty() {
                section.timeline-month.is-older {
                    h2 { "Earlier" }
                    div {
                        @for (key, items) in older {
                            (fold(
                                None,
                                None,
                                &name(key),
                                &if items.len() == 1 {
                                    "1 update".into()
                                } else {
                                    [items.len().to_string().as_str(), " updates"].concat()
                                },
                                html! {@for c in items {(entry(c))}},
                            ))
                        }
                    }
                }
            }
        }
    };
    Page {
        path: "/changelog".into(),
        title: "What’s new in AI models and prices".into(),
        description:
            "Model releases and price changes, checked against each company’s own pages, plus announced price changes \
                still to come."
                .into(),
        section: Section::About,
        active: "",
        styles: &["info"],
        terms: &[],
        tool: None,
        body,
    }
}

fn method(id: &str, title: &str, figure: Option<Html>, text: Html) -> Html {
    html! {
        section id=(id) class={ "method" @if figure.is_some() { " has-figure" } } {
            h2 { (title) }
            div.method-text { (text) }
            @if let Some(f) = figure { (f) }
        }
    }
}
fn cost_figure() -> Html {
    html! {
        figure.method-figure {
            figcaption { "Example: 100K tokens in, 10K out, at $2 and $10 per 1M" }
            div.sum-rows {
                p { span { "Input" } b { "100K × $2" } strong { "$0.20" } }
                p { span { "Output" } b { "10K × $10" } strong { "$0.10" } }
            }
            div.sum-bar aria-hidden="true" { i style="flex-grow:2" { "Input" } i style="flex-grow:1" { "Output" } }
            p.sum-total { span { "One request" } strong { "$0.30" } }
        }
    }
}
fn at(share: f64) -> String {
    [fixed(share * 100.0, 2).as_str(), "%"].concat()
}
fn score_figure() -> Html {
    /// Where the drawn scale starts and ends.
    const LOW: u32 = 20;
    const HIGH: u32 = 70;
    let capable = RATINGS[2].0;
    html! {
        figure.method-figure {
            figcaption { "The word we use for each Intelligence Index score" }
            div.band-bar
                role="img"
                aria-label={
                    "Basic below "
                    (capable)
                    @for (from, name) in RATINGS.iter().rev() { ", " (name) " from " (from) }
                } {
                span style={ "flex-grow:" (capable - LOW) } { "Basic" }
                @for (i, (from, name)) in RATINGS.iter().enumerate().rev() {
                    @let to = if i == 0 {HIGH} else {RATINGS[i - 1].0};
                    span style={ "flex-grow:" (to - from) } { (name) }
                }
            }
            div.band-scale aria-hidden="true" {
                @for (v, _) in RATINGS {
                    span style={ "left:" (at(f64::from(v - LOW) / f64::from(HIGH - LOW))) } { (v) }
                }
            }
        }
    }
}
fn fit_figure() -> Html {
    let parts = [
        ("Kept for the system", "16", "stone"),
        ("The model’s download", "34", "jade"),
        ("Conversation memory", "2", "mint"),
        ("The app, 8%", "2.7", "mint"),
        ("Free", "9.3", "glass"),
    ];
    html! {
        figure.method-figure {
            figcaption { "Example: a 34 GB model on a 64 GB Mac" }
            div.fit-bar aria-hidden="true" {
                @for (_, gb, tone) in parts { i class={ "is-" (tone) } style={ "flex-grow:" (gb) } {} }
            }
            ul.fit-parts {
                @for (name, gb, tone) in parts { li { i class={ "is-" (tone) } {} (name) b { (gb) " GB" } } }
            }
            p.fit-verdict {
                "9.3 of the 48 GB a model can use stays free. That’s over 10%, so it’s an “Estimated fit”."
            }
        }
    }
}
fn speed_figure() -> Html {
    html! {
        figure.method-figure {
            figcaption { "Example: a dense 16 GB model on memory that moves 400 GB a second" }
            p.speed-sum {
                span { b { "400 GB/s" } "bandwidth" }
                em { "÷" }
                span { b { "16 GB" } "read per token" }
                em { "×" }
                span { b { "50–80%" } "efficiency" }
            }
            div.band-bar.is-speed role="img" aria-label="12.5 to 20 tokens a second, which counts as Comfortable" {
                @for (name, from, to) in [("Slow", 0, 8), ("Comfortable", 8, 25), ("Fast", 25, 40)] {
                    span style={ "flex-grow:" (to - from) } { (name) }
                }
                i style={ "left:" (at(12.5 / 40.0)) ";right:" (at(1.0 - 20.0 / 40.0)) } {}
            }
            div.band-scale aria-hidden="true" {
                @for v in [8, 25] { span style={ "left:" (at(f64::from(v) / 40.0)) } { (v) } }
            }
            p.sum-total { span { "Tokens a second" } strong { "12.5–20" } }
        }
    }
}

const CONTENTS: [(&str, &str); 14] = [
    ("about", "About AI Toolbelt"),
    ("prices", "Prices"),
    ("scores", "Scores"),
    ("effort", "Effort and what it costs"),
    ("speed-tiers", "Speed tiers"),
    ("pricing-rules", "Rules the calculator applies"),
    ("apps", "Apps, plans and ratings"),
    ("local-ai", "Local AI: will it fit?"),
    ("local-speed", "Local AI: how fast?"),
    ("local-answers", "Quick answers and machine pages"),
    ("questions", "Common questions"),
    ("data", "Using the data"),
    ("h-glossary", "Glossary"),
    ("h-sources", "API and app sources"),
];

pub fn methods() -> Page {
    let mut seen = vec![];
    let sources: Vec<_> = SOURCES
        .iter()
        .filter(|(_, s)| {
            let fresh = !seen.contains(&s.url.0);
            seen.push(s.url.0);
            fresh
        })
        .collect();
    let body = html! {
        section.page-hero {
            div.container {
                h1.page-title { "How it works" }
                p.page-lead { "Where every number on AI Toolbelt comes from, what it means, and what it leaves out." }
                nav.methods-index aria-label="On this page" {
                    @for (id, title) in CONTENTS { a href={ "#" (id) } { (title) } }
                }
            }
        }
        div.container {
            div.methods {
                (method(
                    "about",
                    "About AI Toolbelt",
                    None,
                    html! {
                        p {
                            "AI Toolbelt is a free guide for choosing an AI app, an API model or a model to run on "
                            "your own computer. It’s a public good: nobody pays to be listed or ranked, and there are "
                            "no ads, affiliate links, accounts, cookies or tracking. What you pick stays in your "
                            "browser."
                        }
                        p {
                            "Prices come from each company’s own pages. Independent scores come from "
                            a href="https://artificialanalysis.ai/" target="_blank" rel="noopener noreferrer" {
                                "Artificial Analysis"
                            }
                            ", always credited. Anything we can’t confirm says “Not stated” rather than a guess. The "
                            "data is free to reuse under CC BY 4.0."
                        }
                        p {
                            "The app picker checks your budget, usage and required features. If several plans qualify "
                            "at the same price, they share the top spot. Price alone can’t tell you which app writes "
                            "better emails or explains your code more clearly."
                        }
                    },
                ))
                (method(
                    "prices",
                    "Prices",
                    Some(cost_figure()),
                    html! {
                        p {
                            "Standard, uncached API rates in US dollars per million tokens, taken directly from each "
                            "lab’s pricing or model page. Announced price changes are stored with their effective "
                            "start date, and the site switches automatically on that day. Unknown prices are shown as "
                            "“Not published”, never as zero."
                        }
                    },
                ))
                (method(
                    "scores",
                    "Scores",
                    Some(score_figure()),
                    html! {
                        p {
                            "The Intelligence Index is Artificial Analysis’s combined score across its independent "
                            "benchmark suite ("
                            (DATES.score_version.0)
                            "). Points are not percentages. Each model’s headline score is from Artificial Analysis’s "
                            "default run, usually its highest reasoning effort; the map, table, and compare page can "
                            "switch to any other tested effort level. For each lab’s own published numbers, see "
                            a.text-link href="/benchmarks" { "Official benchmarks" }
                            "."
                        }
                    },
                ))
                (method(
                    "effort",
                    "Effort and what it costs",
                    None,
                    html! {
                        p {
                            "Reasoning effort never changes the price per token at any lab in our directory. It "
                            "changes how many tokens a model spends: every lab bills thinking tokens as output. For "
                            "flagship models, cost per task usually rises 5× to 10× from the lowest effort setting to "
                            "the highest."
                        }
                        @if let Some(e) = effort_example() { p { (e) } }
                    },
                ))
                (method(
                    "speed-tiers",
                    "Speed tiers",
                    None,
                    html! {
                        p {
                            "Faster processing is the one setting that changes the per-token price. The calculator "
                            "applies it to every token rate and never combines it with batch discounts."
                        }
                        ul { @for r in speed_rules() { li { (r) } } }
                    },
                ))
                (method(
                    "pricing-rules",
                    "Rules the calculator applies",
                    None,
                    html! {ul {@for r in price_rules() {li {(r)}}}},
                ))
                (method(
                    "apps",
                    "Apps, plans and ratings",
                    None,
                    html! {
                        p {
                            "The consumer picker matches each everyday job to the features it requires: looking things "
                            "up needs web search, learning and work documents need file uploads, and making images "
                            "needs image generation. We show the cheapest confirmed tier for each app within budget, "
                            "including free. Occasional means basic access, Regular means a higher or standard paid "
                            "allowance, and Heavy means extensive or high usage within that provider. These are "
                            "relative categories. An exact minimum requires a published quota for that feature and "
                            "time period. Shared pools, account restrictions and separate tool limits still apply."
                        }
                        p {
                            "When several apps fit, we name one to start with: the one with the lowest price, then the "
                            "most generous allowance we’ve verified for the task, then the most verified features. We "
                            "don’t name one while a plan that could change the answer is under review. This compares "
                            "what each plan includes, not how good its answers are, so try two before you pay."
                        }
                        p {
                            "On app pages, models receive a plain rating from the Intelligence Index: "
                            @for (from, name) in RATINGS { (name) " (" (from) "+), " }
                            "and Basic below "
                            (RATINGS[2].0)
                            ". Recommended effort on model pages is the "
                            "cheapest setting within 2 points of the model’s best score."
                        }
                    },
                ))
                (method(
                    "local-ai",
                    "Local AI: will it fit?",
                    Some(fit_figure()),
                    html! {
                        p {
                            "The Local AI picker checks, in order: whether the model supports the context you chose, "
                            "whether the build runs in the app and on the kind of computer you picked, and only then "
                            "memory. Memory needed is the download size of the exact build, plus conversation memory "
                            "(KV cache) scaled from a published 8K figure, plus 8% (at least 0.75 GB) for the app. "
                            "Usable memory is what you have minus what the system keeps: about 1 GB on a graphics card "
                            "and about a quarter of unified or system memory, unless the maker states a figure (such "
                            "as up to 96 GB of graphics memory on 128 GB Ryzen AI Max systems). You can change it."
                        }
                        p {
                            "“Estimated fit” leaves at least 10% free; “Tight fit” fits with less; “May exceed” means "
                            "the top of the range is over the limit, so it isn’t recommended. When a needed number "
                            "isn’t published, such as a vision projector’s size or a model’s KV cache at long "
                            "contexts, the result is “Insufficient evidence” rather than a guess. “Verified "
                            "configuration” needs a published run of the same build on the same hardware."
                        }
                        p {
                            "Model facts, builds and speeds come from dated research snapshots ("
                            (rules::words::day_runs(&DATES.local_snapshots))
                            ") checked against each publisher’s own page where possible. "
                            "Each value carries its own evidence label: confirmed, vendor figure, community run, dated "
                            "snapshot, our estimate or unresolved. Hardware prices are in US dollars before tax: a "
                            "maker’s store or retailer listing where one was found, otherwise converted from a "
                            "Canadian listing at the Bank of Canada rate of "
                            (trim(CAD_PER_USD))
                            " and labelled as converted. Intelligence Index scores were measured through each lab’s "
                            "API, not on the downloadable builds."
                        }
                        p {
                            "A model is listed for automation when tool calling is built into its own chat template "
                            "(checked on Hugging Face) and no independent test contradicts it. Agents also need at "
                            "least 64K of context, because OpenClaw and Hermes Agent require it, and leave out "
                            "4B-class models, which lose track over many steps. Where Artificial Analysis has scored a "
                            "model on AutomationBench-AA and Terminal-Bench (4.0 or 4.1, labelled per model), the "
                            "model page shows those results; a model scoring under 30% on AutomationBench-AA is not "
                            "listed for either."
                        }
                    },
                ))
                (method(
                    "local-speed",
                    "Local AI: how fast?",
                    Some(speed_figure()),
                    html! {
                        p {
                            "Writing speed is mostly limited by memory bandwidth: each new token reads the model’s "
                            "active weights once. So the estimate is bandwidth × efficiency ÷ the gigabytes read per "
                            "token. A dense model reads its whole build; a mixture-of-experts model reads only its "
                            "active share, but routing makes it less efficient. We use an efficiency of 50–80% for "
                            "dense models and 22–50% for mixture-of-experts models, which brackets every traced run we "
                            "have (for example Qwen3.8-27B on RTX 5090, 4090 and 3090 cards, and gpt-oss on M5 Ultra "
                            "and DGX Spark). Bands use the middle of the range: “Fast” is 25 tokens a second or more "
                            "(quicker than you can read), “Comfortable” 8–25 and “Slow” under 8. Time to read a long "
                            "prompt (prefill) is not included. Measured runs replace the estimate wherever one matches "
                            "the exact build and hardware."
                        }
                    },
                ))
                (method(
                    "local-answers",
                    "Quick answers and machine pages",
                    None,
                    html! {
                        p {
                            "The one-paragraph answers on model and hardware pages, the Local AI questions, and the "
                            "plain-text summary at "
                            a href="/llms-full.txt" { "/llms-full.txt" }
                            " are generated from the same data and checks as the picker, for a short (8K-token) chat "
                            "with a 3-bit or better build. “Highest-scoring” means the highest Artificial Analysis "
                            "Intelligence Index among the models that fit; models without a score are not ranked."
                        }
                    },
                ))
                (method(
                    "questions",
                    "Common questions",
                    None,
                    html! {
                        details {
                            summary { "Can a company pay for a recommendation?" }
                            p { "No. AI Toolbelt doesn’t sell placements or use affiliate links." }
                        }
                        details {
                            summary { "Where are my settings saved?" }
                            p {
                                "This browser stores your recent searches, comparisons, theme and any computer you "
                                "save. Shared links include the settings in the address bar. Check the link before you "
                                "send it."
                            }
                        }
                    },
                ))
                (method(
                    "data",
                    "Using the data",
                    None,
                    html! {
                        p {
                            "The data is yours to reuse under CC BY 4.0, with credit, and the code is MIT licensed. "
                            "Both are "
                            (out(REPO, html! { "on GitHub" }))
                            ". Artificial Analysis scores aren’t ours to license, so ask them before reusing those. "
                            "Product names and logos belong to their owners, and only show which product is meant."
                        }
                    },
                ))
            }
            div.methods-folds {
                (fold(
                    Some("h-glossary"),
                    Some(Icon::BookOpen),
                    "Glossary",
                    &[GLOSSARY.len().to_string().as_str(), " terms, in plain words"].concat(),
                    html! {
                        div.glossary-grid {
                            @for g in GLOSSARY.iter() {
                                article.glossary-card id={ "term-" (g.id.0) } { h3 { (g.name.0) } p { (g.def.0) } }
                            }
                        }
                    },
                ))
                (fold(
                    Some("h-sources"),
                    Some(Icon::Search),
                    "API and app sources",
                    &say!(sources.len().to_string(), " sources, last checked in full on ", date(&DATES.full_review)),
                    html! {
                        p.methods-note {
                            "Local AI and benchmark sources are under "
                            a href="/sources" { "Sources and citations" }
                            "."
                        }
                        label.input-box {
                            (icon(Icon::Search, 18))
                            input
                                type="search"
                                data-filter="api-sources"
                                placeholder="Filter by lab or model"
                                aria-label="Filter primary sources";
                        }
                        ul.methods-sources #api-sources {
                            @for (_, s) in &sources {
                                li data-find="" {
                                    (out(&s.url, html! {(s.title.0)}))
                                    span { (if s.covers.is_empty() {"Primary reference"} else {&s.covers.0}) }
                                }
                            }
                        }
                    },
                ))
            }
        }
    };
    Page {
        path: "/methods".into(),
        title: "How it works".into(),
        description: "How AI Toolbelt checks prices and benchmarks: sources, pricing rules, effort settings and what \
            “not stated” means."
            .into(),
        section: Section::About,
        active: "",
        styles: &["info"],
        terms: &[],
        tool: None,
        body,
    }
}

pub fn not_found() -> Page {
    let body = html! {
        section.page-hero {
            div.container {
                h1.page-title { "That page isn’t here" }
                p.page-lead { "Models and plans get renamed and retired. Search for it, or start from one of these." }
                div.not-found-links {
                    button.btn.btn-primary type="button" data-do="search" { (icon(Icon::Search, 16)) " Search" }
                    a.btn href="/find" { "Find an app" }
                    a.btn href="/apps" { "All plans" }
                    a.btn href="/models" { "API models" }
                }
                // Not run: the loader reads it to send old addresses on.
                script #moved type="application/json" {
                    (Html::from_already_escaped(
                        [
                            "{",
                            &crate::model::moved()
                                .iter()
                                .map(|(a, b)| format!("{a:?}:{b:?}"))
                                .collect::<Vec<_>>()
                                .join(","),
                            "}",
                        ]
                        .concat()
                        .replace('<', "\\u003c"),
                    ))
                }
            }
        }
    };
    Page {
        path: "/404".into(),
        title: "Page not found".into(),
        description: "That page isn’t here. Try the app picker, the model directory or search.".into(),
        section: Section::Home,
        active: "",
        styles: &["info"],
        terms: &[],
        tool: None,
        body,
    }
}
