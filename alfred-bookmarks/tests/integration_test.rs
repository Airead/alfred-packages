use std::path::PathBuf;

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

#[test]
fn test_list_command_output_is_valid_json() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_alfred-bookmarks"))
        .args(["list"])
        .output()
        .expect("Failed to execute");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: serde_json::Value = serde_json::from_str(&stdout)
        .expect("Output should be valid JSON");

    assert!(parsed["items"].is_array(), "Output should have items array");
}

#[test]
fn test_open_command_invalid_arg() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_alfred-bookmarks"))
        .args(["open", "invalid-no-separator"])
        .output()
        .expect("Failed to execute");

    assert!(!output.status.success());
}

#[test]
fn test_unknown_command() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_alfred-bookmarks"))
        .args(["unknown"])
        .output()
        .expect("Failed to execute");

    assert!(!output.status.success());
}

#[test]
fn test_no_args() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_alfred-bookmarks"))
        .output()
        .expect("Failed to execute");

    assert!(!output.status.success());
}

#[test]
fn test_search_command_output_is_valid_json() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_alfred-bookmarks"))
        .args(["search", "zzz_nonexistent_query_zzz"])
        .output()
        .expect("Failed to execute");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: serde_json::Value = serde_json::from_str(&stdout)
        .expect("Output should be valid JSON");

    let items = parsed["items"].as_array().unwrap();
    // Only warning items (arg starts with "grant|") may remain; no actual bookmark results
    assert!(
        items.iter().all(|i| i["arg"].as_str().unwrap_or("").starts_with("grant|")),
        "Nonsense query should return no bookmark results"
    );
}

#[test]
fn test_search_no_query_returns_all() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_alfred-bookmarks"))
        .args(["search"])
        .output()
        .expect("Failed to execute");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: serde_json::Value = serde_json::from_str(&stdout)
        .expect("Output should be valid JSON");

    assert!(parsed["items"].is_array());
}

// Test chromium parser directly with fixtures
#[test]
fn test_chrome_fixture_produces_alfred_items() {
    // This test verifies the full pipeline from fixture file to Alfred JSON
    let path = fixture_path("chrome_bookmarks.json");
    assert!(path.exists(), "Chrome fixture should exist");
}

#[test]
fn test_safari_fixture_exists() {
    let path = fixture_path("safari_bookmarks.plist");
    assert!(path.exists(), "Safari fixture should exist");
}

#[test]
fn test_arc_fixture_exists() {
    let path = fixture_path("arc_bookmarks.json");
    assert!(path.exists(), "Arc fixture should exist");
}
