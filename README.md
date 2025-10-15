# stdl-rs

A Rust implementation for parsing and processing STDL (Simple Task Description Language) documents. STDL is a lightweight markup language for organizing tasks, projects, and notes with support for due dates, tags, priorities, and task states.

## Features

- Parse STDL documents with sections, descriptions, and task lists
- Support for task states: Todo (-), Completed (x), In Progress (>), Dropped (~), Moved (>>)
- Due date parsing with @YYYY-MM-DD syntax
- Tag support with #tag or #"quoted tag" syntax
- Priority levels: !low, !med, !high
- Hierarchical document structure with headers and sections

## STDL File Format

STDL files use a simple text-based format:

```
[Section Header]
Description text here.
Can span multiple lines with **Markdown** formatting.

---
- Task description
x Completed task
> In progress task @2025-09-25 #urgent !high
- Another task #"tag with spaces"
```

### Syntax Elements

- **Headers**: `[Header Text]` - Define sections
- **Tasks**: Start with state markers:
  - `-` : Todo
  - `x` : Completed
  - `>` : In Progress
  - `~` : Dropped
  - `>>` : Moved
- **Due Dates**: `@YYYY-MM-DD` format
- **Tags**: `#tag` or `#"quoted tag"`
- **Priorities**: `!low`, `!med`, `!high`
- **Separator**: `---` separates description from tasks

## Installation

### Prerequisites

- Rust 1.70 or later

### Building

```bash
git clone <repository-url>
cd stdl-rs
cargo build --release
```

### Running

```bash
cargo run
```

## Usage

The tool parses STDL files and can be extended for various operations like validation, conversion, or reporting.

## Project Structure

- `src/main.rs` - Entry point and example usage
- `src/list.rs` - Task list parsing and representation
- `src/section.rs` - Section parsing with headers and descriptions
- `src/due_date.rs` - Due date extraction and parsing
- `src/tags.rs` - Tag parsing and handling
- `src/priority.rs` - Priority level parsing
- `src/state.rs` - Task state management
- `src/header.rs` - Header parsing
- `src/utils.rs` - Utility functions for string parsing

## Testing

Run tests with:

```bash
cargo test
```

## Contributing

Contributions are welcome! Please feel free to submit issues and pull requests.

## License

This project is open source. See LICENSE file for details.