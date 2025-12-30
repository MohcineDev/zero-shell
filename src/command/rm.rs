use std::path::PathBuf;

// Removes files or directories based on arguments
pub fn rm(args: &Vec<String>) {
    // Check if arguments are provided
    if args.is_empty() {
        println!("rm: missing operand");
        return;
    }

    let mut recursive = false; // Flag for recursive removal
    let mut operands = Vec::new(); // Files/dirs to remove

    // Parse options and operands
    for arg in args {
        if arg.starts_with("-") {
            if arg != "-r" {
                println!("rm: invalid option -- {:?}", arg); // Handle invalid options
                return;
            } else if arg == "-r" {
                recursive = true; // Enable recursive removal
                continue;
            }
        } else {
            operands.push(arg); // Add operand (file/dir) to list
        }
    }

    // If no files/dirs to remove, print error
    if operands.is_empty() {
        println!("rm: missing operand");
        return;
    }

    // Handle recursive removal
    if recursive {
        for arg in operands {
            // Skip dangerous directories
            if arg == "." || arg == ".." || arg == "./" || arg == "../" {
                eprintln!("rm refusing to remove '.' or '..' directory: skipping '.'");
                continue;
            }

            let path = PathBuf::from(arg);
            let is_dir = path.is_dir();
            let is_file = path.is_file();

            // Get metadata of the path
            let metadata = match std::fs::symlink_metadata(&path) {
                Ok(v) => v,
                Err(_) => {
                    eprintln!(
                        "rm: can't remove '{}': No such file or directory",
                        path.display()
                    );
                    continue;
                }
            };

            // Handle symlink removal
            if metadata.file_type().is_symlink() {
                match std::fs::remove_file(&path) {
                    Ok(_) => continue,
                    Err(er) => {
                        eprintln!("rm: failed to remove '{}': {}", arg, er);
                    }
                }
            }

            // Handle file or directory removal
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
                eprintln!("rm: cannot remove '{}': No such file or directory", arg);
            }
        }
    } else {
        // Handle non-recursive removal
        for arg in operands {
            let path = PathBuf::from(arg);
            let is_dir = path.is_dir();
            let is_file = path.is_file();

            let metadata = match std::fs::symlink_metadata(&path) {
                Ok(v) => v,
                Err(_) => {
                    eprintln!(
                        "rm: can't remove '{}': No such file or directory",
                        path.display()
                    );
                    continue;
                }
            };

            // Handle symlink removal
            if metadata.file_type().is_symlink() {
                match std::fs::remove_file(&path) {
                    Ok(_) => continue,
                    Err(er) => {
                        eprintln!("rm: failed to remove '{}': {}", arg, er);
                    }
                }
            }

            // Handle directory and file removal
            if is_dir {
                eprintln!("rm: cannot remove '{}': Is a directory", arg);
            } else if is_file {
                if let Err(err) = std::fs::remove_file(&path) {
                    eprintln!("rm: failed to remove '{}
