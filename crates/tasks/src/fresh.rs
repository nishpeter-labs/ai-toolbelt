//! What needs re-reading, from the site's own data (the rules are in crates/rules/src/fresh.rs). With `--online`
//! it also compares every score and benchmark cost with Artificial Analysis, and names newer releases listed there.
//! Official price pages aren't compared: read those yourself.
use facts::{DATES, Day, MODELS, Model};
use std::{process::Command, thread, time::Duration};

pub fn run(online: bool) {
    rules::set_today(&std::env::var("TODAY").unwrap_or_else(|_| Day::today().iso()));
    let today = rules::today();
    let due = rules::fresh::checks(today);
    if due.is_empty() {
        println!("{today}: nothing is due.");
    } else {
        println!("{today}: {} to look at\n", due.len());
        for c in due {
            println!("{}  {}.\n      {}", if c.due { "DUE " } else { "SOON" }, c.what, c.how);
        }
    }
    if online {
        compare_online(today);
    }
}

fn compare_online(today: &str) {
    let scored: Vec<&Model> = MODELS
        .iter()
        .filter(|m| m.aa.is_some() && m.aa_url.is_some() && m.retired.is_none_or(|r| r.0 > today))
        .collect();
    println!("\nComparing {} models with Artificial Analysis...", scored.len());
    let (mut differ, mut unread) = (0, 0);
    for m in scored {
        let url = m.aa_url.map_or("", |u| u.0);
        let page = fetch(url);
        let live = live_scores(&page.replace("\\\"", "\""), m);
        let mut notes: Vec<String> = vec![];
        let known = m
            .superseded
            .and_then(|s| MODELS.iter().find(|x| x.id == s))
            .map(|x| same(&x.name));
        if let Some(newer) = newer_release(&page)
            && Some(same(&newer)) != known
        {
            notes.push(format!("a newer release is listed: {newer}"));
        }
        if let (Some(v), true) = (m.score_version, live.is_empty() && page.contains(DATES.score_version.0)) {
            println!("old   {}: still only scored on {v}", m.name);
            continue;
        }
        let held = ours(m);
        // A model with a single setting is the same run whatever each side calls it.
        let only = held.len() == 1 && live.len() == 1;
        for (level, index, cost) in held {
            let Some((score, now_cost)) = live
                .iter()
                .find(|(l, ..)| only || *l == level)
                .map(|(_, s, c)| (*s, *c))
            else {
                if !live.is_empty() {
                    notes.push(format!("{level} is no longer scored"));
                }
                continue;
            };
            if (score - index).abs() > 0.06 {
                notes.push(format!("{level} score {index} is now {score:.1}"));
            }
            if cost > 0.0 && (now_cost - cost).abs() / cost > 0.02 {
                notes.push(format!("{level} cost ${cost} is now ${now_cost:.3}"));
            }
        }
        if live.is_empty() {
            unread += 1;
        }
        if !notes.is_empty() {
            differ += 1;
        }
        let (mark, tail) = match (notes.is_empty(), live.is_empty()) {
            (false, _) => ("CHECK", format!(": {}", notes.join("; "))),
            (true, false) => ("same ", String::new()),
            (true, true) => ("?    ", format!(": couldn’t read {url}")),
        };
        println!("{mark} {}{tail}", m.name);
        thread::sleep(Duration::from_millis(400));
    }
    println!(
        "\n{differ} to check, {unread} unreadable. Read the official price pages yourself: they aren’t compared here."
    );
}

/// The page, or nothing when it can't be read. curl comes with macOS, Linux and Windows.
fn fetch(url: &str) -> String {
    Command::new("curl")
        .args([
            "--silent",
            "--location",
            "--fail",
            "--max-time",
            "30",
            "--user-agent",
            "Mozilla/5.0",
            url,
        ])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

/// Our figures for each effort level: (level, score, cost per task).
fn ours(m: &Model) -> Vec<(String, f64, f64)> {
    if m.efforts.is_empty() {
        m.aa.map(|a| (a.effort.to_lowercase(), a.index, a.task_cost))
            .into_iter()
            .collect()
    } else {
        m.efforts
            .iter()
            .map(|e| (e.level.to_string(), e.index, e.task_cost))
            .collect()
    }
}

/// The first 60 characters, in lower case, with anything but letters, digits and dots as single spaces.
fn same(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars().take(60).flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() || c == '.' {
            out.push(c);
        } else if !out.ends_with(' ') {
            out.push(' ');
        }
    }
    out
}

/// Each effort level the page lists for this model: (level, score, cost per task). The page's own data has one
/// object per level: its name, then its effort, score and cost.
fn live_scores(text: &str, m: &Model) -> Vec<(String, f64, f64)> {
    let mut found: Vec<(String, f64, f64)> = vec![];
    for part in text.split("\"shortName\":\"").skip(1) {
        if !same(part).starts_with(&same(&m.name)) {
            continue;
        }
        let plain = part
            .split('"')
            .next()
            .is_some_and(|n| n.to_lowercase().contains("non-reasoning"));
        let level = after(part, "\"effort\":{\"slug\":\"", |c| c != '"')
            .or(plain.then_some("non-reasoning"))
            .map(str::to_string)
            .or_else(|| m.aa.map(|a| a.effort.to_lowercase()));
        let number = |key| after(part, key, |c: char| c.is_ascii_digit() || c == '.').and_then(|v| v.parse().ok());
        let score = number("\"intelligenceIndex\":");
        let cost = number("\"intelligenceIndexCostPerTask\":{\"cost\":{\"total\":");
        if let (Some(level), Some(score), Some(cost)) = (level, score, cost)
            && !found.iter().any(|(l, ..)| *l == level)
        {
            found.push((level, score, cost));
        }
    }
    found
}

/// What follows `key` in `text`, for as long as `keep` allows.
fn after<'a>(text: &'a str, key: &str, keep: impl Fn(char) -> bool) -> Option<&'a str> {
    let start = text.find(key)? + key.len();
    let rest = &text[start..];
    let end = rest.find(|c| !keep(c)).unwrap_or(rest.len());
    (end > 0).then(|| &rest[..end])
}

/// "This model has a newer release, <a …>Name</a>": the name.
fn newer_release(html: &str) -> Option<String> {
    let html = html.replace("<!-- -->", "");
    let mut rest = &html[html.find("newer release, ")? + "newer release, ".len()..];
    while rest.starts_with('<') {
        rest = &rest[rest.find('>')? + 1..];
    }
    let name = rest[..rest.find('<')?].trim();
    (!name.is_empty()).then(|| name.to_string())
}

#[cfg(test)]
mod tests {
    use super::{after, newer_release, same};

    #[test]
    fn reads_the_page_as_the_site_did() {
        assert_eq!(same("GPT-6.2 Sol (xhigh)"), "gpt 6.2 sol xhigh ");
        assert_eq!(
            after("\"intelligenceIndex\":57.3,", "\"intelligenceIndex\":", |c| c
                .is_ascii_digit()
                || c == '.'),
            Some("57.3")
        );
        assert_eq!(
            newer_release("has a newer release, <!-- --><a href=\"/x\"><b>GPT-6.3 Astra</b></a>."),
            Some("GPT-6.3 Astra".into())
        );
        assert_eq!(newer_release("no news"), None);
    }
}
