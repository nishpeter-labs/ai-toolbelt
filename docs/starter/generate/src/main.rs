//! Writes the finished site to `dist/`: the tool compiled for the browser, the loader and the page. With `preview`
//! after the command, it then serves the site on this computer.
mod preview;

use std::{env, error::Error, fs, process::Command};

fn main() -> Result<(), Box<dyn Error>> {
    let built = Command::new("cargo")
        .args(["build", "--quiet", "--profile", "browser"])
        .args(["--target", "wasm32-unknown-unknown", "-p", "dinner"])
        .status()?;
    if !built.success() {
        return Err("the tool didn't compile".into());
    }
    fs::create_dir_all("dist")?;
    wasm_bindgen_cli_support::Bindgen::new()
        .input_path("target/wasm32-unknown-unknown/browser/dinner.wasm")
        .web(true)?
        .typescript(false)
        .generate("dist")?;
    fs::write("dist/loader.js", include_str!("loader.js"))?;
    fs::write("dist/index.html", site::page())?;
    println!("Site written to dist/");
    if env::args().any(|a| a == "preview") {
        preview::serve()?;
    }
    Ok(())
}
