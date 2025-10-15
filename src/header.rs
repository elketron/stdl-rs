pub const NOT_A_HEADER: &str = "not a header";
pub const EMPTY_HEADER: &str = "empty header not allowed";
pub const MULTI_LINE_HEADER: &str = "header is not allowed to span multiple lines";

#[derive(Debug, Clone)]
pub struct Header(pub String);

impl Header {
    pub fn parse(input: &str) -> Result<Header, Box<dyn std::error::Error>> {
        if !input.starts_with('[') || !input.ends_with(']') {
            return Err(NOT_A_HEADER.into());
        }

        let content = &input[1..input.len() - 1];

        if content.is_empty() {
            return Err(EMPTY_HEADER.into());
        }

        if content.contains('\n') || content.contains('\r') {
            return Err(MULTI_LINE_HEADER.into());
        }

        Ok(Header(content.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_simple_header() {
        let input = "[Write project proposal]";
        let result = Header::parse(input);

        assert!(result.is_ok());
        let header = result.unwrap();
        assert_eq!(header.0, "Write project proposal");
    }

    #[test]
    fn test_valid_header_with_spaces() {
        let input = "[  Spaced header  ]";
        let result = Header::parse(input);

        assert!(result.is_ok());
        let header = result.unwrap();
        assert_eq!(header.0, "  Spaced header  ");
    }

    #[test]
    fn test_valid_header_with_special_chars() {
        let input = "[Header with @special #chars & symbols!]";
        let result = Header::parse(input);

        assert!(result.is_ok());
        let header = result.unwrap();
        assert_eq!(header.0, "Header with @special #chars & symbols!");
    }

    #[test]
    fn test_invalid_empty_header() {
        let input = "[]";
        let result = Header::parse(input);

        assert!(result.is_err());
        assert_eq!(result.unwrap_err().to_string(), EMPTY_HEADER);
    }

    #[test]
    fn test_valid_single_char_header() {
        let input = "[X]";
        let result = Header::parse(input);

        assert!(result.is_ok());
        let header = result.unwrap();
        assert_eq!(header.0, "X");
    }

    #[test]
    fn test_invalid_no_opening_bracket() {
        let input = "Write project proposal]";
        let result = Header::parse(input);

        assert!(result.is_err());
        assert_eq!(result.unwrap_err().to_string(), NOT_A_HEADER);
    }

    #[test]
    fn test_invalid_no_closing_bracket() {
        let input = "[Write project proposal";
        let result = Header::parse(input);

        assert!(result.is_err());
        assert_eq!(result.unwrap_err().to_string(), NOT_A_HEADER);
    }

    #[test]
    fn test_invalid_no_brackets() {
        let input = "Write project proposal";
        let result = Header::parse(input);

        assert!(result.is_err());
        assert_eq!(result.unwrap_err().to_string(), NOT_A_HEADER);
    }

    #[test]
    fn test_invalid_empty_string() {
        let input = "";
        let result = Header::parse(input);

        assert!(result.is_err());
        assert_eq!(result.unwrap_err().to_string(), NOT_A_HEADER);
    }

    #[test]
    fn test_invalid_only_opening_bracket() {
        let input = "[";
        let result = Header::parse(input);

        assert!(result.is_err());
        assert_eq!(result.unwrap_err().to_string(), NOT_A_HEADER);
    }

    #[test]
    fn test_invalid_only_closing_bracket() {
        let input = "]";
        let result = Header::parse(input);

        assert!(result.is_err());
        assert_eq!(result.unwrap_err().to_string(), NOT_A_HEADER);
    }

    #[test]
    fn test_invalid_reversed_brackets() {
        let input = "]Write project proposal[";
        let result = Header::parse(input);

        assert!(result.is_err());
        assert_eq!(result.unwrap_err().to_string(), NOT_A_HEADER);
    }

    #[test]
    fn test_valid_header_with_brackets_inside() {
        let input = "[Header with [nested] brackets]";
        let result = Header::parse(input);

        assert!(result.is_ok());
        let header = result.unwrap();
        assert_eq!(header.0, "Header with [nested] brackets");
    }

    #[test]
    fn test_valid_multiline_content() {
        let input = "[Multi\nline\nheader]";
        let result = Header::parse(input);

        assert!(result.is_err());
        assert_eq!(result.unwrap_err().to_string(), MULTI_LINE_HEADER);
    }

    #[test]
    fn test_valid_unicode_content() {
        let input = "[プロジェクト提案を書く]";
        let result = Header::parse(input);

        assert!(result.is_ok());
        let header = result.unwrap();
        assert_eq!(header.0, "プロジェクト提案を書く");
    }

    #[test]
    fn test_valid_header_with_numbers() {
        let input = "[Task 123: Fix bug #456]";
        let result = Header::parse(input);

        assert!(result.is_ok());
        let header = result.unwrap();
        assert_eq!(header.0, "Task 123: Fix bug #456");
    }

    #[test]
    fn test_lifetime_correctness() {
        let input = "[Test header]";
        let header = Header::parse(input).unwrap();

        // This test ensures the lifetime is correctly tied to input
        fn use_header(h: Header) {
            assert_eq!(h.0, "Test header");
        }

        use_header(header);
    }
}
