// src/ls.rs
use chrono::{DateTime, Local};
use std::fs;
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::time::UNIX_EPOCH;

pub fn handle_ls(args: &Vec<String>) {
    let mut show_all = false; // -- -a
    let mut long_fmt = false; // -l

    //add *  for exec and  / for dir
    let mut classify = false; // -F
    let mut paths: Vec<&str> = Vec::new();

    /*

    -fal
    -fla
    -fllllla

    */
    // Parse flags
    for arg in args {
        if arg.starts_with("-") && arg != "-" {
            for ch in arg.chars().skip(1) {
                match ch {
                    'a' => show_all = true,
                    'l' => long_fmt = true,
                    'F' => classify = true,
                    _ => {
                        eprintln!("ls: invalid option -- '{}'", ch);
                        return;
                    }
                }
            }
        } else {
            paths.push(&arg);
        }
    }
    // no path use .
    if paths.is_empty() {
        paths.push("."); // current dir
    }
    for path in paths {
        //ls: invalid option -- '4'
        //Given a path, queries the file system to get information about a file, directory, etc
        let metadata = match fs::metadata(path) {
            Ok(m) => m,
            Err(err) => {
                eprintln!("ls: {}: {}", path, err);
                return;
            }
        };

        // // file
        if metadata.is_file() {
            if long_fmt {
                print_ls_info(path, &metadata, classify);
            } else {
                println!("{}", path);
            }
            continue;
        }
        // dir
        // Returns an iterator over the entries within a directory.
        let entries = match fs::read_dir(path) {
            Ok(e) => e,
            Err(err) => {
                eprintln!("ls: {}: {}", path, err);
                return;
            }
        };

        let mut list = Vec::new();
        let mut long_items: Vec<(String, fs::Metadata)> = Vec::new();

        /*
        ".", ".." Those two entries aren’t real directory entries on modern Unix-like filesystems — they’re “virtual” entries the kernel provides for navigation. The ls program prints them manually when -a is used.
         */

        for entry in entries {
            if let Ok(entry) = entry {
                let file_name = entry.file_name();
                let file_name_str = file_name.to_string_lossy();

                if !show_all && file_name_str.starts_with('.') {
                    continue;
                }

                let metadata = match entry.metadata() {
                    Ok(m) => m,
                    Err(_) => continue,
                };

                if long_fmt {
                    // push to sort
                    long_items.push((file_name_str.to_string(), metadata));
                    // print_ls_info(&file_name_str, &metadata, classify);
                } else {
                    let mut name = file_name_str.to_string();
                    if classify {
                        if metadata.is_dir() {
                            name.push('/');
                            //mode = permission
                            //0o755 → rwxr-xr-x
                            //0o644 → rw-r--r--

                            /*
                            0o001 → "others can execute"
                            0o010 → "group can execute"
                            0o100 → "owner can execute"
                                                         */
                            //0o111 → octal mask ---x--x--x → execute bits for user, group, others.
                            //bitwise & : compares each pair of corresponding bits from the two numbers.
                        } else if metadata.permissions().mode() & 0o111 != 0 {
                            //checks “does this file have any execute permissions (owner, group, or others)”
                            // /means there is an exec permission =+> it's an executalble file 755
                            name.push('*');
                        } else if metadata.file_type().is_symlink() {
                            name.push('@');
                        }
                    }
                    list.push(name);
                    // print!("{}", file_name_str)
                }
            }
        }
        if show_all && classify {
            list.push("./".to_string());
            list.push("../".to_string());
            if let Ok(meta) = std::fs::metadata(".") {
                long_items.push((".".to_string(), meta));
            }
            if let Ok(meta) = std::fs::metadata("..") {
                long_items.push(("..".to_string(), meta));
            }
        } else if show_all {
            list.push(".".to_string());
            list.push("..".to_string());
            if let Ok(meta) = std::fs::metadata(".") {
                long_items.push((".".to_string(), meta));
            }
            if let Ok(meta) = std::fs::metadata("..") {
                long_items.push(("..".to_string(), meta));
            }
        }

        if long_fmt {
            long_items.sort_by(|a, b| a.0.cmp(&b.0));
            for (n, m) in long_items {
                print_ls_info(&n, &m, classify);
            }
        } else {
            list.sort();
            print_entries(list);
        }
    }
}

use terminal_size::{Width, terminal_size};

fn print_entries(entries: Vec<String>) {
    // Get terminal width, fallback to 80 if unknown
    let term_width: usize = if let Some((Width(w), _)) = terminal_size() {
        w as usize
    } else {
        80
    };

    let mut line_len = 0;

    for entry in entries {
        let mut n = String::new();
        if entry.contains(" ") {
            n.push('\'');
            n.push_str(&entry);
            n.push('\'');
        } else {
             n = entry.clone();
        }
        let entry_len = n.len() + 2;

        if line_len + entry_len > term_width {
            // too long, wrap to new line
            println!();
            line_len = 0;
        }

        print!("{}  ", n);
        line_len += entry_len;
    }

    println!();
}

fn print_ls_info(name: &str, metadata: &fs::Metadata, classify: bool) {
    //Returns true if this metadata is for a directory.
    let file_type = if metadata.is_dir() {
        'd'
    } else if metadata.file_type().is_symlink() {
        //Tests whether this file type represents a symbolic link
        'l'
    } else if metadata.file_type().is_char_device() {
        //Returns true if this file type is a char device.
        'c'
    } else if metadata.file_type().is_block_device() {
        //Returns true if this file type is a block device.
        'b'
    } else {
        '-'
    };

    // display ls details

    let mode = metadata.permissions().mode();
    let perms = format!(
        "{}{}{}{}{}{}{}{}{}",
        if mode & 0o400 != 0 { "r" } else { "-" },
        if mode & 0o200 != 0 { "w" } else { "-" },
        if mode & 0o100 != 0 { "x" } else { "-" },
        if mode & 0o040 != 0 { "r" } else { "-" },
        if mode & 0o020 != 0 { "w" } else { "-" },
        if mode & 0o010 != 0 { "x" } else { "-" },
        if mode & 0o004 != 0 { "r" } else { "-" },
        if mode & 0o002 != 0 { "w" } else { "-" },
        if mode & 0o001 != 0 { "x" } else { "-" },
    );

    //Hard link
    let nlink = metadata.nlink();
    //user and group
    let uid = metadata.uid();
    let gid = metadata.gid();
    let size = metadata.len();

    // time
    let modified = metadata.modified().unwrap_or(UNIX_EPOCH);
    let datetime: DateTime<Local> = modified.into();
    let time_str = datetime.format("%b %e %H:%M").to_string();

    let mut file_name = name.to_string();
    // dir and exec
    if classify {
        if metadata.is_dir() {
            file_name.push('/');
        } else if mode & 0o111 != 0 {
            file_name.push('*');
            //raccourci
        } else if metadata.file_type().is_symlink() {
            file_name.push('@');
        }
    }

    //using nix crate
    // let user = nix::unistd:: User::from_uid(uid.into())
    //     .ok()
    //     .flatten()
    //     .map(|u| u.name)
    //     .unwrap_or(uid.to_string());
    // //groups
    // let group = nix::unistd::Group::from_gid(gid.into())
    //     .ok()
    //     .flatten()
    //     .map(|g| g.name)
    //     .unwrap_or(gid.to_string());

    // let secs = modified.duration_since(UNIX_EPOCH).unwrap().as_secs();

    // print!("{}{} {:>5} {} ", file_type, perms, size, secs);

    //{:<8} → left-align in a width of 8
    //TODO: get user and group name
    println!(
        "{}{} {:>3} {:<8} {:<8} {:>8} {} {}",
        file_type, perms, nlink, uid, gid, size, time_str, file_name
    );
    // println!(
    //     "{}{} {:>3} {:<8} {:<8} {:>8} {} {}",
    //     file_type, perms, nlink, uid, gid, size, time_str, file_name
    // );
}
