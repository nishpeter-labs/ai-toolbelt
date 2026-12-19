//! The cost calculator in the browser: it keeps the workload and redraws with the same code that wrote the page.
use site::cost::{Cost, view};
use std::cell::RefCell;
use wasm_bindgen::prelude::wasm_bindgen;

thread_local! { static NOW: RefCell<(Cost, bool)> = RefCell::new((Cost::read(""), false)) }

#[wasm_bindgen]
pub fn open(_path: &str, query: &str, today: &str) -> String {
    site::set_today(today);
    NOW.with_borrow_mut(|c| {
        *c = (Cost::read(query), false);
        view(&c.0).into_string()
    })
}
#[wasm_bindgen]
pub fn change(key: &str, value: &str) -> String {
    NOW.with_borrow_mut(|c| {
        c.1 = c.0.change(key, value);
        view(&c.0).into_string()
    })
}
#[wasm_bindgen]
pub fn address() -> String {
    NOW.with_borrow(|c| c.0.address())
}
/// The whole estimate, after a change worth remembering.
#[wasm_bindgen]
pub fn saved() -> Option<String> {
    NOW.with_borrow(|c| c.1.then(|| c.0.query(true)))
}
#[wasm_bindgen]
pub fn export(_kind: &str) -> String {
    NOW.with_borrow(|c| c.0.markdown())
}
