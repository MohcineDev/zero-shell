use std::io::{self, Write, stdin, stdout};
use std::str::FromStr;

enum Commands {
    Echo,
    Cd,
    Pwd,
    Exit,
}
impl FromStr for Commands {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "echo" => Ok(Commands::Echo),
            "cd" => Ok(Commands::Cd),
            "pwd" => Ok(Commands::Pwd),
            "exit" => Ok(Commands::Exit),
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
                print!("{0}", input);
                let cmd = parse_input(input);
                process_cmd(cmd);
            }
            Err(err) => {
                //writes to stderr instead of stdout like println
                eprintln!("Error reading input :  {}", err);
                break;
            }
        }
    }
}

fn parse_input(input: String) -> Cmd {
    let mut input_splited: Vec<String> = input.split_whitespace().map(|s| s.to_string()).collect();

    let cmd = Cmd {
        command: input_splited.remove(0),
        args: input_splited,
    };
    cmd
}

// --the dispatcher
fn process_cmd(cmd: Cmd) {
    match Commands::from_str(&cmd.command) {
        Ok(Commands::Exit) => handle_exit(),
        Ok(Commands::Echo) => handle_echo(&cmd.args),
        Ok(Commands::Cd) => handle_cd(&cmd.args),
        Ok(Commands::Pwd) => handle_pwd(&cmd.args),
        _ => {
            println!("Commande not found");
        }
    }
}

fn handle_exit() {
    std::process::exit(0);
}
fn handle_echo(args: &Vec<String>) {
    let to_print = args.join(" ");

    //remove the "
    println!("{}", to_print.trim_matches('"'));
}
fn handle_cd(args: &Vec<String>) {
    println!("{}", args.join(" "));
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
        assert_eq!("", parse_input("input".to_string()).command)
    }

    #[test]
    fn test_commande() {
        assert_eq!("test", parse_input("test".to_string()).command)
    }
    #[test]
    fn no_args() {
        assert_eq!(0, parse_input("test".to_string()).args.len())
    }
    #[test]
    fn one_arg() {
        assert_eq!(1, parse_input("test one".to_string()).args.len())
    }
    #[test]
    fn multi_args() {
        assert_eq!(3, parse_input("test one two three".to_string()).args.len())
    }
    #[test]
    #[ignore] // skip this  test
    fn quotes() {
        assert_eq!(
            2,
            parse_input("test \"one two\" three".to_string()).args.len()
        )
    }
}
