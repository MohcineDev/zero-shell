use std::fs;
use std::path::Path;

use crate::helpers::get_input;

pub fn cat(paths: &Vec<String>) {
    if paths.len() == 0 {
        open_loop();
    }

    for path in paths {
        if path.trim() == "-" || path.trim() == "--" {
            open_loop();
            continue;
        }

        let p = Path::new(path.trim());

        if p.is_dir() {
            println!("Error: {:?} is not a valid file", p)
        } else {
            match fs::read_to_string(p) {
                Ok(content) => println!("{}", content),
                Err(_) => println!("Error: {:?} No such file or directory", p),
            }
        }
    }
}

fn open_loop() {
    loop {
        let mut input = String::new();
        match get_input(&mut input) {
            Ok(s) => {
                print!("{}", s);
            }
            Err(e) => {
                if e == "EOF" {
                    return;
                } else {
                    println!("{}", e);
                }
            }
        }
    }
}
