mod alfred;
mod bookmark;
mod browser;
mod opener;

use browser::BookmarkReader;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: alfred-bookmarks <list|search|open|grant> [args]");
        std::process::exit(1);
    }

    match args[1].as_str() {
        "version" | "--version" | "-v" => {
            println!("{}", env!("CARGO_PKG_VERSION"));
        }
        "list" => {
            let (bookmarks, warnings) = collect_all_bookmarks();
            println!("{}", alfred::to_json(&bookmarks, &warnings));
        }
        "search" => {
            let query = args[2..].join(" ");
            let (all, warnings) = collect_all_bookmarks();
            let bookmarks: Vec<_> = all
                .into_iter()
                .filter(|bm| bm.matches(&query))
                .collect();
            println!("{}", alfred::to_json(&bookmarks, &warnings));
        }
        "open" => {
            if args.len() < 3 {
                eprintln!("Usage: alfred-bookmarks open \"<browser_id>|<url>\"");
                std::process::exit(1);
            }
            if let Err(e) = opener::open_bookmark(&args[2]) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
        "grant" => {
            grant_full_disk_access();
        }
        cmd => {
            eprintln!("Unknown command: {}", cmd);
            std::process::exit(1);
        }
    }
}

fn collect_all_bookmarks() -> (Vec<bookmark::Bookmark>, Vec<String>) {
    let readers: Vec<Box<dyn BookmarkReader>> = vec![
        Box::new(browser::chrome::ChromeReader::new()),
        Box::new(browser::arc::ArcReader::new()),
        Box::new(browser::safari::SafariReader::new()),
    ];

    let mut all_bookmarks = Vec::new();
    let mut all_warnings = Vec::new();
    for reader in &readers {
        let result = reader.read_bookmarks();
        all_bookmarks.extend(result.bookmarks);
        all_warnings.extend(result.warnings);
    }
    (all_bookmarks, all_warnings)
}

fn grant_full_disk_access() {
    let safari_plist = dirs::home_dir()
        .map(|h| h.join("Library/Safari/Bookmarks.plist"))
        .unwrap_or_default();

    if std::fs::metadata(&safari_plist).is_ok()
        && std::fs::read(&safari_plist).is_ok()
    {
        println!("Full Disk Access is already granted. Safari bookmarks are readable.");
        return;
    }

    println!("Opening System Settings > Full Disk Access...");
    println!("Please add the alfred-bookmarks binary to the list.");

    let _ = std::process::Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles")
        .status();
}
