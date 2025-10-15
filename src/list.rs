use crate::{
    due_date::DueDate,
    priority::{self, Priority},
    state::State,
    tags::Tags,
};

#[derive(Debug, Clone)]
pub struct List {
    pub state: State,
    pub title: String,     // title
    pub due_date: DueDate, // @2025-05-07
    pub tags: Tags,        // #tag or #"tag"
    pub priority: Option<Priority>,
}

impl List {
    pub fn parse(input: &str) -> Result<List, Box<dyn std::error::Error>> {
        let mut remaining = input.to_owned().trim().to_string();

        let (state_marker, rest) = State::parse(&remaining)?;
        remaining = rest;

        let (due_dates, rest) = DueDate::parse(&remaining)?;
        remaining = rest;

        let (tags, rest) = Tags::parse(&remaining)?;
        remaining = rest;

        let priority = match Priority::parse(&remaining) {
            Ok((prio, rest)) => {
                remaining = rest;
                Some(prio)
            }
            Err(_) => None,
        };

        let title = remaining.trim();
        if title.is_empty() {
            return Err("task must have a title".into());
        }

        Ok(List {
            state: state_marker.clone(),
            title: title.to_string(),
            due_date: due_dates,
            tags,
            priority,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_task() {
        let input = "- simple task";
        let list = List::parse(input).unwrap();
        assert_eq!(list.state, State::Todo);
        assert_eq!(list.title, "simple task");
        assert_eq!(list.due_date.0, Vec::<String>::new());
        assert_eq!(list.tags.0, Vec::<String>::new());
        assert_eq!(list.priority, None);
    }

    #[test]
    fn test_task_with_due_date() {
        let input = "- scheduled task @2025-09-25";
        let list = List::parse(input).unwrap();
        assert_eq!(list.state, State::Todo);
        assert_eq!(list.title, "scheduled task");
        assert_eq!(list.due_date.0, vec!["@2025-09-25"]);
        assert_eq!(list.tags.0, Vec::<String>::new());
        assert_eq!(list.priority, None);
    }

    #[test]
    fn test_task_with_tags() {
        let input = "- task with project #work";
        let list = List::parse(input).unwrap();
        assert_eq!(list.state, State::Todo);
        assert_eq!(list.title, "task with project");
        assert_eq!(list.due_date.0, Vec::<String>::new());
        assert_eq!(list.tags.0, vec!["#work"]);
        assert_eq!(list.priority, None);
    }

    #[test]
    fn test_task_with_priority() {
        let input = "- important task !high";
        let list = List::parse(input).unwrap();
        assert_eq!(list.state, State::Todo);
        assert_eq!(list.title, "important task");
        assert_eq!(list.due_date.0, Vec::<String>::new());
        assert_eq!(list.tags.0, Vec::<String>::new());
        assert_eq!(list.priority, Some(Priority::High));
    }

    #[test]
    fn test_task_with_all_components() {
        let input = "- scheduled task @2025-09-25 with project #work !high";
        let list = List::parse(input).unwrap();
        assert_eq!(list.state, State::Todo);
        assert_eq!(list.title, "scheduled task  with project");
        assert_eq!(list.due_date.0, vec!["@2025-09-25"]);
        assert_eq!(list.tags.0, vec!["#work"]);
        assert_eq!(list.priority, Some(Priority::High));
    }

    #[test]
    fn test_completed_task() {
        let input = "x completed task";
        let list = List::parse(input).unwrap();
        assert_eq!(list.state, State::Completed);
        assert_eq!(list.title, "completed task");
        assert_eq!(list.due_date.0, Vec::<String>::new());
        assert_eq!(list.tags.0, Vec::<String>::new());
        assert_eq!(list.priority, None);
    }

    #[test]
    fn test_in_progress_task() {
        let input = "> in progress task";
        let list = List::parse(input).unwrap();
        assert_eq!(list.state, State::InProgress);
        assert_eq!(list.title, "in progress task");
        assert_eq!(list.due_date.0, Vec::<String>::new());
        assert_eq!(list.tags.0, Vec::<String>::new());
        assert_eq!(list.priority, None);
    }

    #[test]
    fn test_quoted_tag() {
        let input = "- task with #\"tag with spaces\"";
        let list = List::parse(input).unwrap();
        assert_eq!(list.state, State::Todo);
        assert_eq!(list.title, "task with");
        assert_eq!(list.due_date.0, Vec::<String>::new());
        assert_eq!(list.tags.0, vec!["#\"tag with spaces\""]);
        assert_eq!(list.priority, None);
    }

    #[test]
    fn test_multiple_due_dates_and_tags() {
        let input = "- task @2025-09-25 @2025-10-01 #work #urgent";
        let list = List::parse(input).unwrap();
        assert_eq!(list.state, State::Todo);
        assert_eq!(list.title, "task");
        assert_eq!(list.due_date.0, vec!["@2025-09-25", "@2025-10-01"]);
        assert_eq!(list.tags.0, vec!["#work", "#urgent"]);
        assert_eq!(list.priority, None);
    }

    #[test]
    fn test_empty_title_error() {
        let input = "- ";
        let result = List::parse(input);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err().to_string(), "task must have a title");
    }

    #[test]
    fn test_only_state_error() {
        let input = "-";
        let result = List::parse(input);
        assert!(result.is_err());
    }

    #[test]
    fn test_trimming() {
        let input = "  -   trimmed task   ";
        let list = List::parse(input).unwrap();
        assert_eq!(list.state, State::Todo);
        assert_eq!(list.title, "trimmed task");
    }

    #[test]
    fn test_moved_task() {
        let input = ">> migrated task";
        let list = List::parse(input).unwrap();
        assert_eq!(list.state, State::Moved);
        assert_eq!(list.title, "migrated task");
    }

    #[test]
    fn test_priority_mid_sentence() {
        let input = "- something !high important";
        let list = List::parse(input).unwrap();
        assert_eq!(list.priority, Some(Priority::High));
        assert_eq!(list.title, "something  important");
    }

    #[test]
    fn test_quoted_tag_with_symbols() {
        let input = "- task #\"tag-with-dash_and123\"";
        let list = List::parse(input).unwrap();
        assert_eq!(list.tags.0, vec!["#\"tag-with-dash_and123\""]);
    }

    #[test]
    fn test_multiple_priorities_error() {
        let input = "- bad task !low !high";
        let result = List::parse(input);
        assert!(result.is_ok()); // or `is_err()` depending on what you want
    }
}
