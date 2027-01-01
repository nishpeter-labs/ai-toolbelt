//! Checks that need the finished site: no id used twice on a page, no page naming a file that isn't there, every
//! lab and brand has its logo and colour, logo files exist and are all used, links from benchmark tables lead to
//! pages, and facts on hold name real facts. Any problem stops the build. Checks on data/ alone run earlier, in
//! crates/facts.
use facts::{APPS, HARDWARE, JOBS, LOCAL_MODELS, LOCAL_TOOLS, MODELS, RUNS, SHORTLISTS, SOURCES, TABLES};
use site::{frame::Page, marks, model::lab_logo};
use std::{collections::BTreeSet, fs, path::Path};

pub fn site(root: &Path, pages: &[Page]) -> Vec<String> {
    let mut p = vec![];
    let paths: BTreeSet<&str> = pages.iter().map(|x| x.path.as_str()).collect();

    // A lab missing from these would drop out of filters, or show another lab's logo or no colour.
    let labs: BTreeSet<&str> = MODELS.iter().map(|m| m.lab.0).collect();
    for lab in labs {
        if !rules::words::LABS.contains(&lab) {
            p.push(format!("add \"{lab}\" to LABS in crates/rules/src/words.rs"));
        }
        if rules::models::lab_color(lab) == "var(--ink)" {
            p.push(format!(
                "add a colour for \"{lab}\" to lab_color in crates/rules/src/models.rs"
            ));
        }
        if lab != "StepFun" && lab_logo(lab).0 == "stepfun" {
            p.push(format!(
                "add a logo for \"{lab}\" to lab_logo in crates/site/src/model.rs"
            ));
        }
    }

    // Every brand on Local AI pages has a logo file, every file is used, and none is heavy.
    let mut used = BTreeSet::new();
    let mut need = |p: &mut Vec<String>, what: &str, name: &str, file: &'static str| {
        if file.is_empty() {
            p.push(format!("add a {what} logo for \"{name}\" in crates/site/src/marks.rs"));
        } else {
            used.insert(file);
        }
    };
    for m in LOCAL_MODELS {
        need(&mut p, "model maker", &m.lab, marks::lab_mark(&m.lab));
    }
    for h in HARDWARE {
        need(&mut p, "hardware maker", &h.maker, marks::maker_mark(&h.maker));
    }
    for t in LOCAL_TOOLS
        .iter()
        .filter(|t| !marks::TOOLS_WITHOUT_LOGO.contains(&t.id.0))
    {
        need(&mut p, "tool", &t.id, marks::tool_mark(&t.id));
    }
    need(&mut p, "cloud", "OpenRouter", marks::cloud_mark("OpenRouter"));
    let dir = root.join("public/local-marks");
    for f in &used {
        match fs::metadata(dir.join(f)) {
            Err(_) => p.push(format!("public/local-marks/{f} is missing")),
            Ok(meta) if meta.len() > 24_000 => p.push(format!("public/local-marks/{f} is over 24 KB")),
            Ok(_) => {}
        }
    }
    for f in fs::read_dir(&dir).into_iter().flatten().flatten() {
        let name = f.file_name().to_string_lossy().into_owned();
        if !used.contains(name.as_str()) {
            p.push(format!("public/local-marks/{name} isn't used by any page"));
        }
    }

    if rules::models::comparisons().len() < 3 {
        p.push("fewer than three comparisons to suggest (crates/rules/src/models.rs)".into());
    }
    for t in TABLES {
        for link in [t.model_page, t.local_page].into_iter().flatten() {
            if !paths.contains(link.path.split('#').next().unwrap_or_default()) {
                p.push(format!(
                    "data/benchmarks/tables/{}.json links to {}, which isn't a page",
                    t.id, link.path
                ));
            }
        }
    }

    // A fact on hold has to be something that exists, with a sentence for visitors.
    let mut known: BTreeSet<String> = SOURCES.iter().map(|(k, _)| (*k).to_string()).collect();
    known.extend(JOBS.iter().map(|j| format!("guide/{}", j.id)));
    known.extend(MODELS.iter().map(|m| format!("rate/{}", m.id)));
    known.extend(SHORTLISTS.iter().map(|s| format!("shortlist/{}", s.id)));
    for a in APPS {
        for plan in a
            .free_tier
            .iter()
            .map(|_| "Free")
            .chain(a.paid_tiers.iter().map(|t| t.name.0))
        {
            known.insert(format!("plan/{}/{plan}", a.id));
            known.insert(format!("reports/{}/{plan}", a.id));
        }
    }
    known.extend(
        LOCAL_MODELS
            .iter()
            .flat_map(|m| m.builds.iter())
            .map(|b| format!("build/{}", b.id)),
    );
    known.extend(RUNS.iter().map(|r| format!("run/{}", r.id)));
    for (key, why) in rules::review::HOLDS {
        if !known.contains(*key) {
            p.push(format!(
                "crates/rules/src/review.rs: \"{key}\" on hold isn't a known fact"
            ));
        }
        if why.trim().is_empty() {
            p.push(format!(
                "crates/rules/src/review.rs: \"{key}\" needs a sentence for visitors"
            ));
        }
    }
    p
}

/// An id used twice on one page. Links, labels and drawings that point at it would find only the first, and a
/// drawing whose shading sits in a hidden copy loses it.
pub fn repeated_id(path: &str, html: &str) -> Option<String> {
    let mut seen = BTreeSet::new();
    html.split(" id=\"").skip(1).find_map(|rest| {
        let id = &rest[..rest.find('"')?];
        (!seen.insert(id)).then(|| format!("{path}: the id \"{id}\" is used more than once"))
    })
}

/// The first fingerprinted file a page names that the build didn't write, such as a drawing or a tool.
pub fn missing_asset(path: &str, html: &str, exists: impl Fn(&str) -> bool) -> Option<String> {
    html.match_indices("/assets/").find_map(|(at, _)| {
        let end = html[at + 8..]
            .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')))
            .map_or(html.len(), |n| at + 8 + n);
        let address = &html[at..end];
        (!exists(address)).then(|| format!("{path} names {address}, which the build didn't write"))
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_repeated_id_is_named() {
        assert_eq!(super::repeated_id("/a", r#"<p id="x"></p><p id="y"></p>"#), None);
        assert_eq!(
            super::repeated_id("/a", r#"<svg><g id="shade"></g></svg><svg><g id="shade"></g></svg>"#).as_deref(),
            Some(r#"/a: the id "shade" is used more than once"#)
        );
    }

    #[test]
    fn a_missing_asset_is_named() {
        let html = r#"<img src="/assets/laptop-0a.svg"><style>a{b:url(/assets/inter-1b.woff2)}</style>"#;
        assert_eq!(super::missing_asset("/a", html, |_| true), None);
        assert_eq!(
            super::missing_asset("/a", html, |a| a.contains("laptop")).as_deref(),
            Some("/a names /assets/inter-1b.woff2, which the build didn't write")
        );
    }
}
