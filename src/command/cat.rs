use std::fs;
use std::path::Path;

pub fn cat(input: &str) {
    let path = Path::new(input.trim());
    if path.is_dir() {
        println!("Error: {:?} is not a valid file", input)
    } else if let Some(_) = path.extension() {
        match fs::read_to_string(input) {
            Ok(content) => println!("{}", content),
            Err(_) => println!("Error: No such file or directory"),
        }
    } else {
        println!("Error: {:?} no such file or directory", input)
    }
}
