//! The API model table in the browser: it keeps what's chosen and redraws with the same code that wrote the page.
use site::directory::{Dir, view};
use std::cell::RefCell;
use wasm_bindgen::prelude::wasm_bindgen;

thread_local! { static DIR: RefCell<Dir> = RefCell::new(Dir::read("")) }

#[wasm_bindgen]
pub fn open(_path: &str, query: &str, today: &str) -> String {
    site::set_today(today);
    DIR.with_borrow_mut(|d| {
        *d = Dir::read(query);
        view(d).into_string()
    })
}
#[wasm_bindgen]
pub fn change(key: &str, value: &str) -> String {
    DIR.with_borrow_mut(|d| {
        d.change(key, value);
        view(d).into_string()
    })
}
#[wasm_bindgen]
pub fn address() -> String {
    DIR.with_borrow(Dir::address)
}
#[wasm_bindgen]
pub fn saved() -> Option<String> {
    None
}
/// The visible rows as Markdown or CSV, or their ids for a JSON download.
#[wasm_bindgen]
pub fn export(kind: &str) -> String {
    DIR.with_borrow(|d| d.export(kind))
}
