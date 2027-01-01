//! Home: pick a task and how often, and see where to start. Every answer is already in the page, and the
//! browser shows the one that matches, so Home needs no code of its own.
use crate::{
    bits::{Tile, app_tile, icon, stack, task_art},
    frame::{Page, Section, active_models},
    icon::Icon,
};
use facts::{APPS, Band, CHANGES, DATES, LOCAL_MODELS, Model, advice, source};
use maud::{Html, html};
use rules::{
    apps::{ANY_BUDGET, Feature, Need, Row, TASKS, Task, USAGE, pick},
    models::{active, comparable, newest_upgrade, score, versus},
    say,
    words::{long_date, money},
};

const OFTEN: [(Band, &str, &str); 3] = [
    (Band::Occasional, "Now and then", "now and then"),
    (Band::Regular, "Most days", "most days"),
    (Band::Heavy, "All day", "all day"),
];

/// One answer: the app to start with, or the ones that tie.
fn answer(t: &'static Task, usage: Band, often: &str) -> Html {
    let need = Need::new(t, usage);
    let picks = pick(&need, ANY_BUDGET);
    let guide = advice(t.id);
    let query = say!(
        "job=",
        t.id,
        "&budget=any",
        if usage == Band::Occasional { "" } else { "&usage=" },
        if usage == Band::Occasional { "" } else { usage.word() }
    );
    let all = say!("/for/", t.id, "?", query.split_once('&').map_or("", |(_, rest)| rest));
    let short = t.short.to_ascii_lowercase();
    // While the advice or what it rests on is in doubt, Home says so instead of naming an app.
    if let Some(why) = rules::review::on_hold(
        std::iter::once(say!("guide/", t.id).as_str()).chain(guide.sources.into_iter().map(|k| k.0)),
    ) {
        return html! {
            h2.display { "Compare plans for " (short) }
            p.answer { (why) }
            div.feature-actions { a.btn.btn-primary href=(all) { "Check plan limits " (icon(Icon::ArrowRight, 16)) } }
        };
    }
    let Some(start) = picks.equals() else {
        return html! {
            h2.display { "Compare plans for " (short) }
            p.answer { (guide.tip.0) }
            div.feature-actions { a.btn.btn-primary href=(all) { "Check plan limits " (icon(Icon::ArrowRight, 16)) } }
        };
    };
    let best = &start.first[0];
    let price = best.plan.price;
    // "Compare free plans" opens on free plans; otherwise every plan is in reach.
    let all = if price == 0.0 {
        all.replacen("budget=any", "budget=0", 1)
    } else {
        all
    };
    let cost = html! { strong.display { @if price == 0.0 { "Free" } @else { (money(price)) small { "a month" } } } };
    let why = html! {
        details {
            summary { (if start.first.len() > 1 {"When to pay"} else {"Why this app?"}) }
            div.evidence {
                @if start.first.len() == 1 { p { (start.why) @if t.id != "coding" { " " (guide.tip.0) } } }
                p { strong { "When to pay." } " " (guide.pay.0) }
                @for s in guide.sources.into_iter().filter_map(|k| source(k)) {
                    a.text-link href=(s.url.0) { (s.title.0) " " (icon(Icon::ArrowUpRight, 13)) }
                }
            }
        }
    };
    html! {
        @if start.first.len() > 1 {
            div.start-app.is-tie {
                h2 { small { "For " (short) ", " (often) } " " span.display { "Any of these " (start.first.len()) } }
                (cost)
            }
            ul.ties {
                @for r in &start.first {
                    li {
                        a href={ "/apps/" (r.app.id.0) "?" (query) } {
                            (app_tile(&r.app.id, Tile::Small))
                            span {
                                strong { (r.app.name.replace("Microsoft ", "")) }
                                small { (also(r, &picks.required)) }
                            }
                        }
                    }
                }
            }
            div.feature-actions { a.btn.btn-primary href=(all) { "Compare them " (icon(Icon::ArrowRight, 16)) } (why) }
        } @else {
            div.start-app {
                (app_tile(&best.app.id, Tile::Large))
                h2 { small { "For " (short) ", start with" } " " span.display { (best.app.name.0) } }
                (cost)
            }
            // For coding the first question is chat or project tools, so the answer says which is which.
            p.answer { (if t.id == "coding" {guide.tip.0} else {best.plan.allowance.limit.0}) }
            div.feature-actions {
                a.btn.btn-primary href={ "/apps/" (best.app.id.0) "?" (query) } {
                    "See what’s included "
                    (icon(Icon::ArrowRight, 16))
                }
                @if t.id == "coding" {
                    a.text-link.project-link href=(crate::coding::PATH) {
                        "AI for coding "
                        (icon(Icon::ArrowRight, 15))
                    }
                }
                (why)
            }
            @let others: Vec<_> = picks.fit.iter().filter(|r| r.app.id != best.app.id).take(6).collect();
            @if !others.is_empty() {
                a.free-row href=(all) {
                    span { (if price == 0.0 {"Compare free plans"} else {"Compare other plans"}) }
                    @for r in others { (app_tile(&r.app.id, Tile::Small)) }
                    (icon(Icon::ChevronRight, 18))
                }
            }
        }
    }
}
/// What else a tied app covers, so equals can still be told apart.
fn also(r: &Row, required: &[Feature]) -> String {
    let more: Vec<_> = Feature::ALL
        .into_iter()
        .filter(|f| !required.contains(f) && f.access(&r.plan.allowance.access).is_some_and(|b| b != Band::None))
        .map(|f| f.short().to_ascii_lowercase())
        .collect();
    match more.len() {
        0 => "Nothing else confirmed".into(),
        n if n + required.len() == Feature::ALL.len() => "All six features".into(),
        _ => say!("Also ", more.join(", ")),
    }
}

/// One bar for every scored model, shortest to tallest, with the best one lit.
fn skyline() -> (Html, usize) {
    let mut rows: Vec<(&'static Model, f64)> = active()
        .filter(|m| comparable(m))
        .filter_map(|m| score(m).map(|s| (m, s.index)))
        .collect();
    let top = rows.iter().max_by(|a, b| a.1.total_cmp(&b.1)).map_or("", |r| r.0.id.0);
    (crate::model::skyline(&mut rows, top), rows.len())
}

fn upgrade() -> Html {
    let found = newest_upgrade().and_then(|(now, was)| {
        CHANGES
            .iter()
            .find(|c| c.models.contains(&now.id) && Some(c.date) == now.released && c.source.is_some())
            .map(|news| (now, was, news))
    });
    html! {
        aside.start-update aria-label="From the field guide" {
            (stack(["stone", "jade", "carbon"], None))
            @if let Some((now, was, news)) = found {
                span { "New model" }
                a.display href={ "/compare?m=" (now.id.0) "," (was.id.0) } { (versus(now, was)) }
                p { (news.body.0) }
            } @else {
                span { "How we work" }
                a.display href="/methods" { "How we compare models" }
                p { "See where the scores come from and how we calculate the cost of a request." }
            }
            a.text-link href="/changelog" { "All updates " (icon(Icon::ArrowRight, 15)) }
        }
    }
}

pub fn page() -> Page {
    let (bars, scored) = skyline();
    let featured = &TASKS[..4];
    let all = [
        ("Compare models", "/compare"),
        ("Cost calculator", "/cost"),
        ("Capability map", "/pro"),
        ("Benchmarks", "/benchmarks"),
        ("Model shortlists", "/best"),
        ("AI for coding", crate::coding::PATH),
        ("AI agents", crate::agents::PATH),
        ("All plans", "/apps"),
        ("Local models", "/local/models"),
        ("Hardware", "/local/hardware"),
        ("Setup guides", "/local/setup"),
        ("Images, video and voice", crate::make::PATH),
    ];
    let body = html! {
        div.start {
            div.container {
                section.launch aria-labelledby="start-title" {
                    div.launch-heading {
                        h1.display #start-title { "What can AI " br; span { "help you with?" } }
                        div.resume-choice data-continue hidden {}
                    }
                    fieldset.launch-tasks {
                        legend.sr-only { "Task" }
                        @for (i, t) in featured.iter().enumerate() {
                            label.launch-task {
                                input.sr-only type="radio" name="guide" value=(t.id) checked[i == 0];
                                (task_art(t.id))
                                (t.short)
                            }
                        }
                    }
                    section.feature aria-label="Where to start" {
                        fieldset.often {
                            legend { "How often?" }
                            div {
                                @for (i, (b, label, _)) in OFTEN.iter().enumerate() {
                                    label {
                                        input.sr-only type="radio" name="often" value=(b.word()) checked[i == 0];
                                        (label)
                                    }
                                }
                            }
                        }
                        @for t in featured {
                            @for (b, _, often) in OFTEN {
                                div.start-answer data-for={ (t.id) " " (b.word()) } { (answer(t, b, often)) }
                            }
                        }
                    }
                }
                div.doors {
                    section.door.door-models.plate aria-labelledby="door-models" {
                        h2.display #door-models { "Building with AI?" }
                        p {
                            "Compare "
                            (active_models())
                            " models by price and independent score from "
                            a href="https://artificialanalysis.ai/" target="_blank" rel="noopener noreferrer" {
                                "Artificial Analysis"
                            }
                            ". Each bar is one of the "
                            (scored)
                            " scored so far. Taller is smarter."
                        }
                        (bars)
                        div.door-links {
                            a.btn.btn-light href="/models" { "Compare AI models " (icon(Icon::ArrowRight, 16)) }
                            a.text-link href="/cost" { "Estimate a bill" }
                        }
                    }
                    section.door.door-local aria-labelledby="door-local" {
                        h2.display #door-local { "Run AI on your own computer" }
                        p {
                            "Your questions stay on your computer, it works offline and there’s no subscription. How "
                            "much memory does your Mac have?"
                        }
                        div.door-chips role="group" aria-label="See what fits on a Mac by memory" {
                            @for gb in [16, 32, 64, 128] { a href={ "/local?pc=mac&mem=" (gb) } { (gb) " GB" } }
                        }
                        a.text-link href="/local" { "I have a PC, or I’m not sure " (icon(Icon::ArrowRight, 15)) }
                        img.device-art
                            src=(crate::local_kit::drawing("laptop"))
                            width="480"
                            height="368"
                            alt=""
                            decoding="async"
                            fetchpriority="low";
                    }
                }
                section.shelf aria-labelledby="shelf-title" {
                    div.shelf-head {
                        h2.display #shelf-title { "What the apps cost" }
                        a.text-link href="/find" { "Find an app " (icon(Icon::ArrowRight, 15)) }
                    }
                    div.shelf-apps {
                        @for a in APPS {
                            a href={ "/apps/" (a.id.0) } {
                                (app_tile(&a.id, Tile::Large))
                                strong { (a.name.replace("Microsoft ", "")) }
                                span {
                                    "Paid from "
                                    (money(a.paid_tiers.0.iter().fold(f64::MAX, |l, t| l.min(t.monthly_usd))))
                                    " a month"
                                }
                                b { @if a.free_tier.is_some() { "Free" } }
                            }
                        }
                        a.shelf-all href="/apps" {
                            span.brand-tile.lg aria-hidden="true" { (icon(Icon::LayoutGrid, 24)) }
                            strong { "All plans" }
                            span { "Every price, side by side" }
                            (icon(Icon::ArrowRight, 18))
                        }
                    }
                }
                section.more-guides aria-labelledby="tasks-heading" {
                    h2.display #tasks-heading { "More ways to use AI" }
                    div.task-guides {
                        @for t in &TASKS[4..] {
                            a href={ "/for/" (t.id) } {
                                (task_art(t.id))
                                strong { (t.short) }
                                span { (advice(t.id).tip.0) }
                            }
                        }
                    }
                }
                div.highlights {
                    nav.tool-index aria-label="Tool directory" {
                        h2.display { "All tools" }
                        div { @for (title, to) in all { a href=(to) { (title) (icon(Icon::ChevronRight, 16)) } } }
                    }
                    (upgrade())
                }
                p.start-note {
                    "Updated "
                    time datetime=(DATES.updated.0) { (long_date(&DATES.updated)) }
                    ". "
                    (APPS.len())
                    " apps, "
                    (active_models())
                    " API models and "
                    (LOCAL_MODELS.len())
                    " models you can run yourself. "
                    a href="/sources" { "See where every number comes from" }
                }
            }
        }
    };
    Page {
        path: "/".into(),
        title: "AI Toolbelt | Find an AI app, compare models or run AI locally".into(),
        description: "Choose an AI app for your budget, compare model prices and benchmarks, or find out what runs on \
            your computer."
            .into(),
        section: Section::Home,
        active: "",
        styles: &["start", "skyline", "art", "device", "answer"],
        tool: None,
        terms: &[],
        body,
    }
}

/// Shows the answer for the task and frequency that are picked. One line each, so a new task can't be missed.
pub fn answer_styles() -> String {
    let mut css = String::from(".start-answer{display:none}");
    for t in &TASKS[..4] {
        for u in USAGE {
            css += &format!(
                ".launch:has([value={}]:checked):has([value={}]:checked) [data-for='{} {}']{{display:block}}",
                t.id,
                u.word(),
                t.id,
                u.word()
            );
        }
    }
    css
}
