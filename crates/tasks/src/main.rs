//! The jobs around the site, run with `cargo run -q -p tasks -- <job>`. npm names the everyday ones.
//!
//! - `serve`: the built site at <http://127.0.0.1:4174>, as Vercel serves it (`npm run preview`)
//! - `budget`: fails if any page is over its size limit (`npm run budget`)
//! - `fresh [--online]`: what needs re-reading; with `--online`, scores compared with Artificial Analysis
//!   (`npm run fresh`)
//! - `icons`: rewrites crates/site/src/icon.rs and logo.rs from lucide-static and art/logos.json (`npm run icons`)
//! - `art`: redraws the five computers in art/ (`npm run art`)
//! - `lines`: fails if a line of Rust is over 120 characters (part of `npm run lint`)
mod art;
mod budget;
mod fresh;
mod icons;
mod lines;
mod serve;

use std::{
    env,
    path::{Path, PathBuf},
    process::ExitCode,
};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

/// The repository's root folder.
fn root() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    root.canonicalize().unwrap_or(root)
}

/// The built site: dist/, or the folder DIST names.
fn dist() -> PathBuf {
    root().join(env::var("DIST").unwrap_or_else(|_| "dist".into()))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let done = match args.first().map(String::as_str) {
        Some("serve") => serve::run(),
        Some("budget") => budget::run(),
        Some("fresh") => {
            fresh::run(args.iter().any(|a| a == "--online"));
            Ok(())
        }
        Some("icons") => icons::run(),
        Some("art") => art::run(),
        Some("lines") => lines::run(),
        _ => Err("usage: cargo run -q -p tasks -- serve | budget | fresh [--online] | icons | art | lines".into()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}
