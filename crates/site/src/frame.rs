//! The frame around every page: the document head, header, menus and footer.
use crate::{
    bits::{icon, icon_with, out, raw, report},
    icon::Icon,
};
use facts::{APPS, DATES, LOCAL_MODELS, MODELS};
use maud::{DOCTYPE, Html, html};
use rules::{apps::TASKS, words::long_date};

pub const SITE: &str = "https://aitoolbelt.site";
/// The public repository, from Cargo.toml.
pub const REPO: &str = env!("CARGO_PKG_REPOSITORY");
pub const SPECIALISTS: &str = "/models/specialist-models";

#[derive(Clone, Copy, PartialEq)]
pub enum Section {
    Home,
    Apps,
    Models,
    Local,
    About,
}

struct Link {
    to: &'static str,
    label: &'static str,
    note: &'static str,
    count: usize,
}
const fn link(to: &'static str, label: &'static str, note: &'static str) -> Link {
    Link {
        to,
        label,
        note,
        count: 0,
    }
}
const ABOUT: [Link; 2] = [
    link("/changelog", "What’s new", "Releases and price changes"),
    link("/methods", "How it works", "Where the scores and costs come from"),
];
const CALCULATOR: Link = link("/cost", "Calculator", "What your own use would cost");
fn more() -> Vec<Link> {
    vec![
        CALCULATOR,
        link("/changelog", "What’s new", "Releases and price changes"),
        link("/methods", "How it works", "Where the scores and costs come from"),
        link("/sources", "Sources", "Every page we checked"),
    ]
}

/// Models still offered on the day the site is built.
pub fn active_models() -> usize {
    MODELS
        .iter()
        .filter(|m| m.retired.is_none_or(|day| day.0 > DATES.updated.0))
        .count()
}

impl Section {
    fn name(self) -> &'static str {
        match self {
            Section::Apps => "Apps",
            Section::Models => "Models",
            Section::Local => "Local AI",
            _ => "",
        }
    }
    fn links(self) -> Vec<Link> {
        match self {
            Section::Apps => {
                let mut all = vec![
                    link("/find", "Find an app", "Pick a task and a budget"),
                    link("/apps", "All plans", "Every plan and price, side by side"),
                    link(crate::agents::PATH, "Agents", "AI that does the work for you"),
                ];
                all.extend(ABOUT);
                all
            }
            Section::Models => vec![
                Link {
                    count: active_models(),
                    ..link("/models", "Models", "Scores and prices for every model")
                },
                link("/pro", "Capability map", "Score against price, on one chart"),
                link("/benchmarks", "Benchmarks", "Results the labs published"),
                link("/compare", "Compare", "Up to four models side by side"),
                CALCULATOR,
                link(crate::coding::PATH, "Coding", "Tools, models and app builders"),
                link(crate::make::PATH, "Media", "The best AI for images, video and voice"),
                link("/best", "Shortlists", "Which model to try for each task"),
            ],
            Section::Local => vec![
                link("/local", "My computer", "See what your computer can run"),
                Link {
                    count: LOCAL_MODELS.len(),
                    ..link("/local/models", "Models", "Every open model we track")
                },
                link("/local/hardware", "Hardware", "Computers and graphics cards"),
                link("/local/setup", "Setup guides", "From download to first answer"),
                link("/local/cost", "Local vs cloud", "When your own computer is cheaper"),
            ],
            Section::Home | Section::About => more(),
        }
    }
}

/// Everything a page says about itself.
pub struct Page {
    pub path: String,
    pub title: String,
    pub description: String,
    pub section: Section,
    /// The menu item to mark, when it isn't the page's own address.
    pub active: &'static str,
    /// Its own stylesheets, after the shared one.
    pub styles: &'static [&'static str],
    /// Words it explains, by their id in data/glossary.json.
    pub terms: &'static [&'static str],
    /// The interactive part it loads, if any.
    pub tool: Option<&'static str>,
    pub body: Html,
}

/// Addresses of the built files, which carry a fingerprint of what's inside them.
pub struct Assets {
    pub style: String,
    pub page_styles: String,
    pub script: String,
    pub tool: Option<(String, String)>,
    pub fonts: Vec<String>,
    pub revision: String,
    pub search: String,
    pub head: String,
}

/// Runs before anything is drawn: sets the theme, and marks a page that's about to change, so its changing parts stay
/// unseen until the tool draws them (see crates/site/boot/tool.js and popover.css). That's a page whose address or
/// saved work asks for more than the ready-made page shows, or the setup guide on Windows and Linux, since it's
/// written for a Mac. The security policy allows exactly this text, by fingerprint.
pub const THEME: &str = include_str!("../theme.js");

pub fn emblem() -> Html {
    html! {
        span.brand-emblem aria-hidden="true" {
            svg width="20" height="20" viewBox="0 0 24 24" fill="none" {
                rect x="2.5" y="6" width="19" height="9" rx="2.2" fill="currentColor" {}
                @for x in ["5.2", "10.4", "15.6"] {
                    rect x=(x) y="8.3" width="3.2" height="4.4" rx="0.9" fill="var(--emblem-cutout)" {}
                }
                path d="M6 18H18" stroke="currentColor" stroke-width="2" stroke-linecap="round" {}
            }
        }
    }
}

fn head(p: &Page, a: &Assets) -> Html {
    html! {
        meta charset="UTF-8";
        meta name="viewport" content="width=device-width, initial-scale=1.0";
        (Html::from_already_escaped(a.head.clone()))
        meta name="theme-color" content="#f5f4f0";
        link rel="icon" type="image/svg+xml" href="/favicon.svg";
        link rel="apple-touch-icon" href="/apple-touch-icon.png";
        link rel="manifest" href="/manifest.webmanifest";
        script { (raw(THEME)) }
        @if let Some((glue, wasm)) = &a.tool {
            // A page that only follows choices from the finder fetches the tool when an address carries them.
            // Otherwise the tool is asked for first, ahead of the fonts, since a page opened with settings waits for
            // it.
            @if p.body.clone().into_string().contains("data-parts=") {
                meta name="tool-glue" content=(glue);
                meta name="tool-wasm" content=(wasm);
            } @else {
                link rel="preload" href=(wasm) as="fetch" type="application/wasm" crossorigin fetchpriority="high";
                link rel="modulepreload" href=(glue);
            }
        }
        @for font in &a.fonts {
            link rel="preload" href=(font) as="font" type="font/woff2" crossorigin fetchpriority="low";
        }
        style { (Html::from_already_escaped(a.style.clone())) (Html::from_already_escaped(a.page_styles.clone())) }
        meta name="search-index" content=(a.search);
        script type="module" src=(a.script) {}
    }
}

fn nav_item(l: &Link, p: &Page, class: &str) -> Html {
    let here = l.to == p.path || l.to == p.active;
    html! {
        a class={ (class) @if here { " active" } } href=(l.to) aria-current=[here.then_some("page")] {
            @if class == "nav-link" {
                span { (l.label) }
                @if l.count > 0 { span.nav-count { (l.count) } }
            } @else {
                span { strong { (l.label) } small { (l.note) } }
                @if l.count > 0 { em { (l.count) } }
                (icon(Icon::ChevronRight, 18))
            }
        }
    }
}

/// A menu that slides up on phones. The browser opens, closes and traps it; no code needed.
fn sheet(id: &str, name: &str, links: &[Link], p: &Page, extra: Html) -> Html {
    html! {
        div.sheet-backdrop
            id=(id)
            popover
            role="dialog"
            aria-label=(if id == "more" {"More pages".to_string()} else {["Pages in ", name].concat()}) {
            div.sheet {
                div.sheet-head {
                    strong.display { (name) }
                    button.icon-btn type="button" popovertarget=(id) popovertargetaction="hide" aria-label="Close" {
                        (icon(Icon::X, 18))
                    }
                }
                nav aria-label=(name) { @for l in links { (nav_item(l, p, "sheet-link")) } }
                (extra)
            }
        }
    }
}

fn header(p: &Page) -> Html {
    let name = p.section.name();
    let tabs = [
        (Section::Home, "Home", "/", Icon::House),
        (Section::Apps, "Apps", "/find", Icon::LayoutGrid),
        (Section::Models, "Models", "/models", Icon::ChartNoAxesColumn),
        (Section::Local, "Local AI", "/local", Icon::Monitor),
    ];
    html! {
        header.site-header {
            div.container.header-inner {
                div.header-left {
                    a.brand-mark href="/" aria-label="AI Toolbelt Home" {
                        (emblem())
                        span class={ "brand-wordmark" @if !name.is_empty() { " has-section" } } {
                            strong { "AI Toolbelt" }
                        }
                    }
                    @if !name.is_empty() {
                        button.section-btn type="button" popovertarget="pages" aria-label={ "Pages in " (name) } {
                            (name)
                            " "
                            (icon(Icon::ChevronDown, 17))
                        }
                    }
                    nav.mode-switcher aria-label="Main sections" {
                        @for (section, label, to, i) in tabs {
                            @let here = section == p.section;
                            a
                                class={ "mode-btn" @if here { " active" } }
                                href=(to)
                                aria-current=[here.then_some("page")] {
                                (icon_with(i, 21, "", "1.8"))
                                (label)
                            }
                        }
                        button
                            class={ "mode-btn more-btn" @if p.section == Section::About { " active" } }
                            type="button"
                            popovertarget="more" {
                            (icon_with(Icon::Ellipsis, 21, "", "1.8"))
                            "More"
                        }
                    }
                }
                nav.main-nav aria-label="Section links" {
                    @for l in p.section.links() { (nav_item(&l, p, "nav-link")) }
                }
                div.header-actions {
                    button.search-trigger type="button" data-do="search" {
                        (icon(Icon::Search, 16))
                        span.sr-only { "Search models, apps, and tools" }
                        span.search-label aria-hidden="true" { "Search…" }
                        span.kbd aria-hidden="true" { "⌘K" }
                    }
                    button.icon-btn.theme-btn
                        type="button"
                        data-do="theme"
                        aria-label="Switch between light and dark theme"
                        title="Light or dark (T)" {
                        (icon_with(Icon::Moon, 17, "theme-icon-moon", "2"))
                        (icon_with(Icon::Sun, 17, "theme-icon-sun", "2"))
                    }
                }
            }
        }
        @if !name.is_empty() { (sheet("pages", name, &p.section.links(), p, html! {})) }
        (sheet(
            "more",
            "More",
            &more(),
            p,
            html! {
                div.sheet-prefs {
                    label.sheet-link {
                        span { strong { "Always show full details" } small { "Opens the long tables on every page" } }
                        input type="checkbox" role="switch" data-do="details";
                    }
                    button.sheet-link type="button" data-do="theme" {
                        span { strong { "Light or dark theme" } small { "Follows your device until you choose" } }
                        (icon_with(Icon::Moon, 19, "theme-icon-moon", "2"))
                        (icon_with(Icon::Sun, 19, "theme-icon-sun", "2"))
                    }
                }
            },
        ))
    }
}

fn footer(p: &Page) -> Html {
    let column = |title: &str, links: Vec<(String, String)>| {
        html! {
            div.footer-col {
                h2.footer-heading { (title) }
                ul { @for (to, label) in &links { li { a href=(to) { (label) } } } }
            }
        }
    };
    let own = |links: &[(&str, &str)]| {
        links
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect::<Vec<_>>()
    };
    let mut apps = own(&[
        ("/find", "Find an app"),
        ("/apps", "All plans"),
        (crate::agents::PATH, "AI agents"),
    ]);
    apps.extend(
        APPS.iter()
            .map(|a| (["/apps/", &a.id].concat(), [&a.name, " plans"].concat())),
    );
    let mut about = own(&[
        ("/benchmarks", "Benchmarks"),
        ("/sources", "Sources"),
        ("/changelog", "What’s new"),
        ("/methods", "How it works"),
    ]);
    about.extend(TASKS[..4].iter().map(|t| {
        (
            ["/for/", t.id].concat(),
            ["Best AI for ", &t.short.to_lowercase()].concat(),
        )
    }));
    html! {
        footer.site-footer {
            div.container {
                div.footer-grid {
                    div.footer-col {
                        div.brand-mark { (emblem()) span.brand-wordmark { strong { "AI Toolbelt" } } }
                        p.footer-about { a href="/methods" { "How we compare apps and models" } }
                        p.footer-updated {
                            a href="/changelog" {
                                span { "Updated " time datetime=(DATES.updated.0) { (long_date(&DATES.updated)) } }
                            }
                        }
                        p.footer-updated { (report(&p.path)) }
                        p.footer-legal {
                            (out(REPO, html! { "Code MIT" }))
                            " · "
                            (out(&[REPO, "/blob/main/DATA-LICENSE.md"].concat(), html! { "Data CC BY 4.0" }))
                        }
                        div.footer-prefs {
                            label.footer-details {
                                input type="checkbox" data-do="details";
                                " Always show full details"
                            }
                            button type="button" data-do="shortcuts" { (icon(Icon::Keyboard, 15)) " Shortcuts (?)" }
                        }
                    }
                    (column("Apps", apps))
                    (column(
                        "API models",
                        vec![
                            ("/pro".into(), "Capability map".into()),
                            (
                                "/models".into(),
                                format!("All {} API models", active_models()),
                            ),
                            ("/compare".into(), "Compare models".into()),
                            ("/cost".into(), "Cost calculator".into()),
                            (crate::coding::PATH.into(), "AI for coding".into()),
                            (crate::tools_page::PATH.into(), "Coding tools".into()),
                            (crate::builders::PATH.into(), "App builders".into()),
                            (crate::make::PATH.into(), "Images, video and voice".into()),
                            ("/best".into(), "Shortlists".into()),
                            (SPECIALISTS.into(), "Specialist models".into()),
                        ],
                    ))
                    (column(
                        "Local AI",
                        vec![
                            ("/local".into(), "My computer".into()),
                            (
                                "/local/models".into(),
                                format!("All {} open models", LOCAL_MODELS.len()),
                            ),
                            ("/local/hardware".into(), "Hardware".into()),
                            ("/local/setup".into(), "Setup guides".into()),
                            ("/local/cost".into(), "Local vs cloud".into()),
                        ],
                    ))
                    (column("About & sources", about))
                }
            }
        }
    }
}

/// The definitions a page uses, ready to pop up.
fn terms(ids: &[&str]) -> Html {
    html! {
        @for t in facts::GLOSSARY.iter().filter(|t| ids.contains(&t.id.0)) {
            div.modal-backdrop.centered id={ "term-" (t.id.0) } popover role="dialog" aria-label=(t.name.0) {
                div.dialog-card {
                    div.dialog-head {
                        div { (icon(Icon::BookOpen, 17)) h3.display { (t.name.0) } }
                        button.icon-btn
                            type="button"
                            popovertarget={ "term-" (t.id.0) }
                            popovertargetaction="hide"
                            aria-label="Close definition" {
                            (icon(Icon::X, 15))
                        }
                    }
                    p.dialog-text { (t.def.0) }
                    a.text-link href="/methods" { "How we work things out" }
                }
            }
        }
    }
}

/// A whole page, ready to be a file.
pub fn document(p: &Page, a: &Assets) -> String {
    html! {
        (DOCTYPE)
        html lang="en" data-theme="light" {
            head { (head(p, a)) }
            body data-revision=(a.revision) data-built=(rules::today()) {
                div.app-shell #root {
                    a.skip-link href="#main-content" { "Skip to main content" }
                    (header(p))
                    main #main-content tabindex="-1" {
                        @if a.tool.is_some() {
                            noscript {
                                p.container.needs-script { "Turn on JavaScript to change anything on this page." }
                            }
                        }
                        (p.body)
                    }
                    (footer(p))
                    (terms(p.terms))
                    (search_box())
                    (shortcuts())
                    @if p.section == Section::Models && p.path != "/compare" && p.path != "/cost" { (dock()) }
                    button.back-to-top
                        type="button"
                        data-do="top"
                        aria-label="Back to top"
                        title="Back to top"
                        hidden {
                        (icon(Icon::ArrowUp, 16))
                    }
                }
            }
        }
    }
    .into_string()
}

/// Quick search. The results come from a small file the browser fetches the first time it opens.
fn search_box() -> Html {
    html! {
        div.modal-backdrop #search popover aria-label="Quick search" {
            div.cmd-modal role="dialog" aria-modal="true" aria-label="Quick search" {
                div.cmd-input-row {
                    (icon(Icon::Search, 16))
                    input
                        #search-box
                        type="search"
                        role="combobox"
                        aria-haspopup="grid"
                        aria-label="Search models, apps, and tools"
                        aria-expanded="true"
                        aria-controls="cmd-listbox"
                        placeholder="Search models, apps, hardware and tools";
                    span.kbd { "ESC" }
                    button.kbd.is-close
                        type="button"
                        popovertarget="search"
                        popovertargetaction="hide"
                        aria-label="Close search" {
                        (icon(Icon::X, 18))
                    }
                }
                div.sr-only #search-said role="status" aria-live="polite" {}
                div.cmd-list #cmd-listbox role="grid" aria-label="Search results" {}
                div.cmd-footer aria-hidden="true" {
                    span { "↑↓ move · ↵ open · esc close" }
                    span { "Press ? for all shortcuts" }
                }
            }
        }
    }
}
const KEYS: [(&str, &str); 4] = [
    ("⌘K  or  /", "Open quick search"),
    ("T", "Switch light or dark theme"),
    ("?", "Show or hide these shortcuts"),
    ("Esc", "Close what’s open"),
];
pub const CHORDS: [(&str, &str, &str); 8] = [
    ("H", "Home", "/"),
    ("P", "Capability map", "/pro"),
    ("M", "API models", "/models"),
    ("B", "Benchmarks", "/benchmarks"),
    ("C", "Cost calculator", "/cost"),
    ("X", "Compare", "/compare"),
    ("L", "Local AI", "/local"),
    ("S", "Sources", "/sources"),
];
fn shortcuts() -> Html {
    html! {
        div.modal-backdrop.centered #shortcuts popover role="dialog" aria-label="Keyboard shortcuts" {
            div.dialog-card {
                div.dialog-head {
                    div { (icon(Icon::Keyboard, 17)) h3.display { "Keyboard shortcuts" } }
                    button.icon-btn
                        type="button"
                        popovertarget="shortcuts"
                        popovertargetaction="hide"
                        aria-label="Close shortcuts" {
                        (icon(Icon::X, 15))
                    }
                }
                @for (k, what) in KEYS { p.shortcut-row { span { (what) } span.kbd { (k) } } }
                p.control-label.dialog-sub { "Go to a page: press G, then" }
                div.shortcut-chord-grid {
                    @for (k, what, to) in CHORDS {
                        div.shortcut-chord-row data-chord=(k) data-to=(to) { span { (what) } span.kbd { (k) } }
                    }
                }
            }
        }
    }
}
/// The models picked to compare, kept in view while browsing models.
fn dock() -> Html {
    let names: Vec<String> = MODELS.iter().map(|m| format!("{:?}:{:?}", m.id.0, m.name.0)).collect();
    html! {
        div.compare-dock
            role="region"
            aria-label="Models selected for comparison"
            data-compare-bar
            hidden
            data-names=(["{", &names.join(","), "}"].concat()) {
            (icon_with(Icon::GitCompareArrows, 15, "dock-icon", "2"))
            div.dock-chips {}
            a.btn.btn-sm.dock-btn-primary href="/compare" data-compare-link {
                "Compare ("
                span data-compare-count { "0" }
                ")"
            }
            a.btn.btn-sm.dock-btn-ghost href="/cost" data-estimate-link aria-label="Estimate costs for these models" {
                (icon(Icon::Calculator, 13))
            }
            button.dock-clear type="button" data-do="uncompare" aria-label="Clear compare list" { (icon(Icon::X, 14)) }
        }
    }
}
