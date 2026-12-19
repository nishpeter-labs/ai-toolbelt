//! The loader's modules in crates/site/boot/, joined into one script: each module after the modules it imports,
//! with its imports and the word `export` taken out.
//!
//! Joined modules share one scope, so the build refuses anything that sharing would break: a name declared in two
//! modules, an import of a name the other module doesn't export, a cycle, and any import but a named one from a
//! sibling module (`import { a } from './b.js'`, never a default, a rename or a namespace).
use crate::Result;
use oxc::{
    allocator::Allocator,
    ast::ast::{Declaration, ImportDeclarationSpecifier, Statement},
    parser::Parser,
    semantic::SemanticBuilder,
    span::{GetSpan, SourceType},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

/// One module, read: its text without imports or `export`, what it imports from where, and what it exports.
struct Module {
    text: String,
    imports: Vec<(String, Vec<String>)>,
    exports: BTreeSet<String>,
}

/// The modules reachable from `entry`, in `dir`, as one script.
pub fn bundle(dir: &Path, entry: &str) -> Result<String> {
    let mut joined = Joined::default();
    joined.add(dir, entry, &mut vec![])?;
    check(&joined.text)?;
    Ok(joined.text)
}

#[derive(Default)]
struct Joined {
    text: String,
    exports: BTreeMap<String, BTreeSet<String>>,
}

impl Joined {
    fn add(&mut self, dir: &Path, file: &str, path: &mut Vec<String>) -> Result<()> {
        if self.exports.contains_key(file) {
            return Ok(());
        }
        if path.iter().any(|f| f == file) {
            return Err(format!("crates/site/boot: {} imports itself in a circle", path.join(" → ")).into());
        }
        let module = read(file, &fs::read_to_string(dir.join(file))?)?;
        path.push(file.to_string());
        for (from, names) in &module.imports {
            self.add(dir, from, path)?;
            if let Some(name) = names.iter().find(|n| !self.exports[from].contains(*n)) {
                return Err(
                    format!("crates/site/boot/{file} imports {name} from {from}, which doesn't export it").into(),
                );
            }
        }
        path.pop();
        self.exports.insert(file.to_string(), module.exports);
        self.text += &module.text;
        Ok(())
    }
}

fn read(file: &str, source: &str) -> Result<Module> {
    let refuse = |what: &str| format!("crates/site/boot/{file}: {what}");
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::mjs()).parse();
    if let Some(e) = parsed.diagnostics.first() {
        return Err(refuse(&e.to_string()).into());
    }
    let (mut cuts, mut imports, mut exports) = (vec![], vec![], BTreeSet::new());
    for statement in &parsed.program.body {
        match statement {
            Statement::ImportDeclaration(d) => {
                let from = d.source.value.as_str();
                let Some(sibling) = from
                    .strip_prefix("./")
                    .filter(|f| Path::new(f).extension().is_some_and(|e| e == "js") && !f.contains('/'))
                else {
                    return Err(refuse(&format!("imports from {from}; only sibling modules (./name.js) join")).into());
                };
                let mut names = vec![];
                for s in d.specifiers.iter().flatten() {
                    match s {
                        ImportDeclarationSpecifier::ImportSpecifier(s) if s.imported.name() == s.local.name => {
                            names.push(s.local.name.to_string());
                        }
                        _ => return Err(refuse("imports a default, a namespace or a renamed name").into()),
                    }
                }
                imports.push((sibling.to_string(), names));
                cuts.push(d.span.start..d.span.end);
            }
            Statement::ExportDeclaration(d) => {
                match &d.declaration {
                    Declaration::VariableDeclaration(v) => exports.extend(
                        v.declarations
                            .iter()
                            .flat_map(|d| d.id.get_binding_identifiers())
                            .map(|id| id.name.to_string()),
                    ),
                    other => exports.extend(other.id().map(|id| id.name.to_string())),
                }
                cuts.push(d.span.start..d.declaration.span().start);
            }
            Statement::ExportNamedDeclaration(_) | Statement::ExportFromDeclaration(_) => {
                return Err(refuse("exports a list; write export on the declaration itself").into());
            }
            Statement::ExportDefaultDeclaration(_) | Statement::ExportAllDeclaration(_) => {
                return Err(refuse("has a default or re-export; export each declaration by name").into());
            }
            _ => {}
        }
    }
    let mut text = source.to_string();
    for cut in cuts.iter().rev() {
        text.replace_range(cut.start as usize..cut.end as usize, "");
    }
    Ok(Module {
        text: text + "\n",
        imports,
        exports,
    })
}

/// The joined script must still be valid, with no name declared twice.
fn check(script: &str) -> Result<()> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, script, SourceType::mjs()).parse();
    let semantic = SemanticBuilder::new()
        .with_check_syntax_error(true)
        .build(&parsed.program);
    match parsed.diagnostics.iter().chain(&semantic.diagnostics).next() {
        Some(e) => Err(format!("the joined loader: {e}").into()),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(files: &[(&str, &str)]) -> std::path::PathBuf {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("bundle-test-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        for (name, text) in files {
            fs::write(dir.join(name), text).unwrap();
        }
        dir
    }

    #[test]
    fn modules_join_after_what_they_import() {
        let dir = folder(&[
            (
                "main.js",
                "import { twice } from './math.js';\nimport './side.js';\nconsole.log(twice(2));\n",
            ),
            ("math.js", "export const twice = (n) => n * 2;\n"),
            (
                "side.js",
                "import { twice } from './math.js';\ndocument.title = twice(1);\n",
            ),
        ]);
        let out = bundle(&dir, "main.js").unwrap();
        assert!(!out.contains("import") && !out.contains("export"), "{out}");
        let (math, side, main) = (
            out.find("const twice").unwrap(),
            out.find("document").unwrap(),
            out.find("console").unwrap(),
        );
        assert!(math < side && side < main, "{out}");
    }

    #[test]
    fn what_would_break_one_scope_is_refused() {
        for (files, says) in [
            (
                &[("main.js", "import { a } from './b.js';\n"), ("b.js", "const a = 1;\n")][..],
                "doesn't export",
            ),
            (
                &[
                    ("main.js", "import a from './b.js';\n"),
                    ("b.js", "export const a = 1;\n"),
                ][..],
                "default",
            ),
            (
                &[
                    ("main.js", "import './b.js';\nconst a = 2;\n"),
                    ("b.js", "export const a = 1;\n"),
                ][..],
                "declared",
            ),
            (
                &[("main.js", "import './b.js';\n"), ("b.js", "import './main.js';\n")][..],
                "circle",
            ),
        ] {
            let error = bundle(&folder(files), "main.js").unwrap_err().to_string();
            assert!(error.contains(says), "{error}");
        }
    }
}
