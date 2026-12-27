use std::io::ErrorKind;
use egiteko_core::io::get_todo;
use egiteko_core::parser::parse;


fn main() {
    match get_todo() {
        Ok(contents) => {
            parse(&contents);
        },
        Err(err) => match err.kind() {
            ErrorKind::PermissionDenied => {
                eprintln!("No permission to read or create TODO.md: {err}")
            }
            ErrorKind::InvalidData => eprintln!("TODO.md isn't valid UTF-8"),
            _ => eprintln!("Couldn't open TODO.md: {err}"),
        },
    }
}
