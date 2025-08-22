use std::fs;
use std::path::Path;

pub fn rm(paths: Vec<String>) {
    for path in paths {
        let p = Path::new(path.trim());
        if p.is_dir() {
            match fs::remove_dir(path.trim()) {
                Ok(()) => println!("{:?} removed succesfully", path),
                Err(err) => eprintln!("Error: {}", err),
            }
        } else {
            match fs::remove_file(path.trim()) {
                Ok(()) => println!("{:?} removed succesfully", path),
                Err(_) => println!("Error: No such file or directory"),
            }
        }
    }
}

// pub fn r_flag(_input: &str) {
//     todo!()
// }
