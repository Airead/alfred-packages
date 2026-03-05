fn main() {
    println!("cargo:rerun-if-env-changed=ALFRED_BOOKMARKS_VERSION");
    if let Ok(version) = std::env::var("ALFRED_BOOKMARKS_VERSION") {
        println!("cargo:rustc-env=CARGO_PKG_VERSION={}", version);
    }
}
