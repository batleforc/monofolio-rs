use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

use content::authoring::{new_post_markdown, slug_from_title};

const USAGE: &str = "Usage: content-new --date <RFC 3339 UTC> [--content-root <path>] <title...>\n\nCreates <content-root>/blogs/<slug>.md as a draft. Never overwrites a file.";

fn main() {
    let mut args = std::env::args().skip(1);
    let mut content_root = PathBuf::from("contents");
    let mut date = String::new();
    let mut title_words = Vec::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--content-root" => {
                content_root = args.next().map(PathBuf::from).unwrap_or(content_root)
            }
            "--date" => date = args.next().unwrap_or_default(),
            "--help" | "-h" => {
                println!("{USAGE}");
                return;
            }
            _ => title_words.push(arg),
        }
    }

    let title = title_words.join(" ");
    let title = title.trim().trim_matches('"').trim();
    let slug = slug_from_title(title);
    if slug.is_empty() || date.is_empty() {
        eprintln!("{USAGE}");
        std::process::exit(2);
    }

    let path = content_root.join("blogs").join(format!("{slug}.md"));
    // create_new: an existing article is never overwritten.
    let written = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .and_then(|mut file| file.write_all(new_post_markdown(title, &date).as_bytes()));
    match written {
        Ok(()) => println!("{}", path.display()),
        Err(error) => {
            eprintln!("Cannot create {}: {error}", path.display());
            std::process::exit(1);
        }
    }
}
