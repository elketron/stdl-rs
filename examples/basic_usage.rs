use stdl::section::Section;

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
- task with project ref with spaces #"project name"
    "#;

    let split_sections = Section::split_sections(file);
    let sections = Section::parse(split_sections);

    match sections {
        Ok(sections) => {
            println!("Parsed sections:");
            for section in sections {
                println!("{:#?}", section);
            }
        }
        Err(e) => {
            eprintln!("Error parsing sections: {:#?}", e);
        }
    }
}