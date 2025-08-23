pub fn pwd(flag: u8) -> String{
    match std::env::current_dir() {
        Ok(current_dir) => {
            if flag==0{

                println!("{}", current_dir.display().to_string());
            }
            current_dir.display().to_string()
        }
        Err(_) =>{
             print!("Error: Error getting the curent directory");
             "".to_string()
        },
    }
}
