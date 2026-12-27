use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

pub fn get_todo() -> io::Result<String> {
    let path = Path::new("TODO.md");


    match fs::read_to_string(&path) {
        Ok(contents) => Ok(contents),
        Err(err) if err.kind() == ErrorKind::NotFound => {
            //TODO: Maybe only in "egiteko init"
            fs::File::create_new(&path)?;
            Ok(String::new())
        }
        Err(err) => Err(err),
    }
}