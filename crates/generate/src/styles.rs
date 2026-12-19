//! Each page loads only the stylesheets it names. This stops the build when a page draws something whose look
//! lives in a sheet it doesn't load, such as a 3D icon without `art.css` or a drawn computer without
//! `device.css`. Either would show broken.
//!
//! It reads the finished page, so it sees everything the page is first drawn with. Parts a tool draws later
//! from the visitor's settings come from the same Rust code, so they are covered wherever the ready-made page
//! shows them.
use std::{collections::BTreeSet, fs, io, path::Path};

/// Sheets that give a drawing or control used on several pages its basic look. A page that shows one must load
/// the sheet, even when the page's own sheet sizes or places it.
const PARTS: &[&str] = &[
    "art",
    "controls",
    "cost-scale",
    "curve",
    "device",
    "lines",
    "map",
    "memory",
    "skyline",
];

struct Sheet {
    name: String,
    /// Every class its selectors name.
    styled: BTreeSet<String>,
    /// Classes it styles on their own, such as `.device-mark { … }`, rather than in some context.
    base: BTreeSet<String>,
}

/// Every stylesheet in `styles/`.
pub struct Sheets(Vec<Sheet>);

impl Sheets {
    pub fn read(dir: &Path) -> io::Result<Self> {
        let mut sheets = vec![];
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if path.extension().is_some_and(|e| e == "css") {
                let css = fs::read_to_string(&path)?;
                let own = |found: BTreeSet<&str>| found.into_iter().map(String::from).collect();
                sheets.push(Sheet {
                    name: path.file_stem().unwrap_or_default().to_string_lossy().into_owned(),
                    styled: own(styled(&css)),
                    base: own(base(&css)),
                });
            }
        }
        sheets.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(Self(sheets))
    }

    /// What's wrong with the styles of the page at `path`: `loads` names the sheets it loads, and `css` is all
    /// of its CSS, including any written for that page alone.
    pub fn missing(&self, path: &str, html: &str, loads: &[&str], css: &str) -> Vec<String> {
        let used = used(html);
        let (mut problems, mut told) = (vec![], BTreeSet::new());
        // A drawing or control whose sheet is missing.
        for sheet in self
            .0
            .iter()
            .filter(|s| PARTS.contains(&s.name.as_str()) && !loads.contains(&s.name.as_str()))
        {
            let needs: Vec<&str> = used.iter().copied().filter(|c| sheet.base.contains(*c)).collect();
            if let Some(class) = needs.first() {
                problems.push(format!(
                    "{path} uses .{class}, so it needs \"{}\" in its styles",
                    sheet.name
                ));
            }
            told.extend(needs);
        }
        // Anything else that nothing the page loads styles, but another sheet does.
        let loaded = styled(css);
        for class in used.difference(&loaded).filter(|c| !told.contains(*c)) {
            let from: Vec<&str> = self
                .0
                .iter()
                .filter(|s| s.styled.contains(*class))
                .map(|s| s.name.as_str())
                .collect();
            if !from.is_empty() {
                problems.push(format!(
                    "{path} uses .{class}, which only {} styles: add it to the page's styles",
                    from.join(" or ")
                ));
            }
        }
        problems
    }
}

/// The class names a page's markup uses.
fn used(html: &str) -> BTreeSet<&str> {
    let mut classes = BTreeSet::new();
    let mut rest = html;
    while let Some(at) = rest.find(" class=\"") {
        let value = &rest[at + 8..];
        let end = value.find('"').unwrap_or(value.len());
        classes.extend(value[..end].split_ascii_whitespace());
        rest = &value[end..];
    }
    classes
}

/// The class names in a stylesheet's selectors. Values, strings and comments are skipped, so `1.5rem` or a file
/// name in `url()` doesn't count.
fn styled(css: &str) -> BTreeSet<&str> {
    selectors(css).into_iter().flat_map(classes_in).collect()
}

/// The classes a stylesheet styles on their own: `.a` and `.b` in `.a, .b { … }`, but not in `.c .a`.
fn base(css: &str) -> BTreeSet<&str> {
    selectors(css)
        .into_iter()
        .flat_map(each_selector)
        .filter_map(|s| {
            s.trim()
                .strip_prefix('.')
                .filter(|name| !name.is_empty() && name.bytes().all(is_name_byte))
        })
        .collect()
}

/// The text before each `{` that starts a rule, leaving out at-rules such as `@media (…)`.
fn selectors(css: &str) -> Vec<&str> {
    let bytes = css.as_bytes();
    let mut found = vec![];
    let (mut start, mut i, mut quote) = (0, 0, None);
    while i < bytes.len() {
        let c = bytes[i];
        match quote {
            Some(_) if c == b'\\' => i += 1,
            Some(q) if c == q => quote = None,
            None if c == b'"' || c == b'\'' => quote = Some(c),
            None if c == b'/' && bytes.get(i + 1) == Some(&b'*') => {
                i = css[i + 2..].find("*/").map_or(bytes.len(), |end| i + 2 + end + 1);
                start = i + 1;
            }
            None if c == b'{' => {
                let selector = &css[start..i];
                if !selector.trim_start().starts_with('@') {
                    found.push(selector);
                }
                start = i + 1;
            }
            None if c == b'}' || c == b';' => start = i + 1,
            // Inside a string, or text between the marks above.
            _ => {}
        }
        i += 1;
    }
    found
}

/// A selector list split at its top-level commas: `.a, :is(.b, .c)` gives `.a` and `:is(.b, .c)`.
fn each_selector(list: &str) -> Vec<&str> {
    let (mut parts, mut depth, mut start) = (vec![], 0_i32, 0);
    for (i, c) in list.char_indices() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&list[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&list[start..]);
    parts
}

/// `.a.b:hover > .c[title=".d"]` gives a, b and c.
fn classes_in(selector: &str) -> Vec<&str> {
    let bytes = selector.as_bytes();
    let mut quote = None;
    let mut found = vec![];
    for (i, &c) in bytes.iter().enumerate() {
        match quote {
            Some(q) if c == q => quote = None,
            None if c == b'"' || c == b'\'' => quote = Some(c),
            None if c == b'.'
                && bytes
                    .get(i + 1)
                    .is_some_and(|n| n.is_ascii_alphabetic() || *n == b'_' || *n == b'-') =>
            {
                let name = &selector[i + 1..];
                found.push(&name[..name.bytes().position(|b| !is_name_byte(b)).unwrap_or(name.len())]);
            }
            _ => {}
        }
    }
    found
}

const fn is_name_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'-' || b == b'_'
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(name: &str, css: &str) -> Sheet {
        let own = |found: BTreeSet<&str>| found.into_iter().map(String::from).collect();
        Sheet {
            name: name.into(),
            styled: own(styled(css)),
            base: own(base(css)),
        }
    }

    #[test]
    fn reads_selectors_not_values() {
        let css = "/* .note */ .a.b:hover>.c[title=\".d\"]{width:1.5rem;background:url(x.svg)} @media \
            (min-width:1px){.e{}} :is(.f,.g){}";
        assert_eq!(
            styled(css).into_iter().collect::<Vec<_>>(),
            ["a", "b", "c", "e", "f", "g"]
        );
        assert_eq!(
            base(".a, .b:hover, .c .d, :is(.e,.f), .g{}")
                .into_iter()
                .collect::<Vec<_>>(),
            ["a", "g"]
        );
    }

    #[test]
    fn finds_a_page_missing_its_sheet() {
        let sheets = Sheets(vec![sheet("art", ".tool-art{}"), sheet("plans", ".tier-art{}")]);
        let html = r#"<div class="tool-art tier-art"><span class="hook"></span></div>"#;
        assert_eq!(
            sheets.missing("/apps", html, &["plans"], ".tier-art{}"),
            ["/apps uses .tool-art, so it needs \"art\" in its styles",]
        );
        assert!(
            sheets
                .missing("/apps", html, &["art", "plans"], ".tool-art{}.tier-art{}")
                .is_empty()
        );
    }

    #[test]
    fn a_page_sheet_doesnt_replace_a_drawing_sheet() {
        // Like a model page sizing the drawn computers that device.css shapes.
        let sheets = Sheets(vec![
            sheet("device", ".device-mark{height:auto}"),
            sheet("local-model", ".device-mark{width:88px}"),
        ]);
        let html = r#"<img class="device-mark">"#;
        assert_eq!(
            sheets.missing("/local/models/x", html, &["local-model"], ".device-mark{width:88px}"),
            ["/local/models/x uses .device-mark, so it needs \"device\" in its styles",]
        );
    }
}
