//! Writes the site to `dist/`: every page as a finished file, with its styles and interactive parts beside it.
//!
//! The steps, in order: compile the browser tools, read the stylesheets, copy the drawings, write every page, check
//! the finished site, then write the files beside the pages (site map, llms.txt, open data) and the site's
//! fingerprint. Any problem stops the build before anything is published.
mod bundle;
mod checks;
mod css;
mod feeds;
mod files;
mod meta;
mod minify;
mod pages;
mod search;
mod styles;
mod tools;

use css::{Css, SHARED};
use facts::Day;
use files::{Out, fingerprint, sha256};
use site::frame::{Assets, Page, THEME, document};
use std::{env, error::Error, fs, path::Path, time::Instant};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() -> Result<()> {
    let started = Instant::now();
    rules::set_today(&env::var("TODAY").unwrap_or_else(|_| Day::today().iso()));
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize()?;
    let out = Out::fresh(root.join(env::var("DIST").unwrap_or_else(|_| "dist".into())), &root)?;

    let tools = tools::build(&root, &out)?;
    let compiled = started.elapsed();
    let css = Css::read(&root, &out)?;
    write_drawings(&root, &out)?;
    let shared = Shared {
        script: out.asset("boot", "js", loader(&root)?)?,
        search: out.asset("search", "json", search::index(rules::today()))?,
    };

    let pages = pages::all();
    let mut problems = write_pages(&root, &out, &pages, &css, &tools, &shared)?;
    problems.extend(checks::site(&root, &pages));
    if !problems.is_empty() {
        for p in &problems {
            eprintln!("error: {p}");
        }
        return Err(format!("{} problems stop the build", problems.len()).into());
    }
    write_beside(&root, &out, &pages)?;
    theme_is_allowed(&root)?;
    println!(
        "{} pages in {:.1}s ({:.1}s compiling the interactive parts)",
        pages.len(),
        started.elapsed().as_secs_f32(),
        compiled.as_secs_f32()
    );
    Ok(())
}

/// The computer drawings, at the fingerprinted addresses the site crate worked out for them (crates/site/build.rs).
fn write_drawings(root: &Path, out: &Out) -> Result<()> {
    for entry in fs::read_dir(root.join("art"))? {
        let path = entry?.path();
        let Some(name) = path
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|_| path.extension().is_some_and(|e| e == "svg"))
        else {
            continue;
        };
        let written = out.asset(name, "svg", fs::read(&path)?)?;
        let named = site::local_kit::drawing(name);
        if written != named {
            return Err(
                format!("art/{name}.svg is at {written}, but pages point at {named}: rebuild the site crate").into(),
            );
        }
    }
    Ok(())
}

/// The loader every page runs, from its modules in crates/site/boot/: joined, then minified.
fn loader(root: &Path) -> Result<String> {
    minify::js(
        "crates/site/boot",
        &bundle::bundle(&root.join("crates/site/boot"), "main.js")?,
    )
}

/// Files every page names: the loader and the search index.
struct Shared {
    script: String,
    search: String,
}

/// Writes each page as a finished file. Returns what's wrong with any page's styles.
fn write_pages(
    root: &Path,
    out: &Out,
    pages: &[Page],
    css: &Css,
    tools: &tools::Built,
    shared: &Shared,
) -> Result<Vec<String>> {
    let sheets = styles::Sheets::read(&root.join("styles"))?;
    let mut problems = vec![];
    for p in pages {
        let assets = Assets {
            style: css.shared.clone(),
            page_styles: css.page(p)?,
            script: shared.script.clone(),
            tool: p.tool.map(|t| tools[t].clone()),
            fonts: css.preload.clone(),
            revision: String::new(),
            search: shared.search.clone(),
            head: meta::head(p),
        };
        let html = document(p, &assets);
        let loads: Vec<&str> = SHARED.iter().chain(p.styles).copied().collect();
        problems.extend(sheets.missing(&p.path, &html, &loads, &(assets.style + &assets.page_styles)));
        problems.extend(checks::repeated_id(&p.path, &html));
        problems.extend(checks::missing_asset(&p.path, &html, |a| out.has(a)));
        out.write(&pages::file(p), html)?;
    }
    Ok(problems)
}

/// The files beside the pages, and a fingerprint of everything, so an open page can tell the site has changed.
fn write_beside(root: &Path, out: &Out, pages: &[Page]) -> Result<()> {
    let mut beside: Vec<(String, String)> = vec![
        ("sitemap.xml".into(), feeds::sitemap(pages)),
        ("robots.txt".into(), feeds::robots()),
        ("feed.xml".into(), feeds::atom()),
        ("feed.json".into(), feeds::json_feed()),
        ("llms.txt".into(), feeds::llms(pages)),
        ("llms-full.txt".into(), feeds::llms_full()),
    ];
    beside.extend(feeds::data(root));
    for (file, body) in &beside {
        out.write(file, body)?;
    }
    let contents: String = beside.iter().map(|(_, body)| body.as_str()).collect();
    let paths: String = pages.iter().map(|p| p.path.as_str()).collect();
    let revision = fingerprint(contents.as_bytes()) + &fingerprint(paths.as_bytes())[..6];
    out.write("revision.json", format!("{{\"revision\":\"{revision}\"}}"))
}

/// The security policy names the one inline script by its fingerprint. If they drift apart, the theme would stop
/// working, so the build stops instead.
fn theme_is_allowed(root: &Path) -> Result<()> {
    let allowed = format!("'sha256-{}'", sha256(THEME.as_bytes()));
    if fs::read_to_string(root.join("vercel.json"))?.contains(&allowed) {
        Ok(())
    } else {
        Err(format!("vercel.json must allow {allowed} in script-src, or the theme script won't run").into())
    }
}
