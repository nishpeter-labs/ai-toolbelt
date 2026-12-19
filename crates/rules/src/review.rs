//! Facts on hold. Add one here when something published is in doubt: everything that relies on it stops
//! recommending it until the hold is removed. Keys look like `plan/chatgpt/Free`, `reports/perplexity/Free`
//! (a research quota), `guide/writing`, `rate/astra63`, `shortlist/coding`, `build/<id>`, `run/<id>`, or a
//! source key such as `OAI_PRICING`. The build refuses a key that names nothing.

/// What is in doubt, and the sentence visitors see.
pub const HOLDS: &[(&str, &str)] = &[];

#[cfg(test)]
use std::cell::RefCell;

#[cfg(test)]
thread_local! {
    /// Holds a test puts in place, as if they were in HOLDS.
    pub static TRYING: RefCell<Vec<(&'static str, &'static str)>> = const { RefCell::new(vec![]) };
}

/// Why something is on hold, if any of these keys is.
pub fn on_hold<'a>(keys: impl IntoIterator<Item = &'a str>) -> Option<&'static str> {
    #[cfg(test)]
    let trying = TRYING.with_borrow(Clone::clone);
    #[cfg(not(test))]
    let trying: [(&str, &str); 0] = [];
    if HOLDS.is_empty() && trying.is_empty() {
        return None;
    }
    keys.into_iter().find_map(|key| {
        HOLDS
            .iter()
            .chain(trying.iter())
            .find(|(k, _)| *k == key)
            .map(|(_, why)| *why)
    })
}

/// Why the fact this key names is on hold. The key is only written out when something is on hold, since
/// usually nothing is.
pub fn held(key: impl FnOnce() -> String) -> Option<&'static str> {
    #[cfg(test)]
    let none = HOLDS.is_empty() && TRYING.with_borrow(Vec::is_empty);
    #[cfg(not(test))]
    let none = HOLDS.is_empty();
    if none { None } else { on_hold([key().as_str()]) }
}

/// Runs `f` with these facts on hold.
#[cfg(test)]
pub fn holding<T>(holds: &[(&'static str, &'static str)], f: impl FnOnce() -> T) -> T {
    TRYING.with_borrow_mut(|t| t.extend_from_slice(holds));
    let out = f();
    TRYING.with_borrow_mut(Vec::clear);
    out
}
