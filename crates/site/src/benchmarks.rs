//! Official benchmark tables, as each lab published them (`/benchmarks`).
use crate::{
    bits::{icon, icon_with},
    frame::{Page, Section},
    icon::Icon,
};
use facts::{BenchTable, CONFLICTS, DATES, TABLES};
use maud::{Html, html};
use rules::{
    say,
    words::{date, grouped, long_date},
};

fn is_card(s: &BenchTable) -> bool {
    s.id.starts_with("card-") || s.url.contains("huggingface.co/")
}
pub fn sorted() -> Vec<&'static BenchTable> {
    let mut all: Vec<&'static BenchTable> = TABLES.iter().collect();
    all.sort_by(|a, b| {
        b.released
            .cmp(&a.released)
            .then(rules::words::by_name(&a.model, &b.model))
    });
    all
}
fn labs() -> Vec<&'static str> {
    let mut l: Vec<&str> = TABLES.iter().map(|t| t.lab.0).collect();
    l.sort_by(|a, b| rules::words::by_name(a, b));
    l.dedup();
    l
}
pub fn rows() -> usize {
    TABLES.iter().map(|t| t.rows.len()).sum()
}

fn label(s: &BenchTable) -> String {
    if TABLES.iter().filter(|t| t.model == s.model).count() <= 1 {
        return s.model.0.into();
    }
    let id = s.id.0;
    let ends = [
        ("-winrate", "win rate"),
        ("-ga", "GA post"),
        ("-foundry", "Foundry"),
        ("-card", "model card"),
        ("-announce", "announcement"),
        ("-autonomy", "autonomy"),
        ("-evals", "evals"),
        ("-specs", "specs"),
        ("-realworld", "real-world"),
        ("-language", "language"),
        ("-vision", "vision"),
    ];
    if id == "zai-glm-5-4" {
        return say!(s.model.0, " (ablation)");
    }
    if let Some((_, w)) = ends.iter().find(|(e, _)| id.ends_with(e)) {
        return say!(s.model.0, " (", *w, ")");
    }
    if let Some((_, n)) = id.rsplit_once("-t")
        && !n.is_empty()
        && n.bytes().all(|b| b.is_ascii_digit())
    {
        return say!(s.model.0, " (table ", n, ")");
    }
    if let Some(topic) = id.strip_prefix("openai-gpt-6-astra-") {
        return say!(s.model.0, " (", topic.replace('-', " "), ")");
    }
    say!(s.model.0, if is_card(s) { " (model card)" } else { " (release post)" })
}
fn day(iso: &str) -> String {
    date(iso).rsplit_once(' ').map_or(String::new(), |(a, _)| a.into())
}
/// "December", or "Dec" when short, for a "YYYY-MM" month.
fn month_word(m: &str, long: bool) -> &'static str {
    facts::day::month_name(m[5..7].parse().unwrap_or(1), long)
}

/// Which labs published results, and when. Each lab is a button that filters the tables below.
fn coverage() -> Html {
    let mut dates: Vec<&str> = TABLES.iter().map(|t| &t.released.0[..7]).collect();
    dates.sort_unstable();
    let (first, last) = (dates[0], dates[dates.len() - 1]);
    let mut months = vec![first.to_string()];
    while months.last().map(String::as_str) < Some(last) {
        let m = months.last().map_or("", |m| m.as_str());
        let (y, n): (u32, u32) = (m[..4].parse().unwrap_or(2026), m[5..].parse().unwrap_or(1));
        months.push(if n == 12 {
            format!("{}-01", y + 1)
        } else {
            format!("{y}-{:02}", n + 1)
        });
    }
    let mut labs: Vec<(&str, usize, String, String, Vec<usize>)> = labs()
        .into_iter()
        .map(|name| {
            let mut published: Vec<&str> = TABLES
                .iter()
                .filter(|t| t.lab == name)
                .map(|t| &t.released.0[..7])
                .collect();
            published.sort_unstable();
            (
                name,
                published.len(),
                published[0].to_string(),
                published[published.len() - 1].to_string(),
                months
                    .iter()
                    .map(|m| published.iter().filter(|d| **d == m).count())
                    .collect(),
            )
        })
        .collect();
    labs.sort_by(|a, b| b.1.cmp(&a.1).then(b.3.cmp(&a.3)).then(rules::words::by_name(a.0, b.0)));
    html! {
        section.plate.coverage data-theme="dark" aria-labelledby="coverage-title" data-more="is-all" {
            header {
                h2 #coverage-title .display { "Who published what, month by month" }
                p.coverage-key aria-hidden="true" {
                    "1 table"
                    i data-n="1" {}
                    i data-n="2" {}
                    i data-n="3" {}
                    "4 or more"
                }
            }
            div.coverage-labs {
                @for (i, (name, total, from, to, counts)) in labs.iter().enumerate() {
                    @let shown = name.split(" (").next().unwrap_or(name);
                    button
                        type="button"
                        class=[(i > 5).then_some("is-more")]
                        data-do="pick"
                        data-pick={ "benchmarks=" (name) }
                        data-by="lab"
                        data-toggle
                        aria-pressed="false"
                        aria-label={
                            (shown)
                            ": "
                            (total)
                            " table"
                            @if *total != 1 { "s" }
                            ", "
                            @if from == to {
                                (month_word(to, true))
                            } @else {
                                (month_word(from, true))
                                " to "
                                (month_word(to, true))
                            }
                            " "
                            (&to[..4])
                        } {
                        span { (shown) }
                        @for (k, n) in counts.iter().enumerate() {
                            i
                                data-n=(if *n > 1 {2 + usize::from(*n > 3)} else {*n}.min(3))
                                title=[(*n > 0).then(|| say!(month_word(&months[k], false), ": ", n.to_string()))] {}
                        }
                        " "
                        b { (total) }
                    }
                }
            }
            div.coverage-foot {
                p {
                    "Columns run from "
                    (month_word(first, true))
                    " to "
                    (month_word(last, true))
                    " "
                    (&last[..4])
                    ". Choose a lab to see its tables."
                }
                button.coverage-more type="button" data-do="more" { "Show all " (labs.len()) " labs" }
            }
        }
    }
}

fn card(s: &BenchTable, title: &str, open: bool) -> Html {
    let find = [
        s.model.0,
        s.lab.0,
        s.source_kind.0,
        s.notes.map_or("", |n| n.0),
        &s.columns.iter().map(|c| c.0).collect::<Vec<_>>().join(" "),
        &s.rows
            .iter()
            .map(|r| r.first().map_or("", |c| c.0))
            .collect::<Vec<_>>()
            .join(" "),
    ]
    .join(" ");
    html! {
        section.bm-card
            #(s.id.0)
            data-find=(find)
            data-kind=(if is_card(s) {"card"} else {"release"})
            data-lab=(s.lab.0) {
            details.bm-details open[open] {
                summary {
                    h3.bm-title { (title) }
                    span.bm-lab { (s.lab.0) }
                    span.bm-count data-hits { (s.rows.len()) " rows" }
                    @if !s.released.is_empty() { time datetime=(s.released.0) { (day(&s.released)) } }
                    (icon_with(Icon::ChevronDown, 17, "bm-chev", "2"))
                }
                div.bm-body {
                    div.bm-source-line {
                        span { strong { (s.source_kind.0) } ", copied " (date(&s.accessed)) }
                        span.bm-card-actions {
                            button.copy-inline-btn
                                type="button"
                                data-do="csv"
                                data-said={ "Copied " (s.model.0) " table (" (s.rows.len()) " rows) as CSV" }
                                aria-label={ "Copy CSV of the " (s.model.0) " benchmark table" } {
                                "Copy CSV"
                            }
                            button.copy-inline-btn
                                type="button"
                                data-do="copy"
                                data-copy={ "/benchmarks#" (s.id.0) }
                                data-said={ "Copied link to " (s.model.0) " benchmarks" }
                                aria-label={ "Copy link to the " (s.model.0) " benchmark table" } {
                                "Copy link"
                            }
                            @if let Some(p) = s.model_page { a href=(p.path.0) { "API model page" } }
                            @if let Some(p) = s.local_page { a href=(p.path.0) { "Local AI page" } }
                            a href=(s.url.0) target="_blank" rel="noopener noreferrer" {
                                "Original "
                                (icon(Icon::ExternalLink, 11))
                            }
                        }
                    }
                    // It scrolls sideways on a phone, so a keyboard has to be able to reach it.
                    div.table-shell tabindex="0" role="group" aria-label={ (s.model.0) " benchmark table" } {
                        table.data-table.bm-table {
                            thead { tr { th { "Benchmark" } @for c in s.columns.iter() { th { (c.0) } } } }
                            tbody { @for r in s.rows.iter() { tr { @for c in r.iter() { td { (c.0) } } } } }
                        }
                    }
                    @if let Some(n) = s.notes { p.bm-notes { (n.0) } }
                }
            }
        }
    }
}

pub fn page() -> Page {
    let all = sorted();
    let cards = all.iter().filter(|s| is_card(s)).count();
    let mut groups: Vec<(String, Vec<&'static BenchTable>)> = vec![];
    for s in &all {
        let key = say!(s.lab.0, "/", s.released.0);
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, l)) => l.push(s),
            None => groups.push((key, vec![s])),
        }
    }
    let group_title = |tables: &[&BenchTable]| {
        let mut names: Vec<&str> = vec![];
        for t in tables {
            let n = t.model.0.split(" — ").next().unwrap_or("");
            if !names.contains(&n) {
                names.push(n);
            }
        }
        say!(
            names.iter().take(3).copied().collect::<Vec<_>>().join(", "),
            if names.len() > 3 {
                say!(" and ", (names.len() - 3).to_string(), " more")
            } else {
                String::new()
            }
        )
    };
    let first = all.first().map(|s| s.id.0);
    let body = html! {
        section.page-hero {
            div.container {
                h1.page-title { "Official AI benchmark results, transcribed" }
                p.page-lead {
                    (all.len())
                    " tables from "
                    (labs().len())
                    " labs, copied as they published them. Each lab picks its own test setup, so compare across tables "
                    "with care. For independent scores, open any "
                    a.text-link.inline-wrap-link href="/models" { "model page" }
                    "."
                }
            }
        }
        div.container.bm-page {
            div.directory-controls.find-bar {
                label.input-box {
                    (icon(Icon::Search, 18))
                    input
                        type="search"
                        name="q"
                        data-filter="benchmarks"
                        placeholder="Search model, lab or benchmark"
                        aria-label="Search benchmark tables";
                }
                button.btn.filter-btn
                    type="button"
                    aria-expanded="false"
                    aria-label="Filters"
                    data-do="reveal"
                    data-target="bm-filters" {
                    (icon(Icon::SlidersHorizontal, 17))
                    " "
                    span { "Filters" }
                }
            }
            div.directory-filters #bm-filters hidden {
                div.filter-group role="group" aria-label="Source kind" {
                    span { "Published in" }
                    @for (v, label) in [
                        ("all", say!("Anywhere (", all.len().to_string(), ")")),
                        (
                            "release",
                            say!("Release posts (", (all.len() - cards).to_string(), ")"),
                        ),
                        ("card", say!("Model cards (", cards.to_string(), ")")),
                    ] {
                        button.chip
                            type="button"
                            name="kind"
                            data-do="pick"
                            data-pick={ "benchmarks=" (v) }
                            aria-pressed=(if v == "all" {"true"} else {"false"}) {
                            (label)
                        }
                    }
                }
                label.filter-group {
                    span { "Published by" }
                    select.select-pill name="lab" data-choose="benchmarks" data-by="lab" aria-label="Filter by lab" {
                        option value="" { "All " (labs().len()) " labs" }
                        @for l in labs() { option value=(l) { (l) } }
                    }
                }
                div.filter-group.is-wide {
                    button.btn.btn-sm type="button" data-do="openall" data-list="benchmarks" { "Open all" }
                    button.btn.btn-sm type="button" data-do="share" { (icon(Icon::Share2, 14)) " Share view" }
                    a.btn.btn-sm href="/data/benchmarks.json" download="benchmarks.json" {
                        (icon(Icon::Download, 14))
                        " benchmarks.json"
                    }
                    button.btn.btn-ghost.btn-sm type="button" data-do="clear" data-list="benchmarks" {
                        (icon(Icon::RotateCcw, 14))
                        " Reset"
                    }
                }
            }
            button.chip.bm-matching type="button" data-do="only" data-list="benchmarks" aria-pressed="false" {
                "Matching rows only"
            }
            (coverage())
            p.directory-note.find-count aria-live="polite" {
                "Showing "
                span data-count="benchmarks" { (all.len()) }
                " of "
                (all.len())
                " tables, newest first"
            }
            div.directory-none data-none="benchmarks" hidden {
                p { "No benchmark tables match those filters." }
                button.btn.btn-primary type="button" data-do="clear" data-list="benchmarks" { "Clear filters" }
            }
            div.bm-stack #benchmarks data-rows="tbody tr" {
                @for (_, tables) in &groups {
                    @if tables.len() == 1 {
                        (card(tables[0], &tables[0].model, Some(tables[0].id.0) == first))
                    } @else {
                        details.bm-group data-group open[tables.iter().any(|t| Some(t.id.0) == first)] {
                            summary {
                                h3.bm-title { (group_title(tables)) }
                                span.bm-lab { (tables[0].lab.0) }
                                span.bm-count { (tables.len()) " tables" }
                                time datetime=(tables[0].released.0) { (day(&tables[0].released)) }
                                (icon_with(Icon::ChevronDown, 17, "bm-chev", "2"))
                            }
                            div.bm-group-body { @for t in tables { (card(t, &label(t), Some(t.id.0) == first)) } }
                        }
                    }
                }
            }
            p.directory-note {
                (grouped(rows() as u64))
                " rows in all, from release posts, evaluation PDFs and model cards, including the rivals each lab "
                "chose to show. “—” means the lab left a cell blank. Checked "
                (date(&DATES.evidence))
                ". "
                a href="/sources" { "All sources" }
                "."
            }
            section #conflicts .band aria-labelledby="h-conflicts" {
                div.section-head {
                    div {
                        h2 #h-conflicts {
                            "Where official numbers disagree ("
                            span data-count="conflict-rows" { (CONFLICTS.len()) }
                            ")"
                        }
                        p {
                            "Two official tables give different numbers for the same model and benchmark. We keep both."
                        }
                    }
                    label.input-box {
                        (icon(Icon::Search, 14))
                        input
                            type="search"
                            data-filter="conflict-rows"
                            placeholder="Filter by model or benchmark"
                            aria-label="Filter benchmark conflicts";
                    }
                }
                div.directory-none data-none="conflict-rows" hidden {
                    p { "No conflicts match that filter." }
                    button.btn.btn-sm type="button" data-do="clear" data-list="conflict-rows" { "Clear filter" }
                }
                div.table-shell {
                    table.data-table.bm-conflicts.phone-stack {
                        thead {
                            tr { th { "Benchmark" } th { "Model" } th { "Published values" } th { "Likely cause" } }
                        }
                        tbody #conflict-rows {
                            @for c in CONFLICTS.iter() {
                                tr data-find="" {
                                    td { (c.benchmark.0) }
                                    td data-label="Model" { (c.model.0) }
                                    td data-label="Published values" {
                                        div.bm-conflict-vals {
                                            @for v in c.values.iter() {
                                                div.bm-conflict-val {
                                                    strong.mono { (v.value.0) }
                                                    @let tables: Vec<_> = v
                                                        .found_in
                                                        .iter()
                                                        .filter_map(|id| TABLES.iter().find(|t| t.id == *id))
                                                        .collect();
                                                    span {
                                                        @for (i, t) in tables.iter().enumerate() {
                                                            @if i > 0 { ", " }
                                                            a href={ "#" (t.id.0) } { (t.model.0) }
                                                        }
                                                        @if tables.is_empty() { (v.source.0) }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    td data-label="Likely cause" { (c.cause.0) }
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    let _ = long_date;
    Page {
        path: "/benchmarks".into(),
        title: "Official AI benchmark results, transcribed".into(),
        description: say!(
            "Official benchmark tables from ",
            labs().len().to_string(),
            " AI labs (",
            span(),
            "): ",
            all.len().to_string(),
            " tables and ",
            grouped(rows() as u64),
            " rows from release posts, PDFs and model cards, with documented conflicts."
        ),
        section: Section::Models,
        active: "",
        styles: &["controls", "benchmarks"],
        terms: &[],
        tool: None,
        body,
    }
}

/// "Jun–Dec 2026": the months the tables were published.
fn span() -> String {
    let mut d: Vec<&str> = TABLES.iter().map(|t| &t.released.0[..7]).collect();
    rules::sort(&mut d, std::cmp::Ord::cmp);
    let (a, b) = (d[0], d[d.len() - 1]);
    if a[..4] == b[..4] {
        say!(month_word(a, false), "–", month_word(b, false), " ", &b[..4])
    } else {
        say!(
            month_word(a, false),
            " ",
            &a[..4],
            "–",
            month_word(b, false),
            " ",
            &b[..4]
        )
    }
}
