//! The interactive parts: Rust compiled for the browser, each on its own so a page downloads only the one it uses.
use crate::{Result, files::Out, minify};
use std::{
    collections::HashMap,
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

/// Each tool's crate, in crates/tools/.
const TOOLS: &[&str] = &[
    "find",
    "local",
    "openmodels",
    "hardware",
    "setup",
    "localcost",
    "models",
    "compare",
    "cost",
    "map",
];

/// Where each tool's JavaScript glue and compiled code went, by tool.
pub type Built = HashMap<&'static str, (String, String)>;

/// Compiles every tool for the browser, shrinks it and writes it to dist/assets.
pub fn build(root: &Path, out: &Out) -> Result<Built> {
    let mut cargo = Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    cargo.current_dir(root).args([
        "build",
        "--quiet",
        "--profile",
        "browser",
        "--target",
        "wasm32-unknown-unknown",
    ]);
    for t in TOOLS {
        cargo.args(["-p", t]);
    }
    if !cargo.status()?.success() {
        return Err("the interactive parts didn't compile".into());
    }
    let target = env::var("CARGO_TARGET_DIR").map_or_else(|_| root.join("target"), PathBuf::from);
    let (from, work) = (target.join("wasm32-unknown-unknown/browser"), target.join("tools"));
    let mut built = HashMap::new();
    for &t in TOOLS {
        wasm_bindgen_cli_support::Bindgen::new()
            .input_path(from.join(format!("{t}.wasm")))
            .web(true)?
            .typescript(false)
            .generate(&work)
            .map_err(|e| e.to_string())?;
        let wasm = shrink(
            root,
            &work.join(format!("{t}_bg.wasm")),
            &work.join(format!("{t}.small.wasm")),
        )?;
        let glue = minify::js(&format!("{t}.js"), &fs::read_to_string(work.join(format!("{t}.js")))?)?;
        built.insert(t, (out.asset(t, "js", glue)?, out.asset(t, "wasm", wasm)?));
    }
    Ok(built)
}

/// The compiled code made as small as it goes, by Binaryen's wasm-opt from npm. Without it, as compiled.
fn shrink(root: &Path, raw: &Path, small: &Path) -> Result<Vec<u8>> {
    let done = Command::new(root.join("node_modules/.bin/wasm-opt"))
        .args(["-Oz", "--all-features", "--strip-debug", "--strip-producers"])
        .arg(raw)
        .arg("-o")
        .arg(small)
        .status()
        .is_ok_and(|s| s.success());
    if !done {
        println!(
            "note: {} isn't shrunk, because wasm-opt isn't installed (npm ci)",
            raw.display()
        );
    }
    Ok(fs::read(if done { small } else { raw })?)
}
