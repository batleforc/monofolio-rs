//! Helpers for writing content: new post scaffolding.

use crate::markdown::slugify;

/// URL slug for a title: French accents folded, apostrophes dropped (`L'été` -> `lete`).
pub fn slug_from_title(title: &str) -> String {
    let folded: String = title
        .to_lowercase()
        .chars()
        .filter(|ch| !matches!(ch, '\'' | '’'))
        .map(fold_accent)
        .collect();
    slugify(&folded)
}

fn fold_accent(ch: char) -> String {
    let folded = match ch {
        'à' | 'â' | 'ä' | 'á' | 'ã' | 'å' => "a",
        'ç' => "c",
        'é' | 'è' | 'ê' | 'ë' => "e",
        'î' | 'ï' | 'í' | 'ì' => "i",
        'ô' | 'ö' | 'ó' | 'ò' | 'õ' => "o",
        'ù' | 'û' | 'ü' | 'ú' => "u",
        'ÿ' => "y",
        'ñ' => "n",
        'œ' => "oe",
        'æ' => "ae",
        _ => return ch.to_string(),
    };
    folded.to_string()
}

/// Markdown of a new blog post, as a draft dated `date` (RFC 3339, UTC).
pub fn new_post_markdown(title: &str, date: &str) -> String {
    let quoted = title.replace('\\', "\\\\").replace('"', "\\\"");
    format!(
        "---\ndate: {date}\ntitle: \"{quoted}\"\ndescription: \"\"\nspec:\n  blog: true\n  project: false\n  doc: false\ndraft: true\ntags: []\ntechno: []\n---\n\n## {title}\n\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse_markdown_document;

    #[test]
    fn slug_folds_french_accents_and_apostrophes() {
        assert_eq!(
            slug_from_title("L'été à Noël : œuvre"),
            "lete-a-noel-oeuvre"
        );
        assert_eq!(slug_from_title("I'm back baby"), "im-back-baby");
    }

    #[test]
    fn new_post_parses_as_a_blog_draft() {
        let md = new_post_markdown("Un \"titre\" \\ piégé", "2026-11-29T10:00:00Z");
        let doc = parse_markdown_document(&md).expect("parse");
        assert_eq!(doc.meta.title, "Un \"titre\" \\ piégé");
        assert!(doc.meta.draft);
        assert!(doc.meta.spec.blog);
        assert_eq!(doc.meta.date, "2026-11-29T10:00:00Z");
    }
}
