//! The Capability Map in the browser: it keeps the view and redraws with the same code that wrote the page.
use site::map::{MapView, view};
use std::cell::RefCell;
use wasm_bindgen::prelude::wasm_bindgen;

thread_local! { static NOW: RefCell<MapView> = RefCell::new(MapView::read("")) }

#[wasm_bindgen]
pub fn open(_path: &str, query: &str, today: &str) -> String {
    site::set_today(today);
    NOW.with_borrow_mut(|v| {
        *v = MapView::read(query);
        view(v).into_string()
    })
}
#[wasm_bindgen]
pub fn change(key: &str, value: &str) -> String {
    NOW.with_borrow_mut(|v| {
        v.change(key, value);
        view(v).into_string()
    })
}
#[wasm_bindgen]
pub fn address() -> String {
    NOW.with_borrow(MapView::address)
}
#[wasm_bindgen]
pub fn saved() -> Option<String> {
    None
}
