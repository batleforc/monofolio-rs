use crate::i18n::Language;

pub fn format_display_date(raw: &str, lang: Language) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    let date_part = trimmed.split('T').next().unwrap_or(trimmed);
    let mut parts = date_part.split('-');
    let year = parts.next();
    let month = parts.next();
    let day = parts.next();

    let (Some(year), Some(month), Some(day)) = (year, month, day) else {
        return trimmed.to_string();
    };

    let month_index = month.parse::<usize>().ok().filter(|m| (1..=12).contains(m));
    let day_num = day.parse::<u32>().ok();

    let (Some(month_index), Some(day_num)) = (month_index, day_num) else {
        return trimmed.to_string();
    };

    let months = match lang {
        Language::Fr => [
            "janvier",
            "février",
            "mars",
            "avril",
            "mai",
            "juin",
            "juillet",
            "août",
            "septembre",
            "octobre",
            "novembre",
            "décembre",
        ],
        Language::En => [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ],
    };
    let Some(month_name) = month_index.checked_sub(1).and_then(|i| months.get(i)) else {
        return trimmed.to_string();
    };

    match lang {
        Language::Fr => format!("{} {} {}", day_num, month_name, year),
        Language::En => format!("{} {}, {}", month_name, day_num, year),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_per_language() {
        assert_eq!(
            format_display_date("2024-03-07T10:00:00Z", Language::Fr),
            "7 mars 2024"
        );
        assert_eq!(
            format_display_date("2024-03-07", Language::En),
            "March 7, 2024"
        );
    }

    #[test]
    fn returns_input_when_not_a_date() {
        assert_eq!(format_display_date("  ", Language::Fr), "");
        assert_eq!(format_display_date("2024-03", Language::Fr), "2024-03");
        assert_eq!(
            format_display_date("2024-13-01", Language::En),
            "2024-13-01"
        );
        assert_eq!(
            format_display_date("2024-01-xx", Language::En),
            "2024-01-xx"
        );
    }
}
