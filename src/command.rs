use std::str::FromStr;

pub mod cat;
pub mod cd;
pub mod cp;
pub mod echo;
pub mod exit; 
pub mod mkdir;
pub mod mv;
pub mod pwd;
pub mod rm;
pub mod ls;

use crate::args::*;

// Enum for supported commands
#[derive(Debug)]
pub enum Command {
    Pwd,
    Exit,
    Ls(Vec<String>),
    Echo(Vec<String>),
    Cat(Vec<String>),
    Cd(Vec<String>),
    Mkdir(Vec<String>),
    Cp(Vec<String>),
    Rm(Vec<String>),
    Mv(Vec<String>),
}

impl FromStr for Command {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let args = Input::new(String::from(input)); // Parse input

        match args.command.as_str() {
            "exit" => Ok(Command::Exit),
            "pwd" => Ok(Command::Pwd),
            "ls" => Ok(Command::Ls(args.args)),
            "cat" => Ok(Command::Cat(args.args)),
            "echo" => Ok(Command::Echo(args.args)),
            "cd" => Ok(Command::Cd(args.args)),
            "cp" => {
                if args.args.len() >= 2 {
                    Ok(Command::Cp(args.args))
                } else {
                    Err("cp command requires at least 2 arguments".to_string())
                }
            }
            "rm" => {
                if !args.args.is_empty() {
                    Ok(Command::Rm(args.args))
                } else {
                    Err("rm command requires at least one argument".to_string())
                }
            }
            "mv" => {
                if args.args.len() >= 2 {
                    Ok(Command::Mv(args.args))
                } else {
                    Err("mv command requires at least 2 arguments".to_string())
                }
            }
            "mkdir" => {
                if !args.args.is_empty() {
                    Ok(Command::Mkdir(args.args))
                } else {
                    Err("mkdir command requires an argument".to_string())
                }
            }
            _ => Err(format!("Command '{}' not found", args.command)),
        }
    }
}
