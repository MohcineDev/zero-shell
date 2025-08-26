use std::io::stderr;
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

pub fn print_propmt(propmt: &str) {
    print!("{}", propmt);
    io::stdout().flush().unwrap();
}

//cargo run | ls // ls doesn't need the msg so it cloes the pipe when shell try to print to stdout with no pipe it panics
//check the result if errr just exit like what a real shel does
pub fn safe_println(msg: &str) {
    if writeln!(io::stdout(), "{}", msg).is_err() {
        // stdout is closed (e.g. pipe broken)
        let _ = writeln!(stderr(), "0-shell: broken pipe ");
        std::process::exit(0);
    }
}

pub fn print_welcome_msg() {
    //  println!("{} ", "Welcome to 0-shell");
    safe_println("Welcome to 0-shell")
}

pub fn read_input() -> String {
    let mut input: String = String::new();
    let mut open_quote: Option<char> = None;

    loop {
        match open_quote {
            Some('"' | '\'') => print_propmt("> "), // bash
            // Some('\'') => print!("quote> "),
            _ => print_propmt(&format!("~{} $ ", current_dir_name())),
        }

        let mut line = String::new();

        match get_input(&mut line) {
            Ok(s) => {
                input.push_str(&s);
            }
            Err(e) => {
                if e == "EOF" {
                    exit();
                    break;
                } else {
                    println!("{}", e);
                }
            }
        }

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
    if input.trim().is_empty() {
        return;
    }

    let command = input.parse::<Command>();

    // println!("command: {:?}", command);

    match command {
        Ok(Command::Pwd) => pwd(),
        Ok(Command::Exit) => exit(),
        Ok(Command::Rm(paths)) => rm(&paths),
        Ok(Command::Mv(paths)) => mv(&paths[0..paths.len() - 1], &paths[paths.len() - 1]),
        Ok(Command::Mkdir(paths)) => mkdir(paths),
        Ok(Command::Cp(paths)) => cp(&paths[0..paths.len() - 1], &paths[paths.len() - 1]),
        Ok(Command::Echo(args)) => echo(&args),
        Ok(Command::Cat(paths)) => cat(&paths),
        Ok(Command::Cd(args)) => cd(&args),
        // Ok(Command::Ls(args)) => (),
        Ok(Command::Ls(args)) => ls(&args),
        // Ok(Command::Empty) => {}
        Err(err) => println!("Error: {}", err),
    }
}
