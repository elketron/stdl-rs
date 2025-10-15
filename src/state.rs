use crate::utils::input_strip;

#[derive(Debug, Clone, PartialEq)]
pub enum State {
    Todo,       // -
    Completed,  // x
    Dropped,    // ~
    InProgress, // >
    Moved,      // >>
}

impl State {
    pub fn parse(input: &str) -> Result<(State, String), Box<dyn std::error::Error>> {
        let (marker, rest) = input_strip(&[">>", "-", "x", "~", ">"], input, true)?;

        let state = match marker {
            ">>" => State::Moved,
            "-" => State::Todo,
            "x" => State::Completed,
            "~" => State::Dropped,
            ">" => State::InProgress,
            _ => unreachable!(), // already validated
        };

        Ok((state, rest))
    }
}
