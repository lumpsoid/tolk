pub mod app;
pub mod entry;
pub mod history;
pub mod packs;
pub mod search;

#[flutter_rust_bridge::frb(init)]
pub fn init_app() {
    flutter_rust_bridge::setup_default_user_utils();
}
