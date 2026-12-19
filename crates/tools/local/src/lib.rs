//! The Local AI checker in the browser: it keeps what's chosen and redraws the page with the same code that wrote it.
use site::local::{Local, view};
use std::cell::RefCell;
use wasm_bindgen::prelude::wasm_bindgen;

thread_local! { static LOCAL: RefCell<(Local, bool)> = RefCell::new((Local::read(""), false)) }

/// Starts from an address.
#[wasm_bindgen]
pub fn open(_path: &str, query: &str, today: &str) -> String {
    site::set_today(today);
    LOCAL.with_borrow_mut(|l| {
        *l = (Local::read(query), false);
        view(&l.0).into_string()
    })
}
/// One change from the visitor.
#[wasm_bindgen]
pub fn change(key: &str, value: &str) -> String {
    LOCAL.with_borrow_mut(|l| {
        l.1 = l.0.change(key, value);
        view(&l.0).into_string()
    })
}
#[wasm_bindgen]
pub fn address() -> String {
    LOCAL.with_borrow(|l| l.0.address())
}
/// The computer to remember, when the last change was worth remembering.
#[wasm_bindgen]
pub fn saved() -> Option<String> {
    LOCAL.with_borrow(|l| if l.1 { l.0.saved() } else { None })
}
/// The parts of a model's page that follow the visitor's computer.
#[wasm_bindgen]
pub fn parts(path: &str, query: &str, _from: bool) -> String {
    let id = path.strip_prefix("/local/models/").unwrap_or("");
    let shared = query.contains("pc=") && !query.contains("from=saved");
    facts::FITS.iter().find(|m| m.id == *id).map_or(String::new(), |m| {
        site::local_model::parts(m, &Local::read(query), shared).into_string()
    })
}
