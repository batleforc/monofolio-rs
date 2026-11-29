pub mod translations;

use leptos::prelude::*;
use leptos_router::hooks::use_location;

pub use translations::{EN, FR, Language, Translations};

/// Install the i18n context. Called once, inside the `Router`: the URL carries the
/// language (`/en/...` is English), so the server renders the right one and each
/// language has its own address for search engines.
pub fn provide_i18n() {
    let pathname = use_location().pathname;
    let lang = Memo::new(move |_| Language::from_path(&pathname.get()));
    provide_context(Signal::<Language>::from(lang));
}

/// Returns the reactive language signal from context.
///
/// # Panics
/// Panics if `provide_i18n` was not called in an ancestor.
#[expect(
    clippy::expect_used,
    reason = "a missing provider is a wiring bug in App, caught on the first render of every page"
)]
pub fn use_language() -> Signal<Language> {
    use_context::<Signal<Language>>()
        .expect("i18n context not found - call provide_i18n() in an ancestor component")
}

/// Returns a derived signal that tracks the current [`Translations`] set.
pub fn use_translations() -> Signal<&'static Translations> {
    let lang = use_language();
    Signal::derive(move || match lang.get() {
        Language::Fr => &FR,
        Language::En => &EN,
    })
}

/// `path` without its language prefix: `/en/about` → `/about`, `/en` → `/`.
pub fn strip_lang(path: &str) -> &str {
    match path.strip_prefix("/en") {
        Some("") => "/",
        Some(rest) if rest.starts_with('/') => rest,
        _ => path,
    }
}

/// Paths with a single URL whatever the language: feeds, files, the API.
const UNLOCALIZED: [&str; 6] = [
    "/rss.xml", "/public/", "/media/", "/assets/", "/pkg/", "/api/",
];

/// The site path `href` in `lang`. External URLs, anchors, files and already
/// localized paths come back unchanged.
pub fn localize(lang: Language, href: &str) -> String {
    let keep = lang == Language::Fr
        || !href.starts_with('/')
        || Language::from_path(href) == Language::En
        || UNLOCALIZED.iter().any(|prefix| href.starts_with(prefix));
    if keep {
        href.to_string()
    } else {
        format!("/en{}", href.trim_end_matches('/'))
    }
}

/// [`localize`] for the current language. Reactive when called in a reactive closure.
pub fn use_localize() -> impl Fn(&str) -> String + Copy {
    let lang = use_language();
    move |href| localize(lang.get(), href)
}

#[cfg(test)]
mod tests {
    use super::{Language, localize, strip_lang};

    #[test]
    fn language_comes_from_the_path() {
        assert_eq!(Language::from_path("/en"), Language::En);
        assert_eq!(Language::from_path("/en/docs/x"), Language::En);
        assert_eq!(Language::from_path("/"), Language::Fr);
        assert_eq!(Language::from_path("/energy"), Language::Fr);
    }

    #[test]
    fn strip_and_localize_round_trip() {
        assert_eq!(strip_lang("/en"), "/");
        assert_eq!(strip_lang("/en/about"), "/about");
        assert_eq!(strip_lang("/energy"), "/energy");
        assert_eq!(localize(Language::En, "/"), "/en");
        assert_eq!(
            localize(Language::En, "/about#timeline"),
            "/en/about#timeline"
        );
        assert_eq!(localize(Language::En, "/en/about"), "/en/about");
        assert_eq!(localize(Language::Fr, "/about"), "/about");
        for same in [
            "https://example.org",
            "#main",
            "/rss.xml",
            "/public/media/cv.pdf",
        ] {
            assert_eq!(localize(Language::En, same), same);
        }
    }
}
