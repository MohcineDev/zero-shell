use std::io::{self, Write, stdin, stdout};
use std::str::FromStr;

enum Commands {
    Echo,
    Cd,
    Pwd,
}
impl FromStr for Commands {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "echo" => Ok(Commands::Echo),
            "cd" => Ok(Commands::Cd),
            "pwd" => Ok(Commands::Pwd),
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
        print!("$ ");
        io::stdout().flush().unwrap();

        //handle input
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("failed");
        print!("{0}", input);

        parse_input(input);
    }
}

fn parse_input(input: String) -> Cmd {
    let mut input_splited: Vec<String> = input.split_whitespace().map(|s| s.to_string()).collect();
    println!("{:?}", input_splited);

    let cmd = Cmd {
        command: input_splited.remove(0),
        args: input_splited,
    };
    cmd
}

fn process_cmd(c: Cmd) -> i32 {
    match Commands::from_str(&c.command) {
        Ok(Commands::Echo) => handle_echo(&c.args),
        Ok(Commands::Cd) => handle_cd(&c.args),
        Ok(Commands::Pwd) => handle_pwd(&c.args),
        _ => {
            println!("Commande not found");
            1
        }
    }
}

fn handle_echo(args: &Vec<String>) -> i32 {
    println!("{}", args.join(" "));
    0
}
fn handle_cd(args: &Vec<String>) -> i32 {
    println!("{}", args.join(" "));
    0
}
fn handle_pwd(args: &Vec<String>) -> i32 {
    println!("{}", args.join(" "));
    0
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
