use std::hint;

use crate::utils::input_strip;

#[derive(Debug, Clone, PartialEq)]
pub enum Priority {
    Low,    // !low
    Medium, // !med
    High,   // !high
}

impl Priority {
    pub fn parse(input: &str) -> Result<(Priority, String), Box<dyn std::error::Error>> {
        let (marker, rest) = input_strip(&["!low", "!med", "!high"], input, false)?;

        let priority = match marker {
            "!low" => Priority::Low,
            "!med" => Priority::Medium,
            "!high" => Priority::High,
            _ => unreachable!(),
        };

        Ok((priority, rest))
    }
}
