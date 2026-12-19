//! Writes the drawings the site uses: Lucide icons (ISC licence, from the lucide-static package) for every `Icon::`
//! name the code mentions, and the Lobe Icons logos (MIT licence) kept in art/logos.json. Run `npm run icons`
//! after using a new icon; the output is committed.
use crate::Result;
use serde_json::{Map, Value};
use std::{collections::BTreeSet, fs, path::Path, process::Command};

pub fn run() -> Result {
    let root = crate::root();
    // Pages and their tools are the only code that draws icons.
    let mut used = BTreeSet::new();
    icon_names(&root.join("crates/site"), &mut used)?;
    icon_names(&root.join("crates/tools"), &mut used)?;
    used.remove("ALL");

    let mut icons = String::from(
        "//! Lucide icons (ISC licence), drawn from the lucide-static package by `npm run icons`.\n\
         \
            #[derive(Clone, Copy, PartialEq)]\npub enum Icon {\n",
    );
    for name in &used {
        icons += &format!("    {name},\n");
    }
    icons += concat!(
        "}\nimpl Icon {\n",
        "    /// The shapes inside the 24 by 24 frame. Always inlined, so a page or tool keeps only the icons it ",
        "draws.\n",
        "    #[allow(clippy::inline_always, reason = ",
        "\"each call names a constant icon, so inlining folds the match away\")]\n",
        "    #[inline(always)]\n",
        "    pub const fn shapes(self) -> &'static str {\n",
        "        match self {\n",
    );
    for name in &used {
        let svg = fs::read_to_string(root.join(format!("node_modules/lucide-static/icons/{}.svg", kebab(name))))?;
        icons += &format!("            Icon::{name} => r#\"{}\"#,\n", shapes(&svg));
    }
    icons += "        }\n    }\n}\n";

    let logos: Map<String, Value> = serde_json::from_str(&fs::read_to_string(root.join("art/logos.json"))?)?;
    let mut logo = String::from(
        "//! Brand icons from Lobe Icons (MIT licence), single-colour paths only. Logos are trademarks of their \
            owners\n\
         //! and are used only to identify their products.\npub const fn logo(name: &str) -> \
            &'static str {\n    match name.as_bytes() {\n",
    );
    let mut names: Vec<&String> = logos.keys().collect();
    names.sort();
    for name in names {
        let paths = logos[name].as_str().unwrap_or_default().replace("></path>", "/>");
        logo += &format!("        b\"{name}\" => r#\"{paths}\"#,\n");
    }
    logo += "        _ => \"\",\n    }\n}\n";

    let site = root.join("crates/site/src");
    fs::write(site.join("icon.rs"), icons)?;
    fs::write(site.join("logo.rs"), logo)?;
    // Laid out like the rest of the code, so the formatter's check passes.
    let formatted = Command::new("rustfmt")
        .args(["--edition", "2024"])
        .args([site.join("icon.rs"), site.join("logo.rs")])
        .current_dir(&root)
        .status()?;
    if !formatted.success() {
        return Err("rustfmt couldn't lay out icon.rs and logo.rs".into());
    }
    println!("{} icons, {} logos", used.len(), logos.len());
    Ok(())
}

/// Every name used as `Icon::Name` in the Rust under `dir`.
fn icon_names(dir: &Path, out: &mut BTreeSet<String>) -> Result {
    for entry in fs::read_dir(dir)?.flatten() {
        let path = entry.path();
        if path.is_dir() {
            icon_names(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = fs::read_to_string(&path)?;
            for (at, _) in text.match_indices("Icon::") {
                let name: String = text[at + 6..].chars().take_while(char::is_ascii_alphanumeric).collect();
                if !name.is_empty() {
                    out.insert(name);
                }
            }
        }
    }
    Ok(())
}

/// `ArrowLeft` as lucide's file name: "arrow-left". `Share2` is "share-2".
fn kebab(name: &str) -> String {
    let mut out = String::new();
    let mut prev: Option<char> = None;
    for c in name.chars() {
        let after_lower =
            prev.is_some_and(|p| p.is_ascii_lowercase()) && (c.is_ascii_uppercase() || c.is_ascii_digit());
        let after_digit = prev.is_some_and(|p| p.is_ascii_digit()) && c.is_ascii_uppercase();
        if after_lower || after_digit {
            out.push('-');
        }
        out.push(c.to_ascii_lowercase());
        prev = Some(c);
    }
    out
}

/// The shapes inside an icon's <svg>, each as <tag a="b"/> with its attributes in the file's order.
fn shapes(svg: &str) -> String {
    let open = svg
        .find("<svg")
        .and_then(|at| svg[at..].find('>').map(|end| at + end + 1))
        .unwrap_or(0);
    let inner = &svg[open..svg.rfind("</svg>").unwrap_or(svg.len())];
    let mut out = String::new();
    for tag in inner.split('<').skip(1) {
        let Some(end) = tag.find('>') else { continue };
        let tag = tag[..end].trim_end_matches('/').trim_end();
        let name: String = tag
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if name.is_empty() {
            continue; // a closing tag or a comment
        }
        let mut attrs = vec![];
        let mut rest = &tag[name.len()..];
        while let Some(eq) = rest.find("=\"") {
            let key = rest[..eq].trim().rsplit(char::is_whitespace).next().unwrap_or_default();
            let value_end = rest[eq + 2..].find('"').map_or(rest.len(), |e| eq + 2 + e);
            attrs.push(format!("{key}=\"{}\"", &rest[eq + 2..value_end]));
            rest = &rest[(value_end + 1).min(rest.len())..];
        }
        out += &format!("<{name} {}/>", attrs.join(" "));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{kebab, shapes};

    #[test]
    fn names_follow_lucide() {
        assert_eq!(kebab("ArrowLeft"), "arrow-left");
        assert_eq!(kebab("Share2"), "share-2");
        assert_eq!(kebab("GitCompareArrows"), "git-compare-arrows");
    }

    #[test]
    fn keeps_each_shape_and_its_attributes() {
        let svg =
            "<svg xmlns=\"x\" width=\"24\">\n  <path d=\"M5 12h14\" />\n  <circle cx=\"5\" cy=\"6\" r=\"3\" />\n</svg>";
        assert_eq!(shapes(svg), "<path d=\"M5 12h14\"/><circle cx=\"5\" cy=\"6\" r=\"3\"/>");
    }
}
