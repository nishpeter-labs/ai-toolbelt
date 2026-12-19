//! Serves `dist/` on this computer, for trying the site. Once it's live, its host does this.
use std::{
    fs,
    io::{BufRead, BufReader, Result, Write},
    net::{TcpListener, TcpStream},
    thread,
};

const ADDRESS: &str = "127.0.0.1:4180";

pub fn serve() -> Result<()> {
    let listener = TcpListener::bind(ADDRESS)?;
    println!("Preview at http://{ADDRESS} (Ctrl+C to stop)");
    for stream in listener.incoming().flatten() {
        // Each connection gets its own thread, because browsers open some they don't use yet.
        thread::spawn(|| answer(stream));
    }
    Ok(())
}

fn answer(mut stream: TcpStream) -> Result<()> {
    let mut request = String::new();
    BufReader::new(&stream).read_line(&mut request)?;
    // "GET /dinner.js?x=1 HTTP/1.1" asks for dinner.js, and "/" for index.html.
    let path = request.split_whitespace().nth(1).unwrap_or("/");
    let name = match path.split('?').next().unwrap_or("/").trim_start_matches('/') {
        "" => "index.html",
        name => name,
    };
    let kind = match name.rsplit('.').next() {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript",
        Some("wasm") => "application/wasm",
        _ => "application/octet-stream",
    };
    let found = if name.contains("..") {
        None
    } else {
        fs::read(format!("dist/{name}")).ok()
    };
    let (status, body) = found.map_or(("404 Not Found", b"Not found".to_vec()), |body| ("200 OK", body));
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(&body)
}
