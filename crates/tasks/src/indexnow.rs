//! Tells search engines that share `IndexNow` (Bing, Yandex, Naver, Seznam and others) which pages the site has, so
//! they read them again soon after a release instead of whenever they next pass by. The key is the one in public/,
//! which the site serves at its root to show that the request comes from the site's owner.

use crate::{Result, dist, root};
use std::{fs, process::Command};

const SITE: &str = "aitoolbelt.site";
const ENDPOINT: &str = "https://api.indexnow.org/indexnow";

pub fn run() -> Result {
    let key = key()?;
    let sitemap = fs::read_to_string(dist().join("sitemap.xml"))?;
    let urls = locations(&sitemap);
    if urls.is_empty() {
        return Err("the site map lists no pages: build the site first".into());
    }
    let body = serde_json::json!({
        "host": SITE,
        "key": key,
        "keyLocation": format!("https://{SITE}/{key}.txt"),
        "urlList": urls,
    });
    let out = Command::new("curl")
        .args(["--silent", "--show-error", "--max-time", "30", "--output", "/dev/null"])
        .args(["--write-out", "%{http_code}", "--request", "POST"])
        .args([
            "--header",
            "Content-Type: application/json; charset=utf-8",
            "--data-binary",
            "@-",
            ENDPOINT,
        ])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .and_then(|mut c| {
            use std::io::Write;
            c.stdin
                .take()
                .expect("curl's input")
                .write_all(body.to_string().as_bytes())?;
            c.wait_with_output()
        })?;
    let code = String::from_utf8_lossy(&out.stdout).into_owned();
    match code.as_str() {
        "200" | "202" => {
            println!("IndexNow took {} pages ({code}).", urls.len());
            Ok(())
        }
        _ => Err(format!(
            "IndexNow answered {code}: 400 is a malformed request, 403 a key it can't find, 422 pages \
            off the site, 429 too many requests"
        )
        .into()),
    }
}

/// The key: the one file in public/ whose name is 32 hex digits and whose text is that name.
fn key() -> Result<String> {
    let mut keys = fs::read_dir(root().join("public"))?
        .filter_map(|e| {
            e.ok()?
                .file_name()
                .into_string()
                .ok()?
                .strip_suffix(".txt")
                .map(String::from)
        })
        .filter(|k| k.len() == 32 && k.bytes().all(|b| b.is_ascii_hexdigit()));
    let (Some(k), None) = (keys.next(), keys.next()) else {
        return Err("public/ needs exactly one IndexNow key file, named <32 hex digits>.txt".into());
    };
    if fs::read_to_string(root().join("public").join(format!("{k}.txt")))?.trim() != k {
        return Err(format!("public/{k}.txt must hold its own name").into());
    }
    Ok(k)
}

/// Every address the site map lists.
fn locations(sitemap: &str) -> Vec<&str> {
    sitemap
        .split("<loc>")
        .skip(1)
        .filter_map(|s| s.split("</loc>").next())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_site_map_gives_every_address() {
        let map = "<urlset><url><loc>https://aitoolbelt.site/</loc></url><url><loc>https://aitoolbelt.site/make</loc>\
            </url></urlset>";
        assert_eq!(
            locations(map),
            ["https://aitoolbelt.site/", "https://aitoolbelt.site/make"]
        );
    }

    #[test]
    fn the_key_file_is_in_place() {
        let k = key().unwrap();
        assert_eq!(k.len(), 32);
    }
}
