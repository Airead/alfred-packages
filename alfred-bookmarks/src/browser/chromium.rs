use crate::bookmark::{Bookmark, Browser};
use serde::Deserialize;
use std::fs;
use std::path::Path;

#[derive(Deserialize)]
struct ChromiumBookmarks {
    roots: ChromiumRoots,
}

#[derive(Deserialize)]
struct ChromiumRoots {
    bookmark_bar: Option<ChromiumNode>,
    other: Option<ChromiumNode>,
    synced: Option<ChromiumNode>,
}

#[derive(Deserialize)]
struct ChromiumNode {
    #[serde(default)]
    name: String,
    #[serde(rename = "type")]
    node_type: Option<String>,
    url: Option<String>,
    #[serde(default)]
    children: Vec<ChromiumNode>,
}

pub fn parse_chromium_bookmarks(
    path: &Path,
    browser: Browser,
    profile: Option<String>,
) -> Vec<Bookmark> {
    let content = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Warning: cannot read {}: {}", path.display(), e);
            return Vec::new();
        }
    };

    let data: ChromiumBookmarks = match serde_json::from_str(&content) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Warning: cannot parse {}: {}", path.display(), e);
            return Vec::new();
        }
    };

    let mut bookmarks = Vec::new();

    let root_folders = [
        ("Bookmark Bar", &data.roots.bookmark_bar),
        ("Other Bookmarks", &data.roots.other),
        ("Synced", &data.roots.synced),
    ];

    for (root_name, node) in &root_folders {
        if let Some(n) = node {
            collect_bookmarks(n, root_name, &browser, &profile, &mut bookmarks);
        }
    }

    bookmarks
}

fn collect_bookmarks(
    node: &ChromiumNode,
    folder_path: &str,
    browser: &Browser,
    profile: &Option<String>,
    result: &mut Vec<Bookmark>,
) {
    match node.node_type.as_deref() {
        Some("url") => {
            if let Some(url) = &node.url {
                if !url.is_empty() {
                    result.push(Bookmark {
                        name: node.name.clone(),
                        url: url.clone(),
                        folder_path: folder_path.to_string(),
                        browser: browser.clone(),
                        profile: profile.clone(),
                    });
                }
            }
        }
        Some("folder") | None => {
            for child in &node.children {
                let child_path = if node.name.is_empty() {
                    folder_path.to_string()
                } else {
                    format!("{} > {}", folder_path, node.name)
                };
                collect_bookmarks(child, &child_path, browser, profile, result);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn fixture_path(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join(name)
    }

    #[test]
    fn test_parse_chrome_bookmarks() {
        let path = fixture_path("chrome_bookmarks.json");
        let bookmarks = parse_chromium_bookmarks(&path, Browser::Chrome, Some("Default".to_string()));

        assert!(!bookmarks.is_empty());

        let github = bookmarks.iter().find(|b| b.name == "GitHub").unwrap();
        assert_eq!(github.url, "https://github.com");
        assert_eq!(github.browser, Browser::Chrome);
        assert_eq!(github.profile.as_deref(), Some("Default"));
        assert!(github.folder_path.contains("Bookmark Bar"));
    }

    #[test]
    fn test_parse_nested_folders() {
        let path = fixture_path("chrome_bookmarks.json");
        let bookmarks = parse_chromium_bookmarks(&path, Browser::Chrome, None);

        let nested = bookmarks.iter().find(|b| b.name == "Rust Book").unwrap();
        assert!(nested.folder_path.contains("Dev") || nested.folder_path.contains("Programming"));
    }

    #[test]
    fn test_parse_nonexistent_file() {
        let path = Path::new("/nonexistent/path/Bookmarks");
        let bookmarks = parse_chromium_bookmarks(path, Browser::Chrome, None);
        assert!(bookmarks.is_empty());
    }

    #[test]
    fn test_parse_arc_bookmarks() {
        let path = fixture_path("arc_bookmarks.json");
        let bookmarks = parse_chromium_bookmarks(&path, Browser::Arc, Some("Default".to_string()));

        assert!(!bookmarks.is_empty());
        assert!(bookmarks.iter().all(|b| b.browser == Browser::Arc));
    }
}
