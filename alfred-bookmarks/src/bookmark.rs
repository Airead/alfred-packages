use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, PartialEq)]
pub enum Browser {
    Chrome,
    Safari,
    Arc,
}

impl Browser {
    pub fn app_name(&self) -> &str {
        match self {
            Browser::Chrome => "Google Chrome",
            Browser::Safari => "Safari",
            Browser::Arc => "Arc",
        }
    }

    pub fn id(&self) -> &str {
        match self {
            Browser::Chrome => "chrome",
            Browser::Safari => "safari",
            Browser::Arc => "arc",
        }
    }

    pub fn icon_file(&self) -> &str {
        match self {
            Browser::Chrome => "chrome.png",
            Browser::Safari => "safari.png",
            Browser::Arc => "arc.png",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Bookmark {
    pub name: String,
    pub url: String,
    pub folder_path: String,
    pub browser: Browser,
    pub profile: Option<String>,
}

impl Bookmark {
    pub fn uid(&self) -> String {
        let mut hasher = DefaultHasher::new();
        self.url.hash(&mut hasher);
        let hash = hasher.finish();
        match &self.profile {
            Some(p) => format!("{}:{}:{:x}", self.browser.id(), p, hash),
            None => format!("{}::{:x}", self.browser.id(), hash),
        }
    }

    pub fn matches(&self, query: &str) -> bool {
        let query = query.to_lowercase();
        let haystack = format!(
            "{} {} {}",
            self.name,
            self.url_domain(),
            self.folder_path
        )
        .to_lowercase();

        query.split_whitespace().all(|term| haystack.contains(term))
    }

    pub fn url_domain(&self) -> &str {
        self.url
            .strip_prefix("https://")
            .or_else(|| self.url.strip_prefix("http://"))
            .unwrap_or(&self.url)
            .split('/')
            .next()
            .unwrap_or(&self.url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_browser_properties() {
        assert_eq!(Browser::Chrome.app_name(), "Google Chrome");
        assert_eq!(Browser::Chrome.id(), "chrome");
        assert_eq!(Browser::Chrome.icon_file(), "chrome.png");

        assert_eq!(Browser::Safari.app_name(), "Safari");
        assert_eq!(Browser::Arc.app_name(), "Arc");
    }

    #[test]
    fn test_bookmark_uid() {
        let bm = Bookmark {
            name: "Test".to_string(),
            url: "https://example.com".to_string(),
            folder_path: "Bar".to_string(),
            browser: Browser::Chrome,
            profile: Some("Default".to_string()),
        };
        let uid = bm.uid();
        assert!(uid.starts_with("chrome:Default:"));

        let bm_no_profile = Bookmark {
            profile: None,
            ..bm.clone()
        };
        let uid2 = bm_no_profile.uid();
        assert!(uid2.starts_with("chrome::"));
    }

    #[test]
    fn test_matches() {
        let bm = Bookmark {
            name: "Rust Book".to_string(),
            url: "https://doc.rust-lang.org/book/".to_string(),
            folder_path: "Bookmark Bar > Programming".to_string(),
            browser: Browser::Chrome,
            profile: None,
        };

        assert!(bm.matches("rust"));
        assert!(bm.matches("RUST"));
        assert!(bm.matches("rust book"));
        assert!(bm.matches("rust programming"));
        assert!(bm.matches("rust-lang"));
        assert!(!bm.matches("python"));
        assert!(!bm.matches("rust python"));
        // Empty query matches everything
        assert!(bm.matches(""));
    }

    #[test]
    fn test_url_domain() {
        let bm = Bookmark {
            name: "Test".to_string(),
            url: "https://www.example.com/path".to_string(),
            folder_path: "".to_string(),
            browser: Browser::Chrome,
            profile: None,
        };
        assert_eq!(bm.url_domain(), "www.example.com");

        let bm2 = Bookmark {
            url: "http://example.com".to_string(),
            ..bm.clone()
        };
        assert_eq!(bm2.url_domain(), "example.com");
    }
}
