//! Everything in `data/`, compiled in. A wrong field, a missing file or an unknown source stops the build
//! and names the file (see `build.rs`).
pub use shapes::*;
// Written by build.rs from data/: numbers stay as the JSON has them, and every shape is used by name.
#[allow(clippy::unreadable_literal, clippy::wildcard_imports)]
mod compiled {
    use super::*;
    include!(concat!(env!("OUT_DIR"), "/facts.rs"));
}
pub use compiled::*;

// The build's checks, so `cargo test` runs their own tests too. Only the build calls the checks themselves.
#[cfg(test)]
#[allow(dead_code)]
#[path = "../checks.rs"]
mod checks;

/// The entry with this key, from a list sorted by key.
pub fn find<T>(list: &'static [(&'static str, T)], key: &str) -> Option<&'static T> {
    list.binary_search_by(|(k, _)| (*k).cmp(key)).ok().map(|i| &list[i].1)
}
/// A page cited by an app, an API model or a coding tool.
pub fn source(key: &str) -> Option<&'static Source> {
    find(SOURCES, key)
}
/// A page that backs up a plan's limits or the advice for a task.
pub fn plan_source(key: &str) -> Option<&'static Source> {
    find(PLAN_SOURCES, key)
}
/// A page cited by Local AI.
pub fn local_source(key: &str) -> Option<&'static LocalSource> {
    find(LOCAL_SOURCES, key)
}
pub fn advice(job: &str) -> &'static Advice {
    find(ADVICE, job).unwrap_or(&ADVICE[0].1)
}
