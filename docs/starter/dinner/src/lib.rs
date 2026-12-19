//! The page's tool in the browser: it keeps the visitor's choices and redraws with the code that wrote the page.
use site::{Dinner, view};
use std::cell::RefCell;
use wasm_bindgen::prelude::wasm_bindgen;

thread_local! { static NOW: RefCell<Dinner> = RefCell::new(Dinner::read("")) }

/// Starts from the address the page was opened with.
#[wasm_bindgen]
pub fn open(query: &str) -> String {
    NOW.with_borrow_mut(|dinner| {
        *dinner = Dinner::read(query);
        view(dinner).into_string()
    })
}

/// Makes one change, and returns the new HTML.
#[wasm_bindgen]
pub fn change(key: &str) -> String {
    NOW.with_borrow_mut(|dinner| {
        dinner.change(key);
        view(dinner).into_string()
    })
}

#[wasm_bindgen]
pub fn address() -> String {
    NOW.with_borrow(Dinner::address)
}
