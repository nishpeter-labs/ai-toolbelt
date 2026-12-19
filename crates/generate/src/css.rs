//! The stylesheets in styles/, as each page gets them: written into the page, minified, the shared ones first.
use crate::{Result, files::Out, minify, pages};
use site::frame::Page;
use std::{collections::HashMap, fs, path::Path};

/// The stylesheets every page loads, before its own. Fonts first, since the others name them.
pub const SHARED: &[&str] = &["fonts", "atelier", "popover"];

pub struct Css {
    /// Every sheet in styles/, minified, by name.
    sheets: HashMap<String, String>,
    /// What every page loads, with the fonts' fingerprinted addresses filled in.
    pub shared: String,
    /// The fonts to fetch first: the Latin subsets almost every page draws with.
    pub preload: Vec<String>,
}

impl Css {
    /// Reads styles/ and fingerprints the fonts that fonts.css names into dist/assets. Every sheet can use the
    /// named widths in media.css, which are written out in place.
    pub fn read(root: &Path, out: &Out) -> Result<Self> {
        let media = fs::read_to_string(root.join("styles/media.css"))?;
        let mut sheets = HashMap::new();
        for entry in fs::read_dir(root.join("styles"))? {
            let path = entry?.path();
            if let (Some(name), Some("css")) = (path.file_stem(), path.extension().and_then(|e| e.to_str())) {
                let name = name.to_string_lossy().into_owned();
                if name == "media" {
                    continue;
                }
                // The names go last, so a mistake's line number is still the sheet's own.
                let source = fs::read_to_string(&path)? + "\n" + &media;
                sheets.insert(name.clone(), minify::css(&format!("styles/{name}.css"), &source)?);
            }
        }
        let (fonts, preload) = fonts(root, out, &sheets["fonts"])?;
        let shared = fonts + &SHARED[1..].iter().map(|s| sheets[*s].as_str()).collect::<String>();
        Ok(Self {
            sheets,
            shared,
            preload,
        })
    }

    /// The styles a page adds to the shared ones: its own sheets, then anything written for it alone.
    pub fn page(&self, p: &Page) -> Result<String> {
        let mut css = String::new();
        for name in p.styles {
            css += self
                .sheets
                .get(*name)
                .ok_or_else(|| format!("{}: styles/{name}.css doesn't exist", p.path))?;
        }
        Ok(css + &pages::own_css(p))
    }
}

/// fonts.css with each font replaced by its fingerprinted copy in dist/assets: `url(./…)` is one of the small copies in
/// styles/, and `url(@…)` a full one from npm. Every page starts fetching the two small text fonts at once.
fn fonts(root: &Path, out: &Out, css: &str) -> Result<(String, Vec<String>)> {
    let (mut css, mut preload) = (css.to_string(), vec![]);
    while let Some(at) = css.find("url(@").or_else(|| css.find("url(.")) {
        let end = at + css[at..].find(')').ok_or("styles/fonts.css: a url( is never closed")?;
        let from = css[at + 4..end].to_string();
        let name = Path::new(&from)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let small = from.starts_with('.');
        let folder = root.join(if small { "styles" } else { "node_modules" });
        let to = out.asset(&name, "woff2", fs::read(folder.join(&from))?)?;
        if small && !name.ends_with("dagger") {
            preload.push(to.clone());
        }
        css.replace_range(at + 4..end, &to);
    }
    Ok((css, preload))
}
