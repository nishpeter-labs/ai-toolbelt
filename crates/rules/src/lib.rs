//! How the site picks, prices and compares: plain functions over the facts, with no web code.
/// Joins pieces of text into one, without the weight of `format!`.
#[macro_export]
macro_rules! say {
    ($($part:expr),+ $(,)?) => {{
        let mut text = ::std::string::String::new();
        $(text.push_str(::std::convert::AsRef::<str>::as_ref(&$part));)+
        text
    }};
}

/// Puts a short list in order, keeping equals as they were. The standard sort is built for long lists and
/// adds several kilobytes for each kind of list it sorts.
pub fn order<T>(list: &mut [T], mut before: impl FnMut(&T, &T) -> bool) {
    for i in 1..list.len() {
        let mut at = i;
        while at > 0 && before(&list[at], &list[at - 1]) {
            list.swap(at, at - 1);
            at -= 1;
        }
    }
}

pub mod apps;
pub mod builders;
pub mod cost;
pub mod fresh;
pub mod local;
pub mod models;
pub mod picks;
pub mod prices;
pub mod review;
pub mod words;

use std::sync::OnceLock;
static TODAY: OnceLock<&'static str> = OnceLock::new();
/// The day prices are worked out for: today, or the data's own date if a clock runs behind it. The build sets it
/// from its clock and the browser from its own, so a dated price change shows on its day.
pub fn today() -> &'static str {
    let updated = facts::DATES.updated.0;
    TODAY.get().copied().filter(|d| *d > updated).unwrap_or(updated)
}
/// Set once, before anything is drawn. An answer already worked out isn't redone.
pub fn set_today(day: &str) {
    if day.len() == 10 {
        let _ = TODAY.set(String::from(day).leak());
    }
}

/// Sorts a short list by a comparison, keeping equals in order. In the browser it costs a few hundred bytes,
/// where the standard sort costs about two kilobytes for each kind of list.
pub fn sort<T>(list: &mut [T], mut by: impl FnMut(&T, &T) -> std::cmp::Ordering) {
    order(list, |a, b| by(a, b).is_lt());
}
