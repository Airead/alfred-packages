pub mod arc;
pub mod chrome;
pub mod chromium;
pub mod safari;

use crate::bookmark::Bookmark;

pub trait BookmarkReader {
    fn read_bookmarks(&self) -> Vec<Bookmark>;
}
