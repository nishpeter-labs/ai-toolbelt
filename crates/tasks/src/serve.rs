//! The built site, served as Vercel serves it with this repo's vercel.json: clean addresses (/models is
//! models.html), no trailing slashes, the same redirects and response headers (security policy included),
//! Brotli for text, and 404.html with a real 404. The browser tests run against it.
use crate::Result;
use serde_json::Value;
use std::{
    collections::HashMap,
    fs,
    io::{self, BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    thread,
    time::SystemTime,
};

/// What vercel.json says, read once.
struct Rules {
    /// Path redirects: (from, to, permanent). Host-based ones (old domains) never apply to localhost.
    redirects: Vec<(String, String, bool)>,
    /// Response headers for every path a source matches, in the file's order.
    headers: Vec<(String, Vec<(String, String)>)>,
}

/// Compressed bodies, kept until their file changes.
type Cache = Mutex<HashMap<PathBuf, (SystemTime, Arc<Vec<u8>>)>>;

pub fn run() -> Result {
    let port: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(4174);
    let rules = Arc::new(Rules::read(&crate::root().join("vercel.json"))?);
    let (dist, cache) = (Arc::new(crate::dist()), Arc::new(Cache::default()));
    let listener = TcpListener::bind(("127.0.0.1", port)).map_err(|e| format!("can't listen on port {port}: {e}"))?;
    println!("AI Toolbelt production preview: http://127.0.0.1:{port}");
    for stream in listener.incoming().flatten() {
        let (dist, rules, cache) = (dist.clone(), rules.clone(), cache.clone());
        thread::spawn(move || {
            // A browser that hangs up early is no concern of the server's.
            let _ = answer(stream, &dist, &rules, &cache);
        });
    }
    Ok(())
}

impl Rules {
    fn read(file: &Path) -> Result<Self> {
        let vercel: Value = serde_json::from_str(&fs::read_to_string(file)?)?;
        let text = |v: &Value, key: &str| v[key].as_str().unwrap_or_default().to_string();
        let list = |key: &str| vercel[key].as_array().cloned().unwrap_or_default();
        let redirects = list("redirects")
            .iter()
            .filter(|r| r.get("has").is_none())
            .map(|r| {
                (
                    text(r, "source"),
                    text(r, "destination"),
                    r["permanent"].as_bool().unwrap_or(false),
                )
            })
            .collect();
        let headers = list("headers")
            .iter()
            .map(|rule| {
                let pairs = rule["headers"].as_array().into_iter().flatten();
                (
                    text(rule, "source"),
                    pairs.map(|h| (text(h, "key"), text(h, "value"))).collect(),
                )
            })
            .collect();
        Ok(Self { redirects, headers })
    }

    /// The headers for a path: later rules replace a header an earlier one set, as on Vercel.
    fn headers_for(&self, path: &str) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = vec![];
        for (source, headers) in self.headers.iter().filter(|(source, _)| matches(source, path)) {
            let _ = source;
            for (key, value) in headers {
                out.retain(|(k, _)| !k.eq_ignore_ascii_case(key));
                // Plain http on localhost: don't ask the browser to upgrade requests to https.
                out.push((key.clone(), value.replace("; upgrade-insecure-requests", "")));
            }
        }
        out
    }
}

fn answer(mut stream: TcpStream, dist: &Path, rules: &Rules, cache: &Cache) -> io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let mut parts = line.split_whitespace();
    let (method, target) = (
        parts.next().unwrap_or("GET").to_string(),
        parts.next().unwrap_or("/").to_string(),
    );
    let mut brotli_ok = false;
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header)? == 0 || header.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':')
            && name.eq_ignore_ascii_case("accept-encoding")
        {
            brotli_ok = value.split(',').any(|e| e.trim().starts_with("br"));
        }
    }
    let (raw_path, search) = target
        .split_once('?')
        .map_or((target.as_str(), String::new()), |(p, q)| (p, format!("?{q}")));
    let p = decode(raw_path);
    let go = |stream: &mut TcpStream, status, to: String| send(stream, status, &[("Location".into(), to)], b"", false);

    if let Some((to, permanent)) = rules
        .redirects
        .iter()
        .find_map(|(from, to, permanent)| Some((redirected(from, to, &p)?, permanent)))
    {
        return go(&mut stream, if *permanent { 308 } else { 307 }, format!("{to}{search}"));
    }
    if p.len() > 1 && p.ends_with('/') {
        return go(&mut stream, 308, format!("{}{search}", p.trim_end_matches('/')));
    }
    if let Some(page) = p.strip_suffix(".html") {
        let page = page.strip_suffix("index").unwrap_or(page);
        return go(
            &mut stream,
            308,
            format!("{}{search}", if page.is_empty() { "/" } else { page }),
        );
    }

    let inside = !p.split('/').any(|s| s == "..");
    let mut file = if p == "/" {
        dist.join("index.html")
    } else {
        dist.join(p.trim_start_matches('/'))
    };
    if p != "/" && Path::new(&p).extension().is_none() {
        file.set_extension("html");
    }
    let (status, file) = if inside && file.is_file() {
        (200, file)
    } else {
        (404, dist.join("404.html"))
    };
    let ext = file
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_string();
    let mut headers = rules.headers_for(&p);
    if !headers.iter().any(|(key, _)| key == "Content-Type") {
        headers.push(("Content-Type".into(), kind(&ext).into()));
    }
    // Vercel counts a file's age from when it was published, so a page is past its minute before it reaches anyone.
    headers.push(("Age".into(), "86400".into()));
    // Text is compressed as Vercel does, so sizes and speeds measured here are realistic. Some files come packed.
    let packed = headers.iter().any(|(key, _)| key == "Content-Encoding");
    let body = if brotli_ok && !packed && ext != "woff2" && ext != "png" {
        headers.push(("Content-Encoding".into(), "br".into()));
        headers.push(("Vary".into(), "Accept-Encoding".into()));
        compressed(&file, cache)?
    } else {
        Arc::new(fs::read(&file)?)
    };
    send(&mut stream, status, &headers, &body, method == "HEAD")
}

/// The file at Brotli quality 9, kept until the file changes.
fn compressed(file: &Path, cache: &Cache) -> io::Result<Arc<Vec<u8>>> {
    let changed = fs::metadata(file)?.modified()?;
    let mut cache = cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((at, body)) = cache.get(file)
        && *at == changed
    {
        return Ok(body.clone());
    }
    let mut out = vec![];
    let params = brotli::enc::BrotliEncoderParams {
        quality: 9,
        ..Default::default()
    };
    brotli::BrotliCompress(&mut fs::read(file)?.as_slice(), &mut out, &params)?;
    let out = Arc::new(out);
    cache.insert(file.to_path_buf(), (changed, out.clone()));
    Ok(out)
}

fn send(
    stream: &mut TcpStream,
    status: u16,
    headers: &[(String, String)],
    body: &[u8],
    head_only: bool,
) -> io::Result<()> {
    let reason = match status {
        200 => "OK",
        307 => "Temporary Redirect",
        308 => "Permanent Redirect",
        _ => "Not Found",
    };
    let mut out = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    for (key, value) in headers {
        out += &format!("{key}: {value}\r\n");
    }
    out += "\r\n";
    stream.write_all(out.as_bytes())?;
    if !head_only {
        stream.write_all(body)?;
    }
    stream.flush()
}

fn kind(ext: &str) -> &'static str {
    match ext {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "woff2" => "font/woff2",
        "wasm" => "application/wasm",
        "json" => "application/json",
        "xml" => "application/xml",
        "txt" => "text/plain; charset=utf-8",
        "webmanifest" => "application/manifest+json",
        _ => "application/octet-stream",
    }
}

/// "%20" and the like, as the browser sent them.
fn decode(s: &str) -> String {
    let (bytes, mut out, mut i) = (s.as_bytes(), vec![], 0);
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(b) = s.get(i + 1..i + 3).and_then(|hex| u8::from_str_radix(hex, 16).ok())
        {
            out.push(b);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Where a redirect sends a path. A last part written ":name" stands for any one part, and carries over.
fn redirected(from: &str, to: &str, path: &str) -> Option<String> {
    let Some((folder, name)) = from.rsplit_once("/:") else {
        return (from == path).then(|| to.to_string());
    };
    let part = path.strip_prefix(folder)?.strip_prefix('/')?;
    (!part.is_empty() && !part.contains('/')).then(|| to.replace(&format!(":{name}"), part))
}

/// Whether a vercel.json `source` matches the whole path. The sources here are text with groups: `(.*)` for
/// anything, `(a|b|c)` for one of several, and a dot for any character, as in a regular expression.
fn matches(source: &str, path: &str) -> bool {
    fn group_end(p: &[u8]) -> usize {
        let mut depth = 0;
        for (i, c) in p.iter().enumerate() {
            match c {
                b'(' => depth += 1,
                b')' if depth == 1 => return i,
                b')' => depth -= 1,
                _ => {}
            }
        }
        p.len()
    }
    fn alternatives(inner: &[u8]) -> Vec<&[u8]> {
        let (mut out, mut depth, mut start) = (vec![], 0, 0);
        for (i, c) in inner.iter().enumerate() {
            match c {
                b'(' => depth += 1,
                b')' => depth -= 1,
                b'|' if depth == 0 => {
                    out.push(&inner[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
        }
        out.push(&inner[start..]);
        out
    }
    fn go(p: &[u8], s: &[u8]) -> bool {
        match p.first() {
            None => s.is_empty(),
            Some(b'(') => {
                let end = group_end(p);
                let (inner, rest) = (&p[1..end], &p[(end + 1).min(p.len())..]);
                alternatives(inner).into_iter().any(|alt| go(&[alt, rest].concat(), s))
            }
            Some(b'.') if p.get(1) == Some(&b'*') => (0..=s.len()).any(|k| go(&p[2..], &s[k..])),
            Some(b'\\') if p.len() > 1 => s.first() == Some(&p[1]) && go(&p[2..], &s[1..]),
            Some(b'.') => !s.is_empty() && go(&p[1..], &s[1..]),
            Some(c) => s.first() == Some(c) && go(&p[1..], &s[1..]),
        }
    }
    go(source.as_bytes(), path.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::{decode, matches, redirected};

    #[test]
    fn sources_match_like_vercel() {
        assert!(matches("/(.*)", "/models/gpt-6-luna") && matches("/(.*)", "/"));
        assert!(matches("/assets/(.*)", "/assets/boot-1a2b.js") && !matches("/assets/(.*)", "/models"));
        assert!(matches("/(og.png|og-local.png|favicon.svg)", "/og-local.png"));
        assert!(!matches("/(og.png|favicon.svg)", "/og.png.map"));
        assert!(matches("/revision.json", "/revision.json") && !matches("/revision.json", "/revision.jsonx"));
    }

    #[test]
    fn a_moved_folder_keeps_its_pages() {
        let to = |path| redirected("/guide/:job", "/best/:job", path);
        assert_eq!(to("/guide/coding").as_deref(), Some("/best/coding"));
        assert_eq!((to("/guide"), to("/guide/a/b"), to("/guides/a")), (None, None, None));
        assert_eq!(redirected("/map", "/pro", "/map").as_deref(), Some("/pro"));
    }

    #[test]
    fn addresses_read_as_sent() {
        assert_eq!(decode("/local/models/a%20b"), "/local/models/a b");
        assert_eq!(decode("/100%"), "/100%");
    }
}
