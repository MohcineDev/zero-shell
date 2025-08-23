use std::path::PathBuf;

pub fn rm(args: &Vec<String>) {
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
