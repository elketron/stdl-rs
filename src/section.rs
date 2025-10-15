use crate::header::Header;
use crate::list::List;

#[derive(Debug, Clone)]
pub struct Section {
    pub header: Header,
    pub description: String,
    pub todos: Vec<List>,
}

impl Section {
    pub fn parse(input: Vec<(Header, String)>) -> Result<Vec<Section>, Box<dyn std::error::Error>> {
        let mut sections: Vec<Section> = vec![];

        for item in input {
            let section = Section::parse_section(&item.0, &item.1)?;

            sections.push(section);
        }

        Ok(sections)
    }

    fn parse_section(title: &Header, body: &str) -> Result<Section, Box<dyn std::error::Error>> {
        let mut description = String::new();
        let mut tasks = Vec::new();
        let mut in_tasks = false;

        for line in body.lines() {
            let trimmed = line.trim();
            if trimmed == "---" {
                in_tasks = true;
                continue;
            }

            if in_tasks {
                if let Ok(task) = List::parse(trimmed) {
                    tasks.push(task);
                }
            } else {
                description.push_str(line);
                description.push('\n');
            }
        }

        let section = Section {
            header: title.to_owned(),
            description,
            todos: tasks,
        };

        Ok(section)
    }

    pub fn split_sections(input: &str) -> Vec<(Header, String)> {
        let mut sections = Vec::new();
        let mut current_header: Option<Header> = None;
        let mut body_lines = Vec::new();

        for line in input.lines() {
            if let Ok(header) = Header::parse(line) {
                // Save previous section if it exists
                if let Some(prev_header) = current_header.take() {
                    let body = body_lines.join("\n").to_string();
                    sections.push((prev_header, body));
                }
                // Start new section
                current_header = Some(header);
                body_lines.clear();
            } else if current_header.is_some() {
                // We're in a section, collect body lines
                body_lines.push(line);
            }
        }

        // Don't forget the last section
        if let Some(header) = current_header {
            let body = body_lines.join("\n").to_string();
            sections.push((header, body));
        }

        sections
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::header::Header;

    #[test]
    fn test_split_sections_single() {
        let input = r#"[Test Section]
This is a description.
---
- task one
- task two"#;

        let sections = Section::split_sections(input);
        assert_eq!(sections.len(), 1);
        assert_eq!(sections[0].0 .0, "Test Section");
        assert_eq!(sections[0].1, "This is a description.\n---\n- task one\n- task two");
    }

    #[test]
    fn test_split_sections_multiple() {
        let input = r#"[First Section]
Description one.
---
- task a

[Second Section]
Description two.
---
- task b"#;

        let sections = Section::split_sections(input);
        assert_eq!(sections.len(), 2);
        assert_eq!(sections[0].0 .0, "First Section");
        assert_eq!(sections[1].0 .0, "Second Section");
    }

    #[test]
    fn test_split_sections_no_sections() {
        let input = "Just some text\nwith lines.";
        let sections = Section::split_sections(input);
        assert_eq!(sections.len(), 0);
    }

    #[test]
    fn test_parse_section_with_description_and_tasks() {
        let header = Header("[Test]".to_string());
        let body = r#"This is the description.
It can span multiple lines.

---
- task one
- task two with @date"#;

        let section = Section::parse_section(&header, body).unwrap();
        assert_eq!(section.header.0, "[Test]");
        assert_eq!(section.description, "This is the description.\nIt can span multiple lines.\n\n");
        assert_eq!(section.todos.len(), 2);
        assert_eq!(section.todos[0].title, "task one");
        assert_eq!(section.todos[1].title, "task two with");
    }

    #[test]
    fn test_parse_section_description_only() {
        let header = Header("[Desc Only]".to_string());
        let body = "Just description\nno tasks.";

        let section = Section::parse_section(&header, body).unwrap();
        assert_eq!(section.description, "Just description\nno tasks.\n");
        assert_eq!(section.todos.len(), 0);
    }

    #[test]
    fn test_parse_section_tasks_only() {
        let header = Header("[Tasks Only]".to_string());
        let body = "---\n- first task\n- second task";

        let section = Section::parse_section(&header, body).unwrap();
        assert_eq!(section.description, "");
        assert_eq!(section.todos.len(), 2);
    }

    #[test]
    fn test_parse_multiple_sections() {
        let input = vec![
            (Header("[Section 1]".to_string()), "Desc 1\n---\n- task1".to_string()),
            (Header("[Section 2]".to_string()), "Desc 2\n---\n- task2".to_string()),
        ];

        let sections = Section::parse(input).unwrap();
        assert_eq!(sections.len(), 2);
        assert_eq!(sections[0].header.0, "[Section 1]");
        assert_eq!(sections[1].header.0, "[Section 2]");
        assert_eq!(sections[0].todos.len(), 1);
        assert_eq!(sections[1].todos.len(), 1);
    }

    #[test]
    fn test_parse_section_invalid_tasks_skipped() {
        let header = Header("[Test]".to_string());
        let body = "---\n- valid task\ninvalid line\n- another valid";

        let section = Section::parse_section(&header, body).unwrap();
        assert_eq!(section.todos.len(), 2);
        assert_eq!(section.todos[0].title, "valid task");
        assert_eq!(section.todos[1].title, "another valid");
    }
}
