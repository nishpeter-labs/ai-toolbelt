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
/// The page a leaderboard is read from.
pub fn board_source(key: &str) -> Option<&'static Source> {
    find(BOARD_SOURCES, key)
}
/// A page that backs up a plan's limits or the advice for a task.
pub fn plan_source(key: &str) -> Option<&'static Source> {
    find(PLAN_SOURCES, key)
}
/// A page cited by Local AI.
pub fn local_source(key: &str) -> Option<&'static LocalSource> {
    find(LOCAL_SOURCES, key)
}
/// The address of a page cited by Local AI, looked up while compiling: `const RATE: &str = local_url("boc-fx");`.
/// A tool that links to one page then carries that address, not the whole list.
pub const fn local_url(key: &str) -> &'static str {
    const fn same(a: &[u8], b: &[u8]) -> bool {
        let mut i = 0;
        while i < a.len() && i < b.len() && a[i] == b[i] {
            i += 1;
        }
        i == a.len() && i == b.len()
    }
    let mut i = 0;
    while i < LOCAL_SOURCES.len() {
        if same(LOCAL_SOURCES[i].0.as_bytes(), key.as_bytes()) {
            return LOCAL_SOURCES[i].1.url.0;
        }
        i += 1;
    }
    panic!("no Local AI source has this key")
}
/// Where a computer's price came from. A short list of its own, for the same reason.
pub fn offer_url(key: &str) -> Option<&'static str> {
    find(OFFER_URLS, key).copied()
}
/// The tool and model a task's advice suggests, from the pick it names.
pub fn tool_pick(job: &str) -> Option<&'static ToolPick> {
    find(TOOL_PICKS, job)
}
pub fn advice(job: &str) -> &'static Advice {
    find(ADVICE, job).unwrap_or(&ADVICE[0].1)
}
