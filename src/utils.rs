pub fn input_strip<'a>(
    valid_items: &[&'a str],
    input: &'a str,
    at_start: bool,
) -> Result<(&'a str, String), Box<dyn std::error::Error>> {
    if at_start {
        find_at_start(valid_items, input)
    } else {
        find_at_arbitrary_place(valid_items, input)
    }
}

fn find_at_start<'a>(
    valid_items: &[&'a str],
    input: &'a str,
) -> Result<(&'a str, String), Box<dyn std::error::Error>> {
    // Sort by descending length to match longer patterns first
    let mut items = valid_items.to_vec();
    items.sort_by_key(|s| usize::MAX - s.len());

    for item in items {
        if let Some(rest) = input.strip_prefix(item) {
            return Ok((item, rest.to_string()));
        }
    }
    Err("pattern not found".into())
}

fn find_at_arbitrary_place<'a>(
    valid_items: &[&'a str],
    input: &'a str,
) -> Result<(&'a str, String), Box<dyn std::error::Error>> {
    // Sort by descending length to match longer patterns first
    let mut items = valid_items.to_vec();
    items.sort_by_key(|s| usize::MAX - s.len());

    for &item in items.iter() {
        if let Some(pos) = input.find(item) {
            let rest = &input[pos..];
            let full_token = if rest.len() > item.len() && &rest[item.len()..item.len() + 1] == "\""
            {
                // quoted token
                if let Some(end_quote) = rest[item.len() + 1..].find('"') {
                    &rest[..item.len() + 1 + end_quote + 1] // include opening and closing quotes
                } else {
                    // no closing quote, take until end
                    rest
                }
            } else {
                // unquoted token: take until whitespace or end
                let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
                &rest[..end]
            };

            // remove the full token from the input
            let mut result = input.to_string();
            let token_pos = pos..pos + full_token.len();
            result.replace_range(token_pos, "");

            return Ok((full_token, result));
        }
    }

    Err("pattern not found".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Test with at_start = true (prefix matching)
    #[test]
    fn test_at_start_single_char_status() {
        let valid_items = [">", "-", "x", "~"];
        let input = "> in progress task";
        let result = input_strip(&valid_items, input, true);

        assert!(result.is_ok());
        let (found_item, remaining) = result.unwrap();
        assert_eq!(found_item, ">");
        assert_eq!(remaining, " in progress task");
    }

    #[test]
    fn test_at_start_double_char_status() {
        let valid_items = [">>", ">", "-", "x"];
        let input = ">> moved task";
        let result = input_strip(&valid_items, input, true);

        assert!(result.is_ok());
        let (found_item, remaining) = result.unwrap();
        assert_eq!(found_item, ">>");
        assert_eq!(remaining, " moved task");
    }

    #[test]
    fn test_at_start_dash_status() {
        let valid_items = ["-", "x", "~", ">"];
        let input = "- todo item";
        let result = input_strip(&valid_items, input, true);

        assert!(result.is_ok());
        let (found_item, remaining) = result.unwrap();
        assert_eq!(found_item, "-");
        assert_eq!(remaining, " todo item");
    }

    #[test]
    fn test_at_start_completed_status() {
        let valid_items = ["x", "-", ">", "~"];
        let input = "x completed task";
        let result = input_strip(&valid_items, input, true);

        assert!(result.is_ok());
        let (found_item, remaining) = result.unwrap();
        assert_eq!(found_item, "x");
        assert_eq!(remaining, " completed task");
    }

    #[test]
    fn test_at_start_no_space_after_status() {
        let valid_items = ["-", "x"];
        let input = "-task";
        let result = input_strip(&valid_items, input, true);

        assert!(result.is_ok());
        let (found_item, remaining) = result.unwrap();
        assert_eq!(found_item, "-");
        assert_eq!(remaining, "task");
    }

    #[test]
    fn test_at_start_longer_pattern_first() {
        // Test with longer patterns first to get correct matching
        let valid_items = [">>", ">", "-"];
        let input = ">> moved task";
        let result = input_strip(&valid_items, input, true);

        assert!(result.is_ok());
        let (found_item, remaining) = result.unwrap();
        assert_eq!(found_item, ">>");
        assert_eq!(remaining, " moved task");
    }

    #[test]
    fn test_at_start_no_match() {
        let valid_items = [">", "-", "x"];
        let input = "plain text without status";
        let result = input_strip(&valid_items, input, true);

        assert!(result.is_err());
        assert_eq!(result.unwrap_err().to_string(), "pattern not found");
    }

    #[test]
    fn test_at_start_empty_input() {
        let valid_items = [">", "-"];
        let input = "";
        let result = input_strip(&valid_items, input, true);

        assert!(result.is_err());
        assert_eq!(result.unwrap_err().to_string(), "pattern not found");
    }

    // Test with at_start = false (anywhere in string)
    #[test]
    fn test_anywhere_date_pattern() {
        let valid_items = ["@"];
        let input = "- task with due date @2025-09-25 and tags";
        let result = input_strip(&valid_items, input, false);

        assert!(result.is_ok());
        let (found_item, remaining) = result.unwrap();
        assert_eq!(found_item, "@2025-09-25");
        assert_eq!(remaining, "- task with due date  and tags");
    }

    #[test]
    fn test_anywhere_multiple_dates() {
        let valid_items = ["@"];
        let input = "- task @2025-12-31 scheduled";
        let result = input_strip(&valid_items, input, false);

        assert!(result.is_ok());
        let (found_item, remaining) = result.unwrap();
        assert_eq!(found_item, "@2025-12-31");
        assert_eq!(remaining, "- task  scheduled");
    }

    #[test]
    fn test_anywhere_priority_pattern() {
        let valid_items = ["!high", "!low", "!med"];
        let input = "- important task !high #project";
        let result = input_strip(&valid_items, input, false);

        assert!(result.is_ok());
        let (found_item, remaining) = result.unwrap();
        assert_eq!(found_item, "!high");
        assert_eq!(remaining, "- important task  #project");
    }

    #[test]
    fn test_anywhere_tag_pattern() {
        let valid_items = ["#"];
        let input = "- task with project ref #project-name";
        let result = input_strip(&valid_items, input, false);

        assert!(result.is_ok());
        let (found_item, remaining) = result.unwrap();
        assert_eq!(found_item, "#project-name");
        assert_eq!(remaining, "- task with project ref ");
    }

    #[test]
    fn test_anywhere_tag_with_spaces() {
        let valid_items = ["#"];
        let input = "- task with project ref #\"tag with spaces\"";

        let result = input_strip(&valid_items, input, false);

        assert!(result.is_ok());
        let (found_item, remaining) = result.unwrap();
        assert_eq!(found_item, "#\"tag with spaces\"");
        assert_eq!(remaining, "- task with project ref ");
    }

    #[test]
    fn test_anywhere_first_occurrence_only() {
        let valid_items = ["test"];
        let input = "test string with another test occurrence";
        let result = input_strip(&valid_items, input, false);

        assert!(result.is_ok());
        let (found_item, remaining) = result.unwrap();
        assert_eq!(found_item, "test");
        assert_eq!(remaining, " string with another test occurrence");
    }

    #[test]
    fn test_anywhere_no_match() {
        let valid_items = ["@", "!high"];
        let input = "- simple task with no metadata";
        let result = input_strip(&valid_items, input, false);

        assert!(result.is_err());
        assert_eq!(result.unwrap_err().to_string(), "pattern not found");
    }

    #[test]
    fn test_anywhere_at_beginning() {
        let valid_items = ["@"];
        let input = "@2025-09-25 task starting with date";
        let result = input_strip(&valid_items, input, false);

        assert!(result.is_ok());
        let (found_item, remaining) = result.unwrap();
        assert_eq!(found_item, "@2025-09-25");
        assert_eq!(remaining, " task starting with date");
    }

    #[test]
    fn test_anywhere_at_end() {
        let valid_items = ["@"];
        let input = "task ending with date @2025-09-25";
        let result = input_strip(&valid_items, input, false);

        assert!(result.is_ok());
        let (found_item, remaining) = result.unwrap();
        assert_eq!(found_item, "@2025-09-25");
        assert_eq!(remaining, "task ending with date ");
    }

    // Real STDL usage scenarios
    #[test]
    fn test_stdl_status_extraction() {
        let statuses = [">>", ">", "x", "~", "-"];
        let test_cases = vec![
            ("- Outline main sections", "-", " Outline main sections"),
            ("x Draft introduction", "x", " Draft introduction"),
            ("> in progress task", ">", " in progress task"),
            ("~ dropped task", "~", " dropped task"),
            (">> moved task", ">>", " moved task"),
        ];

        for (input, expected_status, expected_remaining) in test_cases {
            let result = input_strip(&statuses, input, true);
            assert!(result.is_ok(), "Failed for input: {}", input);

            let (found_status, remaining) = result.unwrap();
            assert_eq!(found_status, expected_status);
            assert_eq!(remaining, expected_remaining);
        }
    }

    #[test]
    fn test_stdl_metadata_extraction() {
        let dates = ["@"];
        let input = "- scheduled task @2025-09-25 with project #work";

        let result = input_strip(&dates, input, false);
        assert!(result.is_ok());

        let (found_date, remaining) = result.unwrap();
        assert_eq!(found_date, "@2025-09-25");
        assert_eq!(remaining, "- scheduled task  with project #work");
    }

    #[test]
    fn test_stdl_combined_workflow() {
        // Test realistic STDL parsing workflow
        let mut input = "- task with project ref #project-name @2025-09-25 !high";

        // Extract status
        let statuses = ["-", "x", ">"];
        let (status, remaining) = input_strip(&statuses, input, true).unwrap();
        assert_eq!(status, "-");
        input = &remaining;

        // Extract date
        let dates = ["@"];
        let (date, remaining) = input_strip(&dates, input, false).unwrap();
        assert_eq!(date, "@2025-09-25");
        input = &remaining;

        // Extract priority
        let priorities = ["!high", "!med", "!low"];
        let (priority, remaining) = input_strip(&priorities, input, false).unwrap();
        assert_eq!(priority, "!high");

        // What's left should be the task title and project
        assert_eq!(remaining, " task with project ref #project-name  ");
    }

    #[test]
    fn test_edge_cases() {
        let valid_items = [">", "-"];

        // Test with item at very end
        let result = input_strip(&valid_items, "task-", false);
        assert!(result.is_ok());
        let (found, remaining) = result.unwrap();
        assert_eq!(found, "-");
        assert_eq!(remaining, "task");

        // Test with just the item
        let result = input_strip(&valid_items, ">", true);
        assert!(result.is_ok());
        let (found, remaining) = result.unwrap();
        assert_eq!(found, ">");
        assert_eq!(remaining, "");
    }

    #[test]
    fn test_empty_valid_items() {
        let valid_items: [&str; 0] = [];
        let input = "some input";
        let result = input_strip(&valid_items, input, true);

        assert!(result.is_err());
        assert_eq!(result.unwrap_err().to_string(), "pattern not found");
    }
}
