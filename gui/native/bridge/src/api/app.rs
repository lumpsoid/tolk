/// The app's version, as the bridge crate was built.
#[flutter_rust_bridge::frb(sync)]
pub fn app_version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

#[cfg(test)]
mod tests {
    use super::app_version;

    #[test]
    fn the_version_is_the_crate_version() {
        assert_eq!(app_version(), "0.1.0");
    }
}
