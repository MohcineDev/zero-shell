// src/ls.rs
use std::fs;
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::time::{SystemTime, UNIX_EPOCH};
use chrono::{DateTime, Local};






pub fn handle_ls(args: &Vec<String>) {
    let mut show_all = false; // -- -a
    let mut long_fmt = false; // -l

    //add *  for exec and  / for dir
    let mut classify = false; // -F
    let mut path = ".";

    // Parse flags and path
    for arg in args {
        if arg.starts_with("-") {
            if arg.contains("a") {
                show_all = true;
            }
            if arg.contains("l") {
                long_fmt = true;
            }
            if arg.contains("F") {
                classify = true;
            }
        } else {
            path = arg;
        }
    }

    //Given a path, queries the file system to get information about a file, directory, etc
    // let metadata = match fs::metadata(path) {
    //     Ok(m) => m,
    //     Err(err) => {
    //         eprintln!("ls: {}: {}", path, err);
    //         return;
    //     }
    // };

    // // file
    // if metadata.is_file() {
    //     print_ls_info(path, &metadata, long_fmt, classify);
    //     return;
    // }

    // dir
    let entries = match fs::read_dir(path) {
        Ok(e) => e,
        Err(err) => {
            eprintln!("ls: {}: {}", path, err);
            return;
        }
    };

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
                print_ls_info(&file_name_str, &metadata);
            } else {
                println!("{}", file_name_str)
            }
        }
    }
}

fn print_ls_info(name: &str, metadata: &fs::Metadata) {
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

    //using nix crate
    let user = nix::unistd::User::from_uid(uid.into())
        .ok()
        .flatten()
        .map(|u| u.name)
        .unwrap_or(uid.to_string());
    //groups
    let group = nix::unistd::Group::from_gid(gid.into())
        .ok()
        .flatten()
        .map(|g| g.name)
        .unwrap_or(gid.to_string());

    let size = metadata.len();

    //modified time
    let modified = metadata.modified().unwrap_or(UNIX_EPOCH);
    let datetime: DateTime<Local> = modified.into();
    let time_str = datetime.format("%b %e %H:%M").to_string();

    // let secs = modified.duration_since(UNIX_EPOCH).unwrap().as_secs();

    // print!("{}{} {:>5} {} ", file_type, perms, size, secs);

    // let mut display_name = name.to_string();
    // // dir and exec
    // if classify {
    //     if metadata.is_dir() {
    //         display_name.push('/');
    //     } else if metadata.permissions().mode() & 0o111 != 0 {
    //         display_name.push('*');
    //     }
    // }

    println!(
        "{}{} {:>3} {:<8} {:<8} {:>8} {} {}",
        file_type, perms, nlink, user, group, size, time_str, name
    );
}
