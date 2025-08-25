use std::io::{self, Write};

pub mod command;
pub use command::*;

pub use command::cat::*;
pub use command::cd::*;
pub use command::cp::*;
pub use command::echo::*;
pub use command::exit::*;
pub use command::ls::*;
pub use command::mkdir::*;
pub use command::mv::*;
pub use command::pwd::*;
pub use command::rm::*;

pub mod args;
pub use args::*;

pub mod helpers;
pub use helpers::*;

pub fn print_propmt() {
    match std::env::current_dir() {
        Ok(current_dir) => {
            let path = current_dir.display().to_string();
            let path_parts: Vec<&str> = path.split("/").collect();
            print!("~{} $ ", path_parts[path_parts.len() - 1]);
        }
        Err(_) => print!("Error: Failed to print propmt"),
    }

    io::stdout().flush().unwrap();
}

pub fn print_welcome_msg() {
    println!("{} ", "Welcome to 0-shell");
}

pub fn read_input() -> String {
    let mut input: String = String::new();
    let mut open_quote: Option<char> = None;

    loop {
        // if !input.is_empty() {
        //     print!("dquote> ");
        // }
        match open_quote {
            Some('"' | '\'') => print!("> "), // bash
            // Some('\'') => print!("quote> "),
            _ => print_propmt(),
        }

        io::stdout().flush().unwrap();
        let mut line = String::new();

        
        //ctrl+D
        match io::stdin().read_line(&mut line) {
            Ok(0) => { // read nothing
                println!("");
                exit(); 
            }
            Ok(_) => {}
            Err(err) => {
                eprintln!("Error: reading input :  {}", err);
            }
        }
        input.push_str(&line);

        // let quote_c = input.chars().filter(|&s| s == '"').count();
        for c in line.chars() {
            match (open_quote, c) {
                (None, '"' | '\'') => open_quote = Some(c),
                (Some(q), ch) if ch == q => open_quote = None,
                _ => {}
            }
        }

        if open_quote.is_none() {
            break;
        }
        // if quote_c % 2 == 0 {
        //     break;
        // }
    }

    input
}

pub fn process_command(input: &str) {
    let command = input.parse::<Command>();

    // println!("command: {:?}", command);

    match command {
        Ok(Command::Pwd) => _ = pwd(0),
        Ok(Command::Exit) => exit(),
        Ok(Command::Rm(paths)) => rm(&paths),
        Ok(Command::Mv(paths)) => mv(&paths[0..paths.len() - 1], &paths[paths.len() - 1]),
        Ok(Command::Mkdir(paths)) => mkdir(paths),
        Ok(Command::Cp(paths)) => cp(&paths[0..paths.len() - 1], &paths[paths.len() - 1]),
        Ok(Command::Echo(args)) => echo(&args),
        Ok(Command::Cat(args)) => cat(&args[0]),
        Ok(Command::Cd(args)) => cd(&args),
        // Ok(Command::Ls(args)) => ls(&args),
        Ok(Command::Ls(args)) => ls(&args),
        Ok(Command::Empty) => {}

        Err(err) => println!("Error: {}", err),
    }
}
