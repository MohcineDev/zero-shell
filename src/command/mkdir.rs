use std::fs;
pub fn mkdir(paths: &Vec<String>) {
    for path in paths {
        match fs::create_dir(&path.trim()) {
            Ok(_) => println!("Directory {:?} created succesfully", path.trim()),
            Err(err) => println!("Error: creating new directory: {}", err),
        }
    }
}
