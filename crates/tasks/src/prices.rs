//! Notices when a price page changes. data/sources/prices.json keeps the dollar amounts each page showed when someone
//! last read it, or null for a page that shows different ones by country or from one visit to the next.
//! `npm run fresh -- --online` compares them with the page now, and `npm run prices` saves them again once the changes
//! have been read.
use crate::{Result, fetch};
use facts::{SOURCES, Source};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
};

type Amounts = BTreeSet<String>;

fn file() -> PathBuf {
    crate::root().join("data/sources/prices.json")
}

/// Every page we cite for a price, once.
fn pages() -> BTreeMap<&'static str, &'static Source> {
    SOURCES
        .iter()
        .map(|(_, s)| (s.url.0, s))
        .filter(|(_, s)| [s.title, s.covers].iter().any(|t| t.to_lowercase().contains("pric")))
        .collect()
}

/// The dollar amounts a page shows: "$1.50" and "$1,000", without scripts, styles or the gap some pages leave.
fn amounts(html: &str) -> Amounts {
    let mut text = String::new();
    let mut rest = html;
    while let Some(open) = rest.find('<') {
        text += &rest[..open];
        let tag = &rest[open..];
        let skip = ["script", "style"].iter().find(|t| tag[1..].starts_with(**t));
        let end = match skip {
            Some(t) => tag.find(&format!("</{t}")).unwrap_or(tag.len()),
            None => tag.find('>').map_or(tag.len(), |i| i + 1),
        };
        // Something always moves on, or a page could hold this up for ever.
        rest = &tag[end.max(1)..];
    }
    text += rest;
    text.split('$')
        .skip(1)
        .filter_map(|after| {
            let after = after.trim_start();
            let end = after
                .find(|c: char| !c.is_ascii_digit() && c != '.' && c != ',')
                .unwrap_or(after.len());
            let amount = after[..end].trim_end_matches(['.', ',']);
            amount
                .starts_with(|c: char| c.is_ascii_digit())
                .then(|| format!("${amount}"))
        })
        .collect()
}

/// The last reading of each page. A page that varies has none, so a person reads it.
fn saved() -> BTreeMap<String, Option<Amounts>> {
    fs::read_to_string(file())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

/// What changed between two readings, in words. Nothing when the amounts are the same.
fn changed(before: &Amounts, now: &Amounts) -> Option<String> {
    let list = |a: &Amounts, b: &Amounts| a.difference(b).cloned().collect::<Vec<_>>().join(", ");
    let (new, gone) = (list(now, before), list(before, now));
    match (new.is_empty(), gone.is_empty()) {
        (true, true) => None,
        (false, true) => Some(format!("now shows {new}")),
        (true, false) => Some(format!("no longer shows {gone}")),
        (false, false) => Some(format!("now shows {new}, and no longer {gone}")),
    }
}

/// Prints the pages whose prices differ from the last reading, and the ones that need a person.
pub fn compare() {
    let before = saved();
    println!("\nComparing {} price pages with the last reading...", pages().len());
    let mut unread = vec![];
    for (url, s) in pages() {
        if let Some(None) = before.get(url) {
            unread.push(s.title.0);
            continue;
        }
        let now = amounts(&fetch(url));
        match before.get(url).and_then(Option::as_ref) {
            _ if now.is_empty() => unread.push(s.title.0),
            None => println!("CHECK {}: new here, so read it and run `npm run prices`", s.title),
            Some(old) => {
                // Some pages vary from one visit to the next, so a change has to be there twice.
                if changed(old, &now).is_some()
                    && let Some(what) = changed(old, &amounts(&fetch(url)))
                {
                    println!("CHECK {} {what}. {url}", s.title);
                }
            }
        }
    }
    if !unread.is_empty() {
        println!(
            "Read these yourself, since they show a program no prices or varying ones: {}.",
            unread.join("; ")
        );
    }
}

/// Saves what every page shows now. A page that can't be read keeps its last reading.
pub fn save() -> Result {
    let before = saved();
    let mut now = BTreeMap::new();
    for url in pages().into_keys() {
        let last = before.get(url);
        let found = if let Some(None) = last {
            Amounts::new()
        } else {
            amounts(&fetch(url))
        };
        if !found.is_empty() {
            now.insert(url.to_string(), Some(found));
        } else if let Some(last) = last {
            now.insert(url.to_string(), last.clone());
        }
    }
    println!(
        "Saved the prices on {} of {} pages.",
        now.values().flatten().count(),
        pages().len()
    );
    fs::write(file(), serde_json::to_string_pretty(&now)? + "\n")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn set(all: &[&str]) -> Amounts {
        all.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn a_page_gives_the_prices_people_see() {
        let html =
            "<script>var a='$99'</script><style>.b{}</style><p>From $1.50, or $ <b>20</b> a month.</p>$1,000. $x";
        assert_eq!(amounts(html), set(&["$1.50", "$20", "$1,000"]));
        assert!(amounts("<script>never closed $5").is_empty());
    }

    #[test]
    fn only_a_changed_price_is_worth_saying() {
        let old = set(&["$10", "$20"]);
        assert_eq!(changed(&old, &set(&["$20", "$10"])), None);
        assert_eq!(
            changed(&old, &set(&["$10", "$25"])).as_deref(),
            Some("now shows $25, and no longer $20")
        );
    }
}
