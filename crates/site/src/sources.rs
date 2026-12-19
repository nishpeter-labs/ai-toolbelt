//! Every source behind the site, grouped by website, with when we last read it.
use crate::{
    bits::{icon, icon_with, out},
    frame::{Page, Section},
    icon::Icon,
};
use facts::{DATES, Day, READING, Reading};
use maud::{Html, html};
use rules::words::{date, fixed};

const AREAS: [(&str, &str, &str); 3] = [
    ("API models & apps", "API & apps", "#12a37a"),
    ("Local AI", "Local AI", "#a5e3cb"),
    ("Official benchmarks", "Benchmarks", "#8d897e"),
];
const FEW: &str = "Sites cited once or twice";

pub fn site_of(url: &str) -> &str {
    let host = url
        .split("://")
        .nth(1)
        .unwrap_or(url)
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("");
    host.strip_prefix("www.").unwrap_or(host)
}
/// Some sources only state a month or a year.
fn checked_on(d: &str) -> String {
    match d.len() {
        10 => date(d),
        7 => {
            let full = date(&[d, "-01"].concat());
            full.split_once(' ').map_or(full.clone(), |(_, rest)| rest.into())
        }
        _ => d.into(),
    }
}
fn share(v: f64) -> String {
    [fixed(v * 100.0, 2).as_str(), "%"].concat()
}

/// How many sources were read on each day, split by the part of the site they support.
pub fn check_dates(list: &[&Reading]) -> Html {
    /// Days shown before the newest reading.
    const SPAN: i64 = 27;
    let Some(newest) = list.iter().filter(|s| s.checked.len() == 10).map(|s| s.checked.0).max() else {
        return html! {};
    };
    let first = Day::of(newest).days() - SPAN;
    let mut bars: Vec<(&str, [u32; 3])> = vec![];
    for s in list {
        let key = if s.checked.len() == 10 && Day::of(&s.checked).days() >= first {
            s.checked.0
        } else {
            "earlier"
        };
        let area = AREAS.iter().position(|a| a.0 == s.area.0).unwrap_or(0);
        if let Some((_, row)) = bars.iter_mut().find(|(k, _)| *k == key) {
            row[area] += 1;
        } else {
            let mut row = [0; 3];
            row[area] = 1;
            bars.push((key, row));
        }
    }
    let total = |row: &[u32; 3]| row.iter().sum::<u32>();
    let most = bars.iter().map(|(_, r)| total(r)).max().unwrap_or(1);
    // Where a day sits along the chart, from 0 to 1, with everything earlier at the start.
    let x = |key: &str| {
        let from_start = if key == "earlier" {
            0.0
        } else {
            (Day::of(key).days() - first) as f64 + 2.4
        };
        from_start / (SPAN as f64 + 2.4)
    };
    bars.sort_by(|a, b| x(a.0).total_cmp(&x(b.0)));
    let name = |key: &str| {
        if key == "earlier" {
            "Earlier".into()
        } else {
            let d = rules::words::long_date(key);
            d.rsplit_once(' ').map_or(d.clone(), |(a, _)| a.into())
        }
    };
    let label: Vec<String> = bars
        .iter()
        .map(|(k, r)| [name(k), ": ".into(), total(r).to_string()].concat())
        .collect();
    let back_day = |back: i64| Day::from_days(Day::of(newest).days() - back).iso();
    html! {
        figure.plate.checks data-theme="dark" {
            figcaption {
                strong { "When we last read each source" }
                span { @for (_, name, tone) in AREAS { span { i style={ "background:" (tone) } {} (name) } } }
            }
            div.checks-field role="img" aria-label=(label.join(", ")) {
                @for (k, row) in &bars {
                    @let n = total(row);
                    div.checks-bar
                        style={ "left:" (share(x(k))) ";height:" (share(f64::from(n) / f64::from(most))) }
                        title={ (if *k == "earlier" {"Earlier or undated".into()} else {date(k)}) ": " (n) } {
                        @if f64::from(n) > f64::from(most) * 0.1
                            && !bars
                                .iter()
                                .any(|(o, r)| o != k && (x(o) - x(k)).abs() < 0.05 && total(r) > n)
                        {
                            b { (n) }
                        }
                        @for (i, c) in row.iter().enumerate() {
                            @if *c > 0 { i style={ "flex-grow:" (c) ";background:" (AREAS[i].2) } {} }
                        }
                    }
                }
            }
            div.checks-scale aria-hidden="true" {
                span style="left:0" { "Earlier" }
                @for back in [20, 13, 6, 0] {
                    @let d = back_day(back);
                    span
                        style={
                            "left:"
                            (share((SPAN - back) as f64 / (SPAN as f64 + 2.4) + 2.4 / (SPAN as f64 + 2.4)))
                        } {
                        (date(&d).rsplit_once(' ').map_or(String::new(), |(a, _)| a.into()))
                    }
                }
            }
        }
    }
}

pub fn page() -> Page {
    let all: Vec<&Reading> = READING.iter().collect();
    let size = |site: &str| all.iter().filter(|s| site_of(&s.url) == site).count();
    let group_of = |s: &Reading| {
        if size(site_of(&s.url)) > 2 {
            site_of(&s.url).to_string()
        } else {
            FEW.into()
        }
    };
    let mut groups: Vec<(String, Vec<&Reading>)> = vec![];
    for s in &all {
        let g = group_of(s);
        match groups.iter_mut().find(|(k, _)| *k == g) {
            Some((_, l)) => l.push(s),
            None => groups.push((g, vec![s])),
        }
    }
    groups.sort_by(|(a, x), (b, y)| (a == FEW).cmp(&(b == FEW)).then(y.len().cmp(&x.len())).then(a.cmp(b)));
    let sites = all
        .iter()
        .map(|s| site_of(&s.url))
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    let count = |area: &str| all.iter().filter(|s| s.area == area).count();
    let body = html! {
        section.page-hero {
            div.container {
                h1.page-title { "Sources and citations" }
                p.page-lead {
                    "All "
                    (all.len())
                    " sources behind our prices, scores and hardware listings, with the date we last read each one. "
                    "Prices come only from each company’s own page."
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
                        data-filter="sources"
                        placeholder="Search lab, model or website"
                        aria-label="Search sources";
                }
            }
            div.filter-group.src-areas role="group" aria-label="Filter by section" {
                button.chip type="button" name="area" data-do="pick" data-pick="sources=all" aria-pressed="true" {
                    "All"
                }
                @for (id, name, tone) in AREAS {
                    button.chip
                        type="button"
                        name="area"
                        data-do="pick"
                        data-pick={ "sources=" (id) }
                        aria-pressed="false" {
                        i style={ "background:" (tone) } {}
                        (name)
                        " ("
                        (count(id))
                        ")"
                    }
                }
                button.chip.is-quiet.filter-reset type="button" data-do="clear" data-list="sources" {
                    (icon(Icon::RotateCcw, 14))
                    " Reset"
                }
            }
            p.directory-note.find-count aria-live="polite" {
                "Showing "
                span data-count="sources" { (all.len()) }
                " of "
                (all.len())
                " sources from "
                span data-sites="sources" { (sites) }
                " websites"
            }
            div.directory-none data-none="sources" hidden {
                p { "No sources match those filters." }
                button.btn.btn-primary type="button" data-do="clear" data-list="sources" { "Clear filters" }
            }
            div.bm-stack #sources {
                @for (site, list) in &groups {
                    @let last = list.iter().map(|s| s.checked.0).max().unwrap_or("");
                    details.bm-group data-group {
                        summary {
                            h2.bm-title { (site) }
                            span.src-mix aria-hidden="true" {
                                @for (id, _, tone) in AREAS {
                                    @let n = list.iter().filter(|s| s.area == id).count();
                                    @if n > 0 { i style={ "flex-grow:" (n) ";background:" (tone) } {} }
                                }
                            }
                            span.bm-count { (list.len()) " source" @if list.len() != 1 { "s" } }
                            time { (without_year(&checked_on(last))) }
                            (icon_with(Icon::ChevronDown, 17, "bm-chev", "2"))
                        }
                        div.table-shell {
                            table.data-table.sources-table {
                                thead {
                                    tr {
                                        th { "Source" }
                                        th { "Type" }
                                        th { "Used for" }
                                        th.num { "Checked" }
                                        th { span.sr-only { "Copy link" } }
                                    }
                                }
                                tbody {
                                    @for s in list {
                                        @let host = site_of(&s.url);
                                        @let rest = s.url.split_once(host).map_or("", |(_, r)| r).trim_end_matches('/');
                                        tr
                                            data-find={
                                                (s.area.0)
                                                " "
                                                (s.title.0)
                                                " "
                                                (s.kind.0)
                                                " "
                                                (s.url.0)
                                                " "
                                                (s.checked.0)
                                            }
                                            data-kind=(s.area.0)
                                            data-site=(host)
                                            data-md={ (s.area.0) "\t" (s.title.0) "\t" (s.url.0) "\t" (s.checked.0) } {
                                            td {
                                                (out(&s.url, html! {(s.title.0)}))
                                                small { @if *site == FEW { (host) } (rest) }
                                            }
                                            td { (if s.kind.is_empty() {"Primary reference"} else {&s.kind.0}) }
                                            td { (s.area.0) }
                                            td.num { (checked_on(&s.checked)) }
                                            td.num {
                                                button.src-copy-btn
                                                    type="button"
                                                    data-do="copy"
                                                    data-copy=(s.url.0)
                                                    aria-label={ "Copy URL for " (s.title.0) } {
                                                    "Copy"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div.src-foot {
                div {
                    h2.display { "Use this data" }
                    p {
                        "It’s open under CC BY 4.0. Official benchmarks and independent Artificial Analysis scores are "
                        "always labelled apart. Last verified "
                        (date(&DATES.evidence))
                        "."
                    }
                    div.bm-actions {
                        a.btn href="/data/sources.json" download="sources.json" {
                            (icon(Icon::Download, 15))
                            " sources.json"
                        }
                        button.btn type="button" data-do="copy" data-copy="/data/sources.json" {
                            (icon(Icon::Copy, 15))
                            " JSON link"
                        }
                        button.btn
                            type="button"
                            data-do="markdown"
                            data-list="sources"
                            data-head="Area\tSource\tURL\tChecked" {
                            (icon(Icon::Copy, 15))
                            " Markdown"
                        }
                        button.btn type="button" data-do="share" { (icon(Icon::Share2, 15)) " Share view" }
                    }
                    p {
                        "See also "
                        a href="/benchmarks" { "official benchmarks" }
                        " and "
                        a href="/methods" { "how this guide works" }
                        "."
                    }
                }
                (check_dates(&all))
            }
        }
    };
    Page {
        path: "/sources".into(),
        title: "Sources and citations".into(),
        description: "The primary and independent sources behind AI Toolbelt’s prices, benchmark scores, model specs \
            and hardware listings, with verified dates."
            .into(),
        section: Section::About,
        active: "",
        styles: &["controls", "benchmarks"],
        terms: &[],
        tool: None,
        body,
    }
}
fn without_year(text: &str) -> &str {
    match text.rsplit_once(' ') {
        Some((rest, y)) if y.len() == 4 && y.bytes().all(|b| b.is_ascii_digit()) => rest,
        _ => text,
    }
}
