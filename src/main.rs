use crate::{
    due_date::DueDate, header::Header, list::List, priority::Priority, section::Section,
    state::State, tags::Tags,
};

pub mod due_date;
mod header;
pub mod list;
pub mod priority;
pub mod section;
mod state;
pub mod tags;
pub mod utils;

fn main() {
    let file = r#"
[Write project proposal]
Draft the first version of the proposal for the new system.
This description can include **Markdown** for formatting, notes, or links.

---
- Outline main sections
- Gather references !low
x Draft introduction
> in progress task
~ dropped task
>> moved task
- scheduled task @2025-09-25
- task with project ref #project-name
- task with porject ref with spaces #"project name"
    "#;

    let split_sections = Section::split_sections(file);
    let sections = Section::parse(split_sections);

    if sections.is_err() {
        println!("{:#?}", sections.err());
        return;
    }

    println!("{:#?}", sections.unwrap());

    println!("Hello, world!");
}
