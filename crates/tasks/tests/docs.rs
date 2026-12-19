//! The guides link to the code they explain. This fails when a linked file has moved, so they can't go stale quietly.
use std::{fs, path::Path};

#[test]
fn every_file_the_docs_link_to_exists() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for doc in [
        "README.md",
        "CONTRIBUTING.md",
        "DATA-LICENSE.md",
        "docs/ARCHITECTURE.md",
        "docs/MAINTAINING.md",
        "docs/RUST-GUIDE.md",
        "docs/starter/README.md",
    ] {
        let text = fs::read_to_string(root.join(doc)).unwrap();
        let folder = root.join(doc).parent().unwrap().to_path_buf();
        for link in text.split("](").skip(1).filter_map(|rest| rest.split(')').next()) {
            let file = link.split('#').next().unwrap_or_default();
            if !file.is_empty() && !file.starts_with("http") {
                assert!(folder.join(file).exists(), "{doc} links to {file}, which doesn't exist");
            }
        }
    }
}
