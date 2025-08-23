mod ls;
use ls::handle_ls;
use std::io::{self, Write};
use std::path::PathBuf;
use std::str::FromStr;
enum Commands {
    Echo,
    Cd,
    Pwd,
    Exit,
    Ls,
    Rm,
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
            "rm" => Ok(Commands::Rm),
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

        let mut path = "";

        // match std::env::current_dir() {
        //     Ok(p) => {
        //         if let Some(z) = p.to_str() {
        //             path = z
        //         }
        //     }
        //     //if something happend deleting directory moving
        //     Err(err) => eprintln!("pwd error {}", err),
        // }
        print!("$ ");
        //Flushes this output stream, ensuring that all intermediately buffered contents reach their destination.
        io::stdout().flush().unwrap();

        //handle input
        match io::stdin().read_line(&mut input) {
            Ok(_) => {
                input = input.trim_end().to_string();

                if let Some(cmd) = parse_input(input) {
                    process_cmd(cmd);
                } else {
                    println!("syntax error");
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
    // let mut input_splited: Vec<String> = input.split_whitespace().map(|s| s.to_string()).collect();

    // if input_splited.is_empty() {
    //     return None;
    // }
    // let cmd = input_splited.remove(0);
    // let mut args: Vec<String> = Vec::new();
    // for a in &input_splited {
    //     if a.starts_with("\"") && !a.ends_with("\"") || !a.starts_with("\"") && a.ends_with("\"") {
    //         return None;
    //     } else if a.starts_with("\"") && a.ends_with("\"") {
    //         args.push(a.trim_matches('"').to_string());
    //     } else {
    //         args.push(a.trim_matches('"').to_string());
    //     }
    // }
    // println!("args : {:?} {}", args, cmd);
    // let cmd = Cmd { command: cmd, args };
    // Some(cmd)

    let mut args: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;

    for c in input.chars() {
        match c {
            '"' => {
                in_quotes = !in_quotes;
            }
            ' ' | '\t' if !in_quotes => {
                if !current.is_empty() {
                    args.push(current.clone());
                    current.clear();
                }
            }
            _ => {
                current.push(c);
            }
        }
    }

    if in_quotes {
        // still open quote
        return None;
    }
    if !current.is_empty() {
        args.push(current);
    }

    if args.is_empty() {
        return None;
    }
    let cmd = args.remove(0);
    Some(Cmd { command: cmd, args })
}

// --the dispatcher
fn process_cmd(cmd: Cmd) {
    match Commands::from_str(&cmd.command) {
        Ok(Commands::Exit) => handle_exit(),
        Ok(Commands::Echo) => handle_echo(&cmd.args),
        Ok(Commands::Cd) => handle_cd(&cmd.args),
        Ok(Commands::Pwd) => handle_pwd(),
        Ok(Commands::Ls) => handle_ls(&cmd.args),
        Ok(Commands::Rm) => handle_rm(&cmd.args),
        _ => {
            println!("----------- Command '{}' not found", cmd.command);
        }
    }
}

fn handle_exit() {
    std::process::exit(0);
    //    process::exit(0x0100);
}

// improve later
fn handle_echo(args: &Vec<String>) { 
    let output = args
        .into_iter()
        .map(|arg| arg.trim_matches(['\'', '\"']).to_owned())
        .collect::<Vec<String>>()
        .join(" ");

    println!("{}", output)
} 

fn handle_cd(args: &Vec<String>) {
    let target = args.get(0).map(|s| s.as_str()).unwrap_or("/home");

    if let Err(err) = std::env::set_current_dir(target) {
        eprintln!("cd : {} {}", target, err);
    }
}

/*
fn handle_pwd(_args: &Vec<String>) {
    match std::env::current_dir() {
        Ok(p) => {
            if let Some(path) = p.to_str() {
                println!("{}", path);
            }
        }
        //if something happend deleting directory moving
        Err(err) => eprintln!("pwd error {}", err),
    }
}
*/
pub fn handle_pwd() {
    match std::env::current_dir() {
        Ok(current_dir) => {
            println!("{}", current_dir.display().to_string());
        }
        Err(_) => print!("Error: Error getting the curent directory"),
    }
}


fn handle_rm(args: &Vec<String>) {
    // /may be later handle multiple files

    if args.len() == 0 {
        //is_empty()
        println!("rm: missing operand");
        return;
    }
    if args.len() >= 1 && args[0].starts_with("-") && args[0] != "-r" {
        println!("rm: invalid option -- {:?}", args[0]);
        return;
    } else {
        let recursive = args[0] == "-r";
        if recursive {
            // if only -r is provided with no file or fodler
            if args.len() == 1 {
                println!("rm: missing operand");
                return;
            } else {
                for arg in &args[1..] {
                    if arg == "." || arg == ".." {
                        eprintln!("rm refusing to remove '.' or '..' directory");
                        continue;
                    }
                    let path = PathBuf::from(arg);
                    let is_dir = path.is_dir();
                    let is_file = path.is_file();

                    if is_file {
                        if let Err(err) = std::fs::remove_file(&path) {
                            eprintln!("rm: failed to remove '{}': {}", arg, err);
                            continue;
                        }
                    } else if is_dir {
                        if let Err(er) = std::fs::remove_dir_all(path) {
                            eprintln!("rm: failed to remove '{}': {}", arg, er);
                        }
                    } else {
                        // !is_dir && !is_file
                        //In shells, errors should always go to stderr
                        eprintln!("rm: cannot remove '{}': No such file or directory", arg);
                    }
                }
            }
        } else {
            //without -r
            for arg in args {
                let path = PathBuf::from(arg);
                let is_dir = path.is_dir();
                let is_file = path.is_file();

                if is_dir {
                    // dir needs -r
                    eprintln!("rm: cannot remove '{}': Is a directory", arg);
                } else if is_file {
                    if let Err(err) = std::fs::remove_file(&path) {
                        eprintln!("rm: failed to remove '{}': {}", arg, err);
                        continue;
                    }

                    continue;
                } else {
                    //if !is_dir && !is_file {
                    eprintln!("rm: cannot remove '{}': No such file or directory", arg);
                }
            }
        }
    }
}

// -------- test
#[cfg(test)]
mod tests_rm {
    use super::*;
    use std::fs::{self, File};
    use std::path::PathBuf;
    //cargo test -- --test-threads=1 //disable parallelism
    fn setup_test_dir() -> PathBuf {
        let dir = PathBuf::from("test_tmp");
        if dir.exists() {
            fs::remove_dir_all(&dir).unwrap();
        }
        fs::create_dir(&dir).unwrap();
        dir
    }

    #[test]
    fn test_rm_file() {
        let dir = setup_test_dir();
        let file_path = dir.join("file.txt");

        File::create(&file_path).unwrap();
        assert!(file_path.exists());

        handle_rm(&vec![file_path.to_string_lossy().to_string()]);
        assert!(!file_path.exists());
    }

    #[test]
    fn test_rm_directory_without_r() {
        let dir = setup_test_dir();
        let subdir = dir.join("subdir");
        fs::create_dir(&subdir).unwrap();
        assert!(subdir.exists());

        // should NOT remove without -r
        handle_rm(&vec![subdir.to_string_lossy().to_string()]);
        assert!(subdir.exists());
    }

    #[test]
    fn test_rm_directory_with_r() {
        let dir = setup_test_dir();
        let subdir = dir.join("subdir");
        fs::create_dir(&subdir).unwrap();
        assert!(subdir.exists());

        // should remove with -r
        handle_rm(&vec![
            "-r".to_string(),
            subdir.to_string_lossy().to_string(),
        ]);
        assert!(!subdir.exists());
    }

    #[test]
    fn test_rm_non_existent_file() {
        let dir = setup_test_dir();
        let fake_file = dir.join("nofile.txt");

        // should not panic, just print error
        handle_rm(&vec![fake_file.to_string_lossy().to_string()]);
        assert!(!fake_file.exists());
    }
}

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
