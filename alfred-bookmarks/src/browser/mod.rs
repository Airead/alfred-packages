pub mod arc;
pub mod chrome;
pub mod chromium;
pub mod safari;

use crate::bookmark::Bookmark;

pub struct ReadResult {
    pub bookmarks: Vec<Bookmark>,
    pub warnings: Vec<String>,
}

pub trait BookmarkReader {
    fn read_bookmarks(&self) -> ReadResult;
}
