//! Local against cloud cost in the browser: it keeps the inputs and redraws with the same code that wrote the page.
use site::local_cost::{Bill, view};
use std::cell::RefCell;
use wasm_bindgen::prelude::wasm_bindgen;

thread_local! { static NOW: RefCell<Bill> = RefCell::new(Bill::read("")) }

#[wasm_bindgen]
pub fn open(_path: &str, query: &str, today: &str) -> String {
    site::set_today(today);
    NOW.with_borrow_mut(|b| {
        *b = Bill::read(query);
        view(b).into_string()
    })
}
#[wasm_bindgen]
pub fn change(key: &str, value: &str) -> String {
    NOW.with_borrow_mut(|b| {
        b.change(key, value);
        view(b).into_string()
    })
}
#[wasm_bindgen]
pub fn address() -> String {
    NOW.with_borrow(Bill::address)
}
#[wasm_bindgen]
pub fn saved() -> Option<String> {
    None
}
