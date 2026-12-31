//! Every page, as functions that return HTML. The generator calls them to write the site. A tool's
//! functions also run in the browser, so a page and its redraw can't disagree.
// A template takes the markup it wraps by value, as maud's own html! does.
#![allow(clippy::needless_pass_by_value)]
pub mod agent_guide;
pub mod agents;
pub mod app;
pub mod best;
pub mod bits;
pub mod board;
pub mod builders;
pub mod coding;
pub mod directory;
pub mod find;
pub mod frame;
pub mod home;
pub mod icon;
pub mod info;
pub mod local;
pub mod local_page;
pub mod logo;
pub mod make;
pub mod model;
pub mod plans;
pub mod sources;
pub mod tools_page;
pub mod value_map;
/// The day to work prices out for. The browser passes its own date.
pub fn set_today(day: &str) {
    rules::set_today(day);
}
pub mod benchmarks;
pub mod compare;
pub mod cost;
pub mod hardware;
pub mod hardware_detail;
pub mod local_answers;
pub mod local_cost;
pub mod local_kit;
pub mod local_list;
pub mod local_model;
pub mod map;
pub mod marks;
pub mod setup;
