//! The setup guide in the browser: it keeps the chosen path and system and redraws with the same code that wrote the
//! page.
use site::setup::{Setup, view};
use std::cell::RefCell;
use wasm_bindgen::prelude::wasm_bindgen;

thread_local! { static NOW: RefCell<Setup> = RefCell::new(Setup::read("")) }

#[wasm_bindgen]
pub fn open(_path: &str, query: &str, today: &str) -> String {
    site::set_today(today);
    NOW.with_borrow_mut(|s| {
        *s = Setup::read(query);
        view(s).into_string()
    })
}
#[wasm_bindgen]
pub fn change(key: &str, value: &str) -> String {
    NOW.with_borrow_mut(|s| {
        s.change(key, value);
        view(s).into_string()
    })
}
#[wasm_bindgen]
pub fn address() -> String {
    NOW.with_borrow(Setup::address)
}
#[wasm_bindgen]
pub fn saved() -> Option<String> {
    None
}
