use std::error::Error;

use crate::utils::input_strip;

#[derive(Debug, Clone)]
pub struct DueDate(pub Vec<String>);

impl DueDate {
    pub fn parse(input: &str) -> Result<(DueDate, String), Box<dyn Error>> {
        let mut items: Vec<String> = vec![];
        let mut rest = input.to_string();

        while let Ok((content, changed)) = input_strip(&["@"], &rest, false) {
            items.push(content.to_string());
            rest = changed;
        }

        Ok((DueDate(items), rest))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_due_date() {
        let input = "- simple task without date";
        let (due_date, rest) = DueDate::parse(input).unwrap();
        assert_eq!(due_date.0, Vec::<String>::new());
        assert_eq!(rest, input);
    }

    #[test]
    fn test_single_due_date() {
        let input = "- scheduled task @2025-09-25";
        let (due_date, rest) = DueDate::parse(input).unwrap();
        assert_eq!(due_date.0, vec!["@2025-09-25"]);
        assert_eq!(rest, "- scheduled task ");
    }

    #[test]
    fn test_due_date_at_start() {
        let input = "@2025-12-31 task at start";
        let (due_date, rest) = DueDate::parse(input).unwrap();
        assert_eq!(due_date.0, vec!["@2025-12-31"]);
        assert_eq!(rest, " task at start");
    }

    #[test]
    fn test_due_date_at_end() {
        let input = "task ending with @2025-10-01";
        let (due_date, rest) = DueDate::parse(input).unwrap();
        assert_eq!(due_date.0, vec!["@2025-10-01"]);
        assert_eq!(rest, "task ending with ");
    }

    #[test]
    fn test_multiple_due_dates() {
        let input = "- task @2025-09-25 and another @2025-10-01";
        let (due_date, rest) = DueDate::parse(input).unwrap();
        assert_eq!(due_date.0, vec!["@2025-09-25", "@2025-10-01"]);
        assert_eq!(rest, "- task  and another ");
    }

    #[test]
    fn test_due_date_with_quotes() {
        // Assuming input_strip handles quoted dates, but for @, probably not quoted
        let input = "- task @\"2025-09-25\"";
        let (due_date, rest) = DueDate::parse(input).unwrap();
        // Depending on input_strip, but from tests, @ is not quoted
        // Probably extracts "@\"2025-09-25\""
        assert_eq!(due_date.0, vec!["@\"2025-09-25\""]);
        assert_eq!(rest, "- task ");
    }
}
