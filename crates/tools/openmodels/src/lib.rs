//! The list of open models in the browser: it keeps what's chosen and redraws with the same code that wrote the page.
use site::local_list::{List, view};
use std::cell::RefCell;
use wasm_bindgen::prelude::wasm_bindgen;

thread_local! { static NOW: RefCell<List> = RefCell::new(List::read("")) }

#[wasm_bindgen]
pub fn open(_path: &str, query: &str, today: &str) -> String {
    site::set_today(today);
    NOW.with_borrow_mut(|l| {
        *l = List::read(query);
        view(l).into_string()
    })
}
#[wasm_bindgen]
pub fn change(key: &str, value: &str) -> String {
    NOW.with_borrow_mut(|l| {
        l.change(key, value);
        view(l).into_string()
    })
}
#[wasm_bindgen]
pub fn address() -> String {
    NOW.with_borrow(List::address)
}
#[wasm_bindgen]
pub fn saved() -> Option<String> {
    None
}
#[wasm_bindgen]
pub fn export(_kind: &str) -> String {
    NOW.with_borrow(List::csv)
}
