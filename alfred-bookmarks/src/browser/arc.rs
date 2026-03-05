use crate::bookmark::Browser;
use crate::browser::chromium::parse_chromium_bookmarks;
use crate::browser::{BookmarkReader, ReadResult};
use std::path::PathBuf;

pub struct ArcReader {
    bookmark_paths: Vec<(PathBuf, Option<String>)>,
}

impl ArcReader {
    pub fn new() -> Self {
        Self {
            bookmark_paths: discover_arc_profiles(),
        }
    }

}

impl BookmarkReader for ArcReader {
    fn read_bookmarks(&self) -> ReadResult {
        let mut all = Vec::new();
        for (path, profile) in &self.bookmark_paths {
            all.extend(parse_chromium_bookmarks(path, Browser::Arc, profile.clone()));
        }
        ReadResult {
            bookmarks: all,
            warnings: Vec::new(),
        }
    }
}

fn discover_arc_profiles() -> Vec<(PathBuf, Option<String>)> {
    let Some(home) = dirs::home_dir() else {
        return Vec::new();
    };

    let base = home.join("Library/Application Support/Arc/User Data");
    crate::browser::chrome::discover_profiles(&base)
}
