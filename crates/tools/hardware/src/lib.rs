//! The hardware list in the browser: it keeps what's chosen and redraws with the same code that wrote the page.
use site::hardware::{Shop, view};
use std::cell::RefCell;
use wasm_bindgen::prelude::wasm_bindgen;

thread_local! { static NOW: RefCell<Shop> = RefCell::new(Shop::read("")) }

#[wasm_bindgen]
pub fn open(_path: &str, query: &str, today: &str) -> String {
    site::set_today(today);
    NOW.with_borrow_mut(|s| {
        *s = Shop::read(query);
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
    NOW.with_borrow(Shop::address)
}
#[wasm_bindgen]
pub fn saved() -> Option<String> {
    None
}
