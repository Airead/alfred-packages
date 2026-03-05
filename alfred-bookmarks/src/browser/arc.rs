use crate::bookmark::{Bookmark, Browser};
use crate::browser::chromium::parse_chromium_bookmarks;
use crate::browser::BookmarkReader;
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
    fn read_bookmarks(&self) -> Vec<Bookmark> {
        let mut all = Vec::new();
        for (path, profile) in &self.bookmark_paths {
            let bookmarks = parse_chromium_bookmarks(path, Browser::Arc, profile.clone());
            all.extend(bookmarks);
        }
        all
    }
}

fn discover_arc_profiles() -> Vec<(PathBuf, Option<String>)> {
    let Some(home) = dirs::home_dir() else {
        return Vec::new();
    };

    let base = home.join("Library/Application Support/Arc/User Data");
    crate::browser::chrome::discover_profiles(&base)
}
