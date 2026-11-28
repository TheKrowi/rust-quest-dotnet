use std::fs;

fn main() {
    match fs::read_to_string("this-file-does-not-exist.txt") {
        Ok(text) => println!("{} bytes", text.len()),
        Err(error) => println!("{:?}", error.kind()),
    }
}
