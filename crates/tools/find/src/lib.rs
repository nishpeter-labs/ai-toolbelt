//! The app finder in the browser: it keeps what's chosen and redraws the page with the same code that wrote it.
use site::find::{Find, view};
use std::cell::RefCell;
use wasm_bindgen::prelude::wasm_bindgen;

thread_local! { static FIND: RefCell<(Find, bool)> = RefCell::new((Find::read("/find", ""), false)) }

/// Starts from an address.
#[wasm_bindgen]
pub fn open(path: &str, query: &str, today: &str) -> String {
    site::set_today(today);
    FIND.with_borrow_mut(|f| {
        *f = (Find::read(path, query), false);
        view(&f.0).into_string()
    })
}
/// One change from the visitor.
#[wasm_bindgen]
pub fn change(key: &str, value: &str) -> String {
    FIND.with_borrow_mut(|f| {
        f.1 = f.0.change(key, value);
        view(&f.0).into_string()
    })
}
#[wasm_bindgen]
pub fn address() -> String {
    FIND.with_borrow(|f| f.0.address())
}
/// The settings to remember, when the last change was worth remembering.
#[wasm_bindgen]
pub fn saved() -> Option<String> {
    FIND.with_borrow(|f| f.1.then(|| f.0.query(true)))
}
/// The parts of an app's page that follow the visitor's choices.
#[wasm_bindgen]
pub fn parts(path: &str, query: &str, from_finder: bool) -> String {
    let id = path.strip_prefix("/apps/").unwrap_or("");
    facts::PLANS.iter().find(|a| a.id == *id).map_or(String::new(), |a| {
        site::app::parts(a, &Find::read("/apps", query), from_finder).into_string()
    })
}
