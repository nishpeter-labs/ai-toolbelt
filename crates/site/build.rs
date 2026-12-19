//! Names each computer drawing in art/ by a fingerprint of its contents, so pages and tools point at a copy that
//! browsers keep for a year. crates/generate copies the drawings to these addresses and stops if any disagree.
use sha2::{Digest, Sha256};
use std::{env, fmt::Write, fs, path::Path};

fn main() {
    let art = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../art");
    println!("cargo::rerun-if-changed={}", art.display());
    let mut names: Vec<String> = fs::read_dir(&art)
        .expect("art/ is readable")
        .flatten()
        .filter_map(|f| Some(f.file_name().to_str()?.strip_suffix(".svg")?.to_string()))
        .collect();
    names.sort();
    let mut code = String::from(
        "/// A computer drawing from art/ by name, such as \"laptop\", at its fingerprinted address. Empty for a name\n\
         /// with no drawing.\npub fn drawing(name: &str) -> &'static str {\n    match name {\n",
    );
    for name in &names {
        let body = fs::read(art.join(format!("{name}.svg"))).expect("a drawing is readable");
        let print: String = Sha256::digest(&body)
            .iter()
            .take(5)
            .map(|b| format!("{b:02x}"))
            .collect();
        writeln!(code, "        {name:?} => \"/assets/{name}-{print}.svg\",").expect("writing to a String");
    }
    code += "        _ => \"\",\n    }\n}\n";
    let out = Path::new(&env::var("OUT_DIR").expect("Cargo sets OUT_DIR")).join("drawings.rs");
    fs::write(out, code).expect("OUT_DIR is writable");
}
