use std::path::PathBuf;

pub fn rm(args: &Vec<String>) {
    // /may be later handle multiple files

    if args.is_empty() {
        println!("rm: missing operand");
        return;
    }
    let mut recursive = false;
    let mut operands = Vec::new();

    for arg in args {
        println!("arg : {}", arg);
        if arg.starts_with("-") {
            if arg != "-r" {
                println!("rm: invalid option -- {:?}", arg);
                return;
            } else if arg == "-r" {
                recursive = true;
                continue;
            }
        } else {
            operands.push(arg);
        }
    }
    if operands.is_empty() {
        println!("rm: missing operand");
        return;
    } 
    if recursive {
        for arg in operands {
            if arg == "." || arg == ".." {
                eprintln!("rm refusing to remove '.' or '..' directory: skipping '.'");
                continue;
            }
            let path = PathBuf::from(arg);
            //Returns true if the path exists on disk and is pointing at a directory.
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
                //In shells, errors should always go to stderr
                eprintln!("rm: cannot remove '{}': No such file or directory", arg);
            }
        }
    } else {
        //without -r
        for arg in operands {
            let path = PathBuf::from(arg);
            let is_dir = path.is_dir();
            let is_file = path.is_file();

            if is_dir { 
                eprintln!("rm: cannot remove '{}': Is a directory", arg);
            } else if is_file {
                if let Err(err) = std::fs::remove_file(&path) {
                    eprintln!("rm: failed to remove '{}': {}", arg, err);
                }
            } else {
                //if !is_dir && !is_file {
                eprintln!("rm: cannot remove '{}': No such file or directory", arg);
            }
        }
    }
}
