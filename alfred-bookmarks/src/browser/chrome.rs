use crate::bookmark::Browser;
use crate::browser::chromium::parse_chromium_bookmarks;
use crate::browser::{BookmarkReader, ReadResult};
use std::collections::HashSet;
use std::path::PathBuf;

pub struct ChromeReader {
    bookmark_paths: Vec<(PathBuf, Option<String>)>,
}

impl ChromeReader {
    pub fn new() -> Self {
        Self {
            bookmark_paths: discover_chrome_profiles(),
        }
    }

}

impl BookmarkReader for ChromeReader {
    fn read_bookmarks(&self) -> ReadResult {
        let mut all = Vec::new();
        let mut seen = HashSet::new();
        for (path, profile) in &self.bookmark_paths {
            for bm in parse_chromium_bookmarks(path, Browser::Chrome, profile.clone()) {
                let key = (bm.url.clone(), bm.profile.clone());
                if seen.insert(key) {
                    all.push(bm);
                }
            }
        }
        ReadResult {
            bookmarks: all,
            warnings: Vec::new(),
        }
    }
}

fn discover_chrome_profiles() -> Vec<(PathBuf, Option<String>)> {
    let Some(home) = dirs::home_dir() else {
        return Vec::new();
    };

    let base = home.join("Library/Application Support/Google/Chrome");
    discover_profiles(&base)
}

pub fn discover_profiles(base: &std::path::Path) -> Vec<(PathBuf, Option<String>)> {
    let mut results = Vec::new();

    // Read both Bookmarks and AccountBookmarks files.
    // Chrome stores account-synced bookmarks in AccountBookmarks,
    // while local-only bookmarks are in Bookmarks.
    for filename in &["Bookmarks", "AccountBookmarks"] {
        let pattern = format!("{}/*/{}",  base.display(), filename);
        if let Ok(paths) = glob::glob(&pattern) {
            for entry in paths.flatten() {
                let profile_name = entry
                    .parent()
                    .and_then(|p| p.file_name())
                    .and_then(|n| n.to_str())
                    .map(|s| s.to_string());
                results.push((entry, profile_name));
            }
        }
    }

    // Deduplicate bookmarks with the same URL within the same profile
    // will be handled downstream since both files may contain overlapping entries.
    results
}
