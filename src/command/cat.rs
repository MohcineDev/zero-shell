use std::fs;
use std::path::Path;

use crate::helpers::get_input;

// Function to read and display the contents of files
pub fn cat(paths: &Vec<String>) {
    if paths.len() == 0 {
        open_loop(); // If no paths are provided, start open_loop for interactive input
    }

    // Iterate over the provided paths
    for path in paths {
        if path.trim() == "-" || path.trim() == "--" {
            open_loop(); // Handle special case for "-" or "--"
            continue;
        }

        let p = Path::new(path.trim());

        // If the path is a directory, display an error
        if p.is_dir() {
            println!("Error: {:?} is not a valid file", p)
        } else {
            // Try reading the file content
            match fs::read_to_string(p) {
                Ok(content) => println!("{}", content), // Print file content
                Err(_) => println!("Error: {:?} No such file or directory", p), // Error if file not found
            }
        }
    }
}

// Function to handle interactive input when no valid file paths are provided
fn open_loop() {
    loop {
        let mut input = String::new();
        match get_input(&mut input) {
            Ok(s) => {
                print!("{}", s); // Print user input
            }
            Err(e) => {
                if e == "EOF" {
                    return; // Exit the loop on EOF
                } else {
                    println!("{}", e); // Print error if input fails
                }
            }
        }
    }
}
