use content::{Severity, lint_content};

fn main() {
    let content_root = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "contents".to_string());
    let issues = match lint_content(&content_root) {
        Ok(issues) => issues,
        Err(error) => {
            eprintln!("error: {error}");
            std::process::exit(1);
        }
    };

    let mut errors = 0_usize;
    for issue in &issues {
        let label = match issue.severity {
            Severity::Error => {
                errors = errors.saturating_add(1);
                "error"
            }
            Severity::Warning => "warning",
        };
        println!("{label}: {}: {}", issue.path, issue.message);
    }
    let warnings = issues.len().saturating_sub(errors);
    println!("{errors} error(s), {warnings} warning(s)");
    if errors > 0 {
        std::process::exit(1);
    }
}
