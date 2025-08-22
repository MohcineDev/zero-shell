pub fn pwd() {
    match std::env::current_dir() {
        Ok(current_dir) => {
            println!("{}", current_dir.display().to_string());
        }
        Err(_) => print!("Error: Error getting the curent directory"),
    }
}
