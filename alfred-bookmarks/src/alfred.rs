use crate::bookmark::Bookmark;
use serde::Serialize;

#[derive(Serialize)]
pub struct AlfredOutput {
    pub items: Vec<AlfredItem>,
}

#[derive(Serialize)]
pub struct AlfredItem {
    pub uid: String,
    pub title: String,
    pub subtitle: String,
    pub arg: String,
    #[serde(rename = "match")]
    pub match_field: String,
    pub icon: AlfredIcon,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid: Option<bool>,
}

#[derive(Serialize)]
pub struct AlfredIcon {
    pub path: String,
}

pub fn warning_item(message: &str) -> AlfredItem {
    AlfredItem {
        uid: format!("warning:{}", message),
        title: "⚠ Warning".to_string(),
        subtitle: message.to_string(),
        arg: "grant|".to_string(),
        match_field: String::new(),
        icon: AlfredIcon {
            path: "icon.png".to_string(),
        },
        valid: None,
    }
}

pub fn to_alfred_output(bookmarks: &[Bookmark]) -> AlfredOutput {
    let items = bookmarks
        .iter()
        .map(|bm| {
            let subtitle = match &bm.profile {
                Some(p) => format!("{} — {} ({})", bm.url, bm.browser.app_name(), p),
                None => format!("{} — {}", bm.url, bm.browser.app_name()),
            };

            let match_field = format!(
                "{} {} {}",
                bm.name,
                bm.url_domain(),
                bm.folder_path
            );

            AlfredItem {
                uid: bm.uid(),
                title: bm.name.clone(),
                subtitle,
                arg: format!("{}|{}", bm.browser.id(), bm.url),
                match_field,
                icon: AlfredIcon {
                    path: bm.browser.icon_file().to_string(),
                },
                valid: None,
            }
        })
        .collect();

    AlfredOutput { items }
}

pub fn to_json(bookmarks: &[Bookmark], warnings: &[String]) -> String {
    let mut output = to_alfred_output(bookmarks);
    let warning_items: Vec<_> = warnings.iter().map(|w| warning_item(w)).collect();
    output.items.splice(0..0, warning_items);
    serde_json::to_string(&output).unwrap_or_else(|_| r#"{"items":[]}"#.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bookmark::Browser;

    #[test]
    fn test_to_json_output() {
        let bookmarks = vec![Bookmark {
            name: "Example".to_string(),
            url: "https://example.com".to_string(),
            folder_path: "Toolbar > Dev".to_string(),
            browser: Browser::Chrome,
            profile: Some("Default".to_string()),
        }];

        let json = to_json(&bookmarks, &[]);
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();

        let items = parsed["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["title"], "Example");
        assert!(items[0]["subtitle"].as_str().unwrap().contains("Google Chrome"));
        assert!(items[0]["arg"].as_str().unwrap().starts_with("chrome|"));
        assert!(items[0]["match"].as_str().unwrap().contains("example.com"));
        assert_eq!(items[0]["icon"]["path"], "chrome.png");
    }

    #[test]
    fn test_empty_bookmarks() {
        let json = to_json(&[], &[]);
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["items"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn test_warning_item_in_output() {
        let json = to_json(&[], &["Test warning".to_string()]);
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        let items = parsed["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["arg"], "grant|");
        assert_eq!(items[0]["subtitle"], "Test warning");
    }
}
