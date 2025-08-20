use std::io::{self, Write};
use std::{env, fs};

fn main() {
    // REPL loop
    loop {
        if let Err(e) = print_prompt() { eprintln!("prompt error: {e}"); }

        let mut line = String::new();
        if io::stdin().read_line(&mut line).is_err() { continue; }
        let line = line.trim();
        if line.is_empty() { continue; }

        // allow comments starting with '#'
        if line.starts_with('#') { continue; }

        // basic tokenization (whitespace only for now)
        let mut parts = line.split_whitespace();
        let cmd = match parts.next() {
            Some(c) => c,
            None => continue,
        };
        let args: Vec<&str> = parts.collect();

        // builtins only — no external binaries
        let status = dispatch(cmd, &args);
        if let Some(code) = status {
            // allow built-in to signal shell exit with a code
            std::process::exit(code);
        }
    }
}

fn print_prompt() -> io::Result<()> {
    let cwd = env::current_dir()?.display().to_string();
    print!("0sh:{}$ ", cwd);
    io::stdout().flush()
}

/// Dispatches to built-in commands. Returns Some(exit_code) if shell should exit.
fn dispatch(cmd: &str, args: &[&str]) -> Option<i32> {
    match cmd {
        "exit" => {
            let code = args.get(0).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
            Some(code)
        }
        "pwd" => { cmd_pwd(); None }
        "echo" => { cmd_echo(args); None }
        "cd" => { cmd_cd(args); None }
        "ls" => { cmd_ls(args); None }
        _ => {
            eprintln!("0sh: unknown builtin: {cmd}");
            None
        }
    }
}

fn cmd_pwd() {
    match env::current_dir() {
        Ok(p) => println!("{}", p.display()),
        Err(e) => eprintln!("pwd: {e}"),
    }
}

fn cmd_echo(args: &[&str]) {
    let mut no_newline = false;
    let mut start = 0;
    if let Some(first) = args.get(0) { if *first == "-n" { no_newline = true; start = 1; } }
    let out = args.iter().skip(start).copied().collect::<Vec<_>>().join(" ");
    if no_newline { print!("{}", out); io::stdout().flush().ok(); } else { println!("{}", out); }
}

fn cmd_cd(args: &[&str]) {
    let target = if let Some(path) = args.get(0) {
        expand_tilde(path)
    } else {
        env::var("HOME").unwrap_or_else(|_| String::from("/"))
    };
    if let Err(e) = env::set_current_dir(&target) {
        eprintln!("cd: {}: {}", target, e);
    }
}

fn expand_tilde(p: &str) -> String {
    if let Some(rest) = p.strip_prefix("~/") { if let Ok(home) = env::var("HOME") { return format!("{home}/{rest}"); } }
    if p == "~" { return env::var("HOME").unwrap_or_else(|_| String::from("/")); }
    p.to_string()
}

fn cmd_ls(args: &[&str]) {
    let path = args.get(0).copied().unwrap_or(".");
    match fs::read_dir(path) {
        Ok(read_dir) => {
            let mut names = Vec::new();
            for entry in read_dir {
                match entry {
                    Ok(e) => {
                        let name = e.file_name().to_string_lossy().to_string();
                        let ty = e.file_type();
                        let display = match ty {
                            Ok(t) if t.is_dir() => format!("{}/", name),
                            _ => name,
                        };
                        names.push(display);
                    }
                    Err(e) => eprintln!("ls: error reading entry: {e}"),
                }
            }
            names.sort();
            // simple column-ish output: space-separated
            if !names.is_empty() { println!("{}", names.join("  ")); }
        }
        Err(e) => eprintln!("ls: {}: {}", path, e),
    }
}
