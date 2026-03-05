mod alfred;
mod bookmark;
mod browser;
mod opener;

use browser::BookmarkReader;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: alfred-bookmarks <list|search|open> [args]");
        std::process::exit(1);
    }

    match args[1].as_str() {
        "list" => {
            let bookmarks = collect_all_bookmarks();
            println!("{}", alfred::to_json(&bookmarks));
        }
        "search" => {
            let query = args[2..].join(" ");
            let bookmarks: Vec<_> = collect_all_bookmarks()
                .into_iter()
                .filter(|bm| bm.matches(&query))
                .collect();
            println!("{}", alfred::to_json(&bookmarks));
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
        cmd => {
            eprintln!("Unknown command: {}", cmd);
            std::process::exit(1);
        }
    }
}

fn collect_all_bookmarks() -> Vec<bookmark::Bookmark> {
    let readers: Vec<Box<dyn BookmarkReader>> = vec![
        Box::new(browser::chrome::ChromeReader::new()),
        Box::new(browser::arc::ArcReader::new()),
        Box::new(browser::safari::SafariReader::new()),
    ];

    let mut all = Vec::new();
    for reader in &readers {
        all.extend(reader.read_bookmarks());
    }
    all
}
