//mod ls;
// use ls::handle_ls;
use std::io::{self, Write};
use std::str::FromStr;
enum Commands {
    Echo,
    Cd,
    Pwd,
    Exit,
    Ls,
}
impl FromStr for Commands {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "echo" => Ok(Commands::Echo),
            "cd" => Ok(Commands::Cd),
            "pwd" => Ok(Commands::Pwd),
            "exit" => Ok(Commands::Exit),
            "ls" => Ok(Commands::Ls),
            _ => Err(()),
        }
    }
}
struct Cmd {
    command: String,
    args: Vec<String>,
}
fn main() {
    //  let args :Vec<String> = env::args().collect();

    //  println!("args : {:?}", args);
    loop {
        let mut input = String::new();
        print!("$ ");
        io::stdout().flush().unwrap();

        //handle input
        match io::stdin().read_line(&mut input) {
            Ok(_) => {
                print!("{}", input);
                if let Some(cmd) = parse_input(input) {
                    process_cmd(cmd);
                }
            }
            Err(err) => {
                //writes to stderr instead of stdout like println
                eprintln!("Error reading input :  {}", err);
                break;
            }
        }
    }
}

fn parse_input(input: String) -> Option<Cmd> {
    let mut input_splited: Vec<String> = input.split_whitespace().map(|s| s.to_string()).collect();

    if input_splited.is_empty() {
        return None;
    }

    let cmd = Cmd {
        command: input_splited.remove(0),
        args: input_splited,
    };
    Some(cmd)
}

// --the dispatcher
fn process_cmd(cmd: Cmd) {
    match Commands::from_str(&cmd.command) {
        Ok(Commands::Exit) => handle_exit(),
        Ok(Commands::Echo) => handle_echo(&cmd.args),
        Ok(Commands::Cd) => handle_cd(&cmd.args),
        Ok(Commands::Pwd) => handle_pwd(&cmd.args),
   //     Ok(Commands::Ls) => handle_ls(&cmd.args),
        _ => {
            println!("Command '{}' not found", cmd.command);
        }
    }
}

fn handle_exit() {
    std::process::exit(0);
}

// improve later
fn handle_echo(args: &Vec<String>) {
    let to_print = args.join(" ");

    //remove the "
    println!("{}", to_print.trim_matches('"'));
}
fn handle_cd(args: &Vec<String>) {

    println!("000 : {:?}", args.get(0));

    let target = args.get(0).map(|s| s.as_str()).unwrap_or("/");

    if let Err(err) = std::env::set_current_dir(target) {
        eprintln!("cd : {} {}", target, err);
    }
}

fn handle_pwd(_args: &Vec<String>) {
    match std::env::current_dir() {
        Ok(p) => {
            if let Some(path) = p.to_str() {
                println!("{}", path);
            }
        }
        Err(err) => eprintln!("pwd error {}", err),
    }
}



// -------- test
#[cfg(test)]
mod unitetest_parse_input {
    use super::*;

    #[test] // label the funciton as test to the compiler
    #[ignore]
    fn empty_cmd() {
        assert_eq!("", parse_input("input".to_string()).unwrap().command)
    }

    #[test]
    fn test_commande() {
        assert_eq!("test", parse_input("test".to_string()).unwrap().command)
    }
    #[test]
    fn no_args() {
        assert_eq!(0, parse_input("test".to_string()).unwrap().args.len())
    }
    #[test]
    fn one_arg() {
        assert_eq!(1, parse_input("test one".to_string()).unwrap().args.len())
    }
    #[test]
    fn multi_args() {
        assert_eq!(
            3,
            parse_input("test one two three".to_string())
                .unwrap()
                .args
                .len()
        )
    }
    #[test]
    #[ignore] // skip this  test
    fn quotes() {
        assert_eq!(
            2,
            parse_input("test \"one two\" three".to_string())
                .unwrap()
                .args
                .len()
        )
    }
}
