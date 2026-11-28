//! Front-side resolution of the content's media references.

/// URL of an image referenced as `media#file`, a bare file name, an absolute path or a
/// full URL; `None` when empty.
pub fn media_url(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    if raw.starts_with("http://") || raw.starts_with("https://") || raw.starts_with('/') {
        return Some(raw.to_string());
    }
    let file_name = raw.strip_prefix("media#").unwrap_or(raw);
    Some(format!("/public/media/{file_name}"))
}

/// Sprite URL of an `icomoon#name` reference.
pub fn icomoon_symbol_url(raw: &str) -> Option<String> {
    let name = raw.strip_prefix("icomoon#")?.trim().to_ascii_lowercase();
    (!name.is_empty()).then(|| format!("/assets/icon/symbol-defs.svg#ico-{name}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_media_references() {
        assert_eq!(media_url(""), None);
        assert_eq!(
            media_url("media#a.png").as_deref(),
            Some("/public/media/a.png")
        );
        assert_eq!(media_url("a.png").as_deref(), Some("/public/media/a.png"));
        assert_eq!(media_url("/x/a.png").as_deref(), Some("/x/a.png"));
        assert_eq!(
            media_url("https://e.org/a.png").as_deref(),
            Some("https://e.org/a.png")
        );
        assert_eq!(
            icomoon_symbol_url("icomoon#Rust").as_deref(),
            Some("/assets/icon/symbol-defs.svg#ico-rust")
        );
        assert_eq!(icomoon_symbol_url("icomoon#"), None);
    }
}
