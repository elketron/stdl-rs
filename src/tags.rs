use crate::utils::input_strip;

#[derive(Debug, Clone)]
pub struct Tags(pub Vec<String>);

impl Tags {
    pub fn parse(input: &str) -> Result<(Tags, String), Box<dyn std::error::Error>> {
        let mut items: Vec<String> = vec![];
        let mut rest = input.to_string();

        while let Ok((tag, changed)) = input_strip(&["#"], &rest, false) {
            items.push(tag.to_string());
            rest = changed;
        }

        Ok((Tags(items), rest))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_tags() {
        let input = "- simple task without tags";
        let (tags, rest) = Tags::parse(input).unwrap();
        assert_eq!(tags.0, Vec::<String>::new());
        assert_eq!(rest, input);
    }

    #[test]
    fn test_single_tag() {
        let input = "- task with project #work";
        let (tags, rest) = Tags::parse(input).unwrap();
        assert_eq!(tags.0, vec!["#work"]);
        assert_eq!(rest, "- task with project ");
    }

    #[test]
    fn test_tag_at_start() {
        let input = "#urgent task at start";
        let (tags, rest) = Tags::parse(input).unwrap();
        assert_eq!(tags.0, vec!["#urgent"]);
        assert_eq!(rest, " task at start");
    }

    #[test]
    fn test_tag_at_end() {
        let input = "task ending with #project";
        let (tags, rest) = Tags::parse(input).unwrap();
        assert_eq!(tags.0, vec!["#project"]);
        assert_eq!(rest, "task ending with ");
    }

    #[test]
    fn test_multiple_tags() {
        let input = "- task #work #urgent #project";
        let (tags, rest) = Tags::parse(input).unwrap();
        assert_eq!(tags.0, vec!["#work", "#urgent", "#project"]);
        assert_eq!(rest, "- task   ");
    }

    #[test]
    fn test_quoted_tag() {
        let input = "- task with #\"tag with spaces\"";
        let (tags, rest) = Tags::parse(input).unwrap();
        assert_eq!(tags.0, vec!["#\"tag with spaces\""]);
        assert_eq!(rest, "- task with ");
    }

    #[test]
    fn test_mixed_quotes_and_simple() {
        let input = "- task #simple #\"quoted tag\" #another";
        let (tags, rest) = Tags::parse(input).unwrap();
        assert_eq!(tags.0, vec!["#simple", "#\"quoted tag\"", "#another"]);
        assert_eq!(rest, "- task   ");
    }
}
