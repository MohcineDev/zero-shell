use crate::helpers::get_current_dir;
use std::env;

pub fn cd(args: &Vec<String>) {
    if args.len() > 1 {
        eprintln!("cd : accept only one arg");
        return;
    }
    // let mut prev_location: Option<String> = None;
    let dist = args.get(0).map(|s| s.trim());

    let curr = get_current_dir();
    println!("{}", curr);
    let default = env::var("HOME").unwrap_or("/home".to_string());

    let target = match dist {
        None => default,
        Some("-") => match env::var("OLDPWD") {
            Ok(v) => v,
            Err(_) => default,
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
        Ok(_) => unsafe {
            env::set_var("OLDPWD", curr);
            env::set_var("PWD", target);
        },
        Err(er) => {
            eprintln!("cd : {} {}", target, er);
        }
    }
}
