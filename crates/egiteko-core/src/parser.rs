use crate::task::Task;

#[derive(Debug)]
pub enum ParseError {
    InvalidCheckbox,
    EmptyTitle,
    InvalidEstimate,
    InvalidPriority,
    InvalidIndentation,
}

#[derive(Debug)]
pub enum ParsedLine {
    Heading{
        level: usize,
        text: String,
    },
    Task{
        indent: usize,
        task: Task,
    }
}


pub fn parse(markdown: &str){
    for (number, line) in markdown.lines().enumerate() {
        match parse_line(line) {
            Ok(Some(ParsedLine::Heading { level, text })) => {
                println!("Header #{level}: {text}");
            }
            Ok(Some(ParsedLine::Task { indent, task })) => {
                println!("Task #{indent}: {} ({})", task.title, task.completed);
            }
            Ok(None) => {}
            Err(e) => eprintln!("line {}: {e:?}", number + 1),
        }
    }
}

pub fn parse_line(line: &str) -> Result<Option<ParsedLine>, ParseError> {
    let mut indent: usize = 0;
    for c in line.chars() {
        match c {
            ' ' => indent += 1,
            '\t' => return Err(ParseError::InvalidIndentation),
            _ => break,
        }
    }
    let line = line.trim();
    if line.is_empty() { return Ok(None) };

    if let Some(parsed) = parse_checkbox(line, indent)? {
        return Ok(Some(parsed));
    }
    Ok(None)
    //parse_heading(line)

}

fn parse_checkbox(line: &str, indent: usize) -> Result<Option<ParsedLine>, ParseError> {
    let Some(rest) = line.strip_prefix("- [") else {
        return Ok(None);
    };

    let (done, rest) = if let Some(rest) = rest.strip_prefix(" ]") {
        (false, rest)
    } else if let Some(rest) = rest.strip_prefix("x]").or_else(|| rest.strip_prefix("X]")) {
        (true, rest)
    } else if rest.starts_with(']') {
        return Err(ParseError::InvalidCheckbox); // "- []"
    } else {
        return Ok(None); // "- [a link](url)"
    };

    if rest.is_empty() {
        return Err(ParseError::EmptyTitle);
    }
    let Some(title) = rest.strip_prefix(' ') else {
        return Err(ParseError::InvalidCheckbox); // "- [ ]title"
    };

    let task = parse_task(title, done)?;
    let parsed = ParsedLine::Task { indent, task };
    Ok(Some(parsed))
}

fn parse_heading(line: &str) -> Result<Option<ParsedLine>, ParseError> {
    todo!()

}

fn parse_task(line: &str, done: bool) -> Result<Task, ParseError> {

    let task = Task::new(line.to_string(), done);
    return Ok(task);
}

