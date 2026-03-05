use crate::bookmark::Browser;
use std::process::Command;

pub fn open_bookmark(arg: &str) -> Result<(), String> {
    let (browser_id, url) = arg
        .split_once('|')
        .ok_or_else(|| format!("Invalid argument format: {}", arg))?;

    if browser_id == "grant" {
        let status = Command::new("open")
            .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles")
            .status()
            .map_err(|e| format!("Failed to open System Settings: {}", e))?;
        return if status.success() {
            Ok(())
        } else {
            Err(format!("open command exited with: {}", status))
        };
    }

    let browser = match browser_id {
        "chrome" => Browser::Chrome,
        "safari" => Browser::Safari,
        "arc" => Browser::Arc,
        _ => return Err(format!("Unknown browser: {}", browser_id)),
    };

    let status = Command::new("open")
        .arg("-a")
        .arg(browser.app_name())
        .arg(url)
        .status()
        .map_err(|e| format!("Failed to execute open command: {}", e))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("open command exited with: {}", status))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invalid_arg_format() {
        let result = open_bookmark("no-separator");
        assert!(result.is_err());
    }

    #[test]
    fn test_unknown_browser() {
        let result = open_bookmark("firefox|https://example.com");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Unknown browser"));
    }
}
