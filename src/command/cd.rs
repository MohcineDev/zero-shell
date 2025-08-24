use crate::helpers::get_current_dir;
use std::env;

pub fn cd(args: &Vec<String>) {
    if args.len() > 1 {
        eprintln!("cd: too many args");
        return;
    }
    println!("args : {:?}", args);
    // let mut prev_location: Option<String> = None;
    let dist = args.get(0).map(|s| s.trim());

    let curr = get_current_dir();
    println!("{}", curr);
    let default = env::var("HOME").unwrap_or("/home".to_string());

    let target = match dist {
        None => default,
        // check the var OLDPWD if there isa previous path
        Some("-") => match env::var("OLDPWD") {
            Ok(v) => {
                println!("{}", v);
                v
            }
            Err(_) => default,
            //cd: OLDPWD not set
        },
        Some(target) if target.starts_with("~") => {
            let home = default;
            if target == "~" {
                home
            } else {
                format!("{}{}", home, &target[1..])
            }
        }
        Some(target) => target.to_string(),
    };
    //get current

    // let curr = env::current_dir()?.to_string_lossy().into_owned();

    match env::set_current_dir(&target) {
        Ok(_) => {
            if let Ok(new_dir) = env::current_dir() {
                unsafe {
                    env::set_var("OLDPWD", curr);
                    env::set_var("PWD", new_dir.display().to_string());
                };//to_string_lossy : if contains invalid UTF-8 bytes, it replaces those bad parts with the Unicode replacement character
            }
        }
        Err(er) => {
            eprintln!("cd: {} {}", target, er);
        }
    }
}
