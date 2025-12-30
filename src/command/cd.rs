use std::env;

use crate::helpers::get_current_dir;

// Changes the current working directory
pub fn cd(args: &Vec<String>) {
    if args.len() > 1 {
        eprintln!("cd: too many args");
        return;
    }
    let dist = args.get(0).map(|s| s.as_str());

    let curr = get_current_dir();
    let default = env::var("HOME").unwrap_or("/home".to_string());

    // Determine the target directory based on arguments or environment variables
    let target = match dist {
        None => default, // If no argument, use $HOME
        Some("-") => match env::var("OLDPWD") { // If "-" is provided, use OLDPWD
            Ok(v) => {
                println!("{}", v);
                v
            }
            Err(_) => default, // Fallback to $HOME if OLDPWD is not set
        }, 
        Some(target) => target.to_string(), // Use the provided target path
    };

    // Change to the target directory and update environment variables
    match env::set_current_dir(&target) {
        Ok(_) => {
            if let Ok(new_dir) = env::current_dir() {
                unsafe {
                    env::set_var("OLDPWD", curr); // Save the current directory as OLDPWD
                    env::set_var("PWD", new_dir.display().to_string()); // Update the current directory (PWD)
                }; 
            }
        }
        Err(er) => {
            eprintln!("cd: {} {}", target, er); // Print an error if unable to change directory
        }
    }
}
