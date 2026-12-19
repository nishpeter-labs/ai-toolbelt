//! Every line of Rust within 120 characters, as rustfmt.toml sets. rustfmt can't break page templates (html!),
//! json! blocks or long strings, so this checks what it can't reach. icon.rs and logo.rs are written by
//! `npm run icons` and hold drawing data, so they're left out.
use crate::Result;
use std::{fs, path::Path};

const WIDTH: usize = 120;
const GENERATED: [&str; 2] = ["icon.rs", "logo.rs"];

pub fn run() -> Result {
    let (root, mut long) = (crate::root(), vec![]);
    check(&root, &root.join("crates"), &mut long)?;
    if long.is_empty() {
        println!("Every line of Rust is within {WIDTH} characters.");
        Ok(())
    } else {
        Err(format!("Lines over {WIDTH} characters:\n  {}", long.join("\n  ")).into())
    }
}

fn check(root: &Path, dir: &Path, long: &mut Vec<String>) -> Result {
    for entry in fs::read_dir(dir)?.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if name != "target" {
                check(root, &path, long)?;
            }
        } else if path.extension().is_some_and(|e| e == "rs") && !GENERATED.contains(&name.as_str()) {
            for (n, line) in fs::read_to_string(&path)?.lines().enumerate() {
                let width = line.chars().count();
                if width > WIDTH {
                    let shown = path.strip_prefix(root).unwrap_or(&path);
                    long.push(format!("{}:{}: {width} characters", shown.display(), n + 1));
                }
            }
        }
    }
    Ok(())
}
