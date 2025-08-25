use std::str::FromStr;

pub mod cat;
pub mod cd;
pub mod cp;
pub mod echo;
pub mod exit;
pub mod ls;
pub mod mkdir;
pub mod mv;
pub mod pwd;
pub mod rm;

use crate::args::*;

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
    Empty,
}
//TODO : ctrl+d
// sort ls
impl FromStr for Command {
    type Err = String;
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let args = Input::new(String::from(input));

        // println!("{:?}", args);
        // if there is no command
        if args.command.is_empty() {
            return Ok(Command::Empty);
        }

        match args.command.as_str() {
            "exit" => Ok(Command::Exit),
            "pwd" => Ok(Command::Pwd),
            "ls" => Ok(Command::Ls(args.args)),
            "cat" => Ok(Command::Cat(args.args)),
            "echo" => {
                if args.args.len() != 0 {
                    Ok(Command::Echo(args.args))
                } else {
                    Err(format!("echo command requires an argument"))
                }
            }

            "cd" => Ok(Command::Cd(args.args)),

            "cp" => {
                if args.args.len() >= 2 {
                    Ok(Command::Cp(args.args))
                } else {
                    Err(format!(
                        "cp command requires at least 2 arguments src path and sitination path"
                    ))
                }
            }
            "rm" => {
                if args.args.len() != 0 {
                    Ok(Command::Rm(args.args))
                } else {
                    Err(format!("rm command requires at least one argument"))
                }
            }
            "mv" => {
                if args.args.len() >= 2 {
                    Ok(Command::Mv(args.args))
                } else {
                    Err(format!(
                        "mv command requires at least 2 arguments src path and sitination path"
                    ))
                }
            }
            "mkdir" => {
                if args.args.len() != 0 {
                    Ok(Command::Mkdir(args.args))
                } else {
                    Err(format!("mkdir command requires an argument"))
                }
            }
            _ => Err(format!("Command '{}' not found", args.command)),
        }
    }
}
