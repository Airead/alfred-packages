use crate::bookmark::{Bookmark, Browser};
use crate::browser::{BookmarkReader, ReadResult};
use std::path::{Path, PathBuf};

pub struct SafariReader {
    bookmark_path: PathBuf,
}

impl SafariReader {
    pub fn new() -> Self {
        let path = dirs::home_dir()
            .map(|h| h.join("Library/Safari/Bookmarks.plist"))
            .unwrap_or_default();
        Self {
            bookmark_path: path,
        }
    }

}

impl BookmarkReader for SafariReader {
    fn read_bookmarks(&self) -> ReadResult {
        parse_safari_bookmarks(&self.bookmark_path)
    }
}

pub fn parse_safari_bookmarks(path: &Path) -> ReadResult {
    let value = match plist::Value::from_file(path) {
        Ok(v) => v,
        Err(e) => {
            let warning = if e.to_string().contains("Operation not permitted")
                || e.to_string().contains("Permission denied")
            {
                "Safari: Full Disk Access required. Run `alfred-bookmarks grant` or press Enter to open Settings".to_string()
            } else if path.exists() {
                format!("Cannot read Safari bookmarks: {}", e)
            } else {
                return ReadResult {
                    bookmarks: Vec::new(),
                    warnings: Vec::new(),
                };
            };
            return ReadResult {
                bookmarks: Vec::new(),
                warnings: vec![warning],
            };
        }
    };

    let Some(dict) = value.as_dictionary() else {
        return ReadResult {
            bookmarks: Vec::new(),
            warnings: Vec::new(),
        };
    };

    let Some(children) = dict.get("Children").and_then(|v| v.as_array()) else {
        return ReadResult {
            bookmarks: Vec::new(),
            warnings: Vec::new(),
        };
    };

    let mut bookmarks = Vec::new();
    for child in children {
        collect_safari_bookmarks(child, "", &mut bookmarks);
    }
    ReadResult {
        bookmarks,
        warnings: Vec::new(),
    }
}

fn collect_safari_bookmarks(
    value: &plist::Value,
    folder_path: &str,
    result: &mut Vec<Bookmark>,
) {
    let Some(dict) = value.as_dictionary() else {
        return;
    };

    let web_bookmark_type = dict
        .get("WebBookmarkType")
        .and_then(|v| v.as_string())
        .unwrap_or("");

    match web_bookmark_type {
        "WebBookmarkTypeList" => {
            let title = dict
                .get("Title")
                .and_then(|v| v.as_string())
                .unwrap_or("");

            let current_path = if folder_path.is_empty() {
                title.to_string()
            } else if title.is_empty() {
                folder_path.to_string()
            } else {
                format!("{} > {}", folder_path, title)
            };

            if let Some(children) = dict.get("Children").and_then(|v| v.as_array()) {
                for child in children {
                    collect_safari_bookmarks(child, &current_path, result);
                }
            }
        }
        "WebBookmarkTypeLeaf" => {
            let url = dict
                .get("URLString")
                .and_then(|v| v.as_string())
                .unwrap_or("");

            if url.is_empty() {
                return;
            }

            let name = dict
                .get("URIDictionary")
                .and_then(|v| v.as_dictionary())
                .and_then(|d| d.get("title"))
                .and_then(|v| v.as_string())
                .unwrap_or(url);

            result.push(Bookmark {
                name: name.to_string(),
                url: url.to_string(),
                folder_path: folder_path.to_string(),
                browser: Browser::Safari,
                profile: None,
            });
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
    fn test_parse_safari_bookmarks() {
        let path = fixture_path("safari_bookmarks.plist");
        let result = parse_safari_bookmarks(&path);

        assert!(result.warnings.is_empty());
        assert!(!result.bookmarks.is_empty());
        assert!(result.bookmarks.iter().all(|b| b.browser == Browser::Safari));

        let apple = result.bookmarks.iter().find(|b| b.name == "Apple").unwrap();
        assert_eq!(apple.url, "https://www.apple.com");
    }

    #[test]
    fn test_parse_nonexistent_safari() {
        let path = Path::new("/nonexistent/Bookmarks.plist");
        let result = parse_safari_bookmarks(path);
        assert!(result.bookmarks.is_empty());
        assert!(result.warnings.is_empty());
    }
}
