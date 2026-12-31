//! Size limits: what each page makes the browser download before it can be used. For every built page it
//! adds up the gzipped HTML (styles included), any linked stylesheet and the code the page loads up front (the
//! loader, plus its tool's glue and compiled code, all as packed by the build), and fails when any page is over.
//! Raise a limit only on purpose, in the same change that needs it.
use crate::Result;
use flate2::{Compression, write::GzEncoder};
use std::{collections::HashMap, fs, io::Write, path::Path};

/// Kilobytes as sent: today's sizes plus a little headroom. If a page can't fit, take something off the page
/// before raising its limit. /benchmarks and /sources carry their own data, and /cost and /models a row for every
/// model, so they get their own limits.
mod limit {
    /// Ready-made markup with its styles written in.
    pub fn html(route: &str) -> f64 {
        match route {
            "/" => 34.0,
            "/cost" | "/models" => 36.0,
            "/apps" => 37.0,
            "/benchmarks" => 101.0,
            "/sources" => 54.0,
            _ => 33.0,
        }
    }
    /// The loader, plus a page's tool: its glue and compiled code.
    pub fn code(route: &str) -> f64 {
        match route {
            "/" | "/benchmarks" | "/sources" => 11.0,
            "/cost" => 74.0,
            "/models" => 72.0,
            r if r == "/local" || r.starts_with("/local/") => 78.0,
            _ => 71.0,
        }
    }
    /// Stylesheets linked rather than written in.
    pub const CSS: f64 = 5.0;
    /// The small copies of the two fonts, which every page loads (scripts/fonts.py).
    pub const FONTS: f64 = 45.0;
}

struct Row {
    route: String,
    html: f64,
    css: f64,
    code: f64,
}

pub fn run() -> Result {
    let dist = crate::dist();
    let mut sizes: HashMap<String, f64> = HashMap::new();
    let mut size_of = |file: &str| -> Result<f64> {
        if let Some(kb) = sizes.get(file) {
            return Ok(*kb);
        }
        // The build packs code itself, so the file is already the size that's sent.
        let kb = fs::metadata(dist.join(file))?.len() as f64 / 1024.0;
        sizes.insert(file.to_string(), kb);
        Ok(kb)
    };
    let mut pages = vec![];
    html_files(&dist, "", &mut pages)?;
    pages.sort();
    let (mut rows, mut over) = (vec![], vec![]);
    for file in pages {
        let route = if file == "/index.html" {
            "/".to_string()
        } else {
            file.trim_end_matches(".html").to_string()
        };
        let html = fs::read(dist.join(&file[1..]))?;
        let text = String::from_utf8_lossy(&html);
        let mut code = 0.0;
        for asset in loaded_code(&text) {
            code += size_of(asset)?;
        }
        let mut css = 0.0;
        for sheet in links(&text, "<link rel=\"stylesheet\"", "href=\"/") {
            css += size_of(sheet)?;
        }
        let row = Row {
            html: gzipped(&html)?,
            css,
            code,
            route,
        };
        let (h, c) = (limit::html(&row.route), limit::code(&row.route));
        if row.html > h {
            over.push(format!("{}: HTML {:.1} KB > {h} KB", row.route, row.html));
        }
        if row.css > limit::CSS {
            over.push(format!("{}: CSS {:.1} KB > {} KB", row.route, row.css, limit::CSS));
        }
        if row.code > c {
            over.push(format!("{}: JS {:.1} KB > {c} KB", row.route, row.code));
        }
        rows.push(row);
    }

    // The fonts every page loads.
    let mut fonts = 0.0;
    for f in fs::read_dir(dist.join("assets"))?.flatten() {
        let name = f.file_name().to_string_lossy().into_owned();
        if !name.contains("-latin-") && has_extension(&name, "woff2") {
            fonts += f.metadata()?.len() as f64 / 1024.0;
        }
    }
    if fonts > limit::FONTS {
        over.push(format!("fonts: {fonts:.1} KB > {} KB", limit::FONTS));
    }

    report(&rows, fonts);
    if over.is_empty() {
        println!("Budgets: all pages within limits.");
        Ok(())
    } else {
        Err(format!("\nOver budget:\n  - {}", over.join("\n  - ")).into())
    }
}

/// The code a page loads before it can be used: the loader, its tool's glue and the tool itself.
fn loaded_code(html: &str) -> Vec<&str> {
    let mut found = links(html, "<script type=\"module\"", "src=\"/");
    found.extend(links(html, "<link rel=\"modulepreload\"", "href=\"/"));
    found.extend(
        links(html, "<link rel=\"preload\"", "href=\"/")
            .into_iter()
            .filter(|f| has_extension(f, "wasm")),
    );
    found.sort_unstable();
    found.dedup();
    found
}

/// The address in each tag that starts with `tag`, read from its `attr` ("href=\"/"), without the leading slash.
fn links<'a>(html: &'a str, tag: &str, attr: &str) -> Vec<&'a str> {
    html.match_indices(tag)
        .filter_map(|(at, _)| {
            let rest = &html[at..at + html[at..].find('>')?];
            let start = rest.find(attr)? + attr.len();
            Some(&rest[start..start + rest[start..].find('"')?])
        })
        .collect()
}

fn html_files(dir: &Path, base: &str, out: &mut Vec<String>) -> Result {
    for entry in fs::read_dir(dir)?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type()?.is_dir() {
            if name != "assets" {
                html_files(&entry.path(), &format!("{base}/{name}"), out)?;
            }
        } else if has_extension(&name, "html") && name != "404.html" {
            out.push(format!("{base}/{name}"));
        }
    }
    Ok(())
}

fn has_extension(name: &str, ext: &str) -> bool {
    Path::new(name).extension().is_some_and(|e| e.eq_ignore_ascii_case(ext))
}

/// Kilobytes after gzip at its strongest.
fn gzipped(body: &[u8]) -> Result<f64> {
    let mut gz = GzEncoder::new(vec![], Compression::best());
    gz.write_all(body)?;
    Ok(gz.finish()?.len() as f64 / 1024.0)
}

fn report(rows: &[Row], fonts: f64) {
    let line = |label: &str, r: &Row| println!("{label:<34}{:>6.1}  {:>6.1}  {:>6.1}", r.html, r.css, r.code);
    println!("{:<34}{:<8}{:<8}JS", "Largest per page (KB as sent)", "HTML", "CSS");
    let worst = |by: fn(&Row) -> f64| rows.iter().max_by(|a, b| by(a).total_cmp(&by(b)));
    if let Some(r) = worst(|r| r.html) {
        line(&format!("HTML: {}", r.route), r);
    }
    if let Some(r) = worst(|r| r.code) {
        line(&format!("JS: {}", r.route), r);
    }
    if let Some(home) = rows.iter().find(|r| r.route == "/") {
        line("Home: /", home);
    }
    println!("Fonts: {fonts:.1} KB · pages checked: {}", rows.len());
}

#[cfg(test)]
mod tests {
    use super::{limit, loaded_code};

    #[test]
    fn reads_the_code_a_page_loads() {
        let html = [
            r#"<script type="module" src="/assets/boot-1.js"></script>"#,
            r#"<link rel="modulepreload" href="/assets/find-2.js">"#,
            r#"<link rel="preload" href="/assets/find-3.wasm" as="fetch">"#,
            r#"<link rel="preload" href="/assets/inter-4.woff2" as="font">"#,
        ]
        .concat();
        assert_eq!(
            loaded_code(&html),
            ["assets/boot-1.js", "assets/find-2.js", "assets/find-3.wasm"]
        );
    }

    #[test]
    fn local_ai_pages_have_their_own_code_limit() {
        assert!((limit::code("/local/models/x") - 78.0).abs() < f64::EPSILON);
        assert!((limit::code("/localish") - 71.0).abs() < f64::EPSILON);
    }
}
