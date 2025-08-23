use std::fs;
pub fn mkdir(paths: Vec<String>) {
    for path in paths {
        match fs::create_dir(&path) {
            Ok(dir) => println!("Directory {:?} created succesfully", dir),

            Err(_) => println!("Error: creating new directory"),
        }
    }
}
