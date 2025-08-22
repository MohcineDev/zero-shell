use std::env;
use std::path::Path;

pub fn cd(path: &str) {
    let new_dir = Path::new(path);
    match env::set_current_dir(new_dir) {
        Ok(_) => println!("Switched to {:?}", new_dir),
        Err(_) => print!("Error: switching to {:?}", new_dir),
    }
}
