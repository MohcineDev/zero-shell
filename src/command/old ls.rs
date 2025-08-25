// src/ls.rs
use chrono::{DateTime, Local};
use std::fs;
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::path::PathBuf;
use std::time::UNIX_EPOCH;
use terminal_size::{Width, terminal_size};
use users::{get_user_by_uid, get_group_by_gid};
  use colored::Colorize;

pub fn ls(args: &Vec<String>) {
    let mut show_all = false; // -- -a
    let mut long_fmt = false; // -l

    //add *  for exec and  / for dir
    let mut classify = false; // -F
    let mut paths: Vec<PathBuf> = Vec::new();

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
               //let mut p = PathBuf::new();
            paths.push(PathBuf::from(arg));
        }
    }
    // no path use .
    if paths.is_empty() {
        // paths.push("."); // current dir
        // paths.push("."); // current dir
        paths.push(PathBuf::from("."));
        
    }
    for path in paths { 
     
        //Given a path, queries the file system to get information about a file, directory, etc
        let metadata = match fs::metadata(&path) {
            Ok(m) => m,
            Err(err) => {
                eprintln!("ls: {}: {}", path.display().to_string(), err);
                return;
            }
        };

        // // file
        if metadata.is_file() {
            if long_fmt {
                print_ls_info(&path, &metadata, classify);
            } else {
                println!("{}", path.display().to_string());
            }
            continue;
        }
        // dir
        // Returns an iterator over the entries within a directory.
        let entries = match fs::read_dir(path.display().to_string()) {
            Ok(e) => e,
            Err(err) => {
                eprintln!("ls: {}: {}", path.display().to_string(), err);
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
        }   
        else if show_all {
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
            if show_all { 
                if let Ok(meta) = std::fs::metadata(".") {
                    long_items.push((".".to_string(), meta));
                }
                if let Ok(meta) = std::fs::metadata("..") {
                    long_items.push(("..".to_string(), meta));
                }
            } 
            long_items.sort_by(|a, b| a.0.cmp(&b.0));
         
            for (n, m) in long_items {

                print_ls_info(&PathBuf::from(n), &m, classify);

            }
        } else {
            list.sort();
            print_entries(list);
        }
    }
}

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

        print!("{}  ", n.red());
        line_len += entry_len;
    }

    println!();
}

fn print_ls_info(name: &PathBuf, metadata: &fs::Metadata, classify: bool) { 
    let file_type = if metadata.is_dir() {
        'd'
    } else if metadata.file_type().is_symlink() { 
        'l'
    } else if metadata.file_type().is_char_device() { 
        'c'
    } else if metadata.file_type().is_block_device() { 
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

      let mut file_name = name.display().to_string(); 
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
 
  let user_name = get_user_by_uid(uid)
            .map(|user| user.name().to_string_lossy().into_owned())
            .unwrap_or_else(|| uid.to_string()); // Fallback to UID if not found

        // Get group name by GID
        let group_name = get_group_by_gid(gid)
            .map(|group| group.name().to_string_lossy().into_owned())
            .unwrap_or_else(|| gid.to_string()); // Fallback to GID if not found
    //{:<8} → left-align in a width of 8 

        
    println!(
        "{}{} {:>3} {:<8} {:<8} {:>8} {} {}",
        file_type, perms, nlink, user_name, group_name, size, time_str,file_name
    );
    
}

///////////////// other 
/// 
/// use std::fs;
use std::fs::DirEntry;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use chrono::{DateTime, Local};
use users::{get_group_by_gid, get_user_by_uid};

pub fn handle_ls(args: &[String]) {
    let mut show_all = false;
    let mut long_format = false;
    let mut classify = false;
    let mut paths = Vec::new();

    for arg in args {
        if arg.starts_with('-') {
            for ch in arg.chars().skip(1) {
                match ch {
                    'a' => show_all = true,
                    'l' => long_format = true,
                    'F' => classify = true,
                    _ => {
                        eprintln!("ls: invalid option -- '{}'", ch);
                        return;
                    }
                }
            }
        } else {
            paths.push(arg.clone());
        }
    }

    if paths.is_empty() {
        paths.push(".".to_string());
    }

    for (i, path_str) in paths.iter().enumerate() {
        let path = Path::new(path_str);

        if paths.len() > 1 {
            if i > 0 {
                println!();
            }
            println!("{}:", path.display());
        }

        if path.is_dir() {
            match fs::read_dir(path) {
                Ok(entries) => {
                    let mut short_items: Vec<String> = Vec::new();
                    let mut long_items: Vec<(String, PathBuf, fs::Metadata)> = Vec::new();

                    // add "." and ".." manually if -a
                    if show_all {
                        if let Ok(meta) = fs::symlink_metadata(path.join(".")) {
                            long_items.push((".".to_string(), path.join("."), meta));
                        }
                        if let Ok(meta) = fs::symlink_metadata(path.join("..")) {
                            long_items.push(("..".to_string(), path.join(".."), meta));
                        }
                    }

                    for entry in entries.flatten() {
                        let entry_path = entry.path();
                        let file_name = entry.file_name();
                        let file_name_str = file_name.to_string_lossy();

                        if !show_all && file_name_str.starts_with('.') {
                            continue;
                        }

                        match fs::symlink_metadata(&entry_path) {
                            Ok(metadata) => {
                                if long_format {
                                    long_items.push((file_name_str.to_string(), entry_path, metadata));
                                } else {
                                    short_items.push(file_name_str.to_string());
                                }
                            }
                            Err(_) => continue,
                        }
                    }

                    if long_format {
                        long_items.sort_by(|a, b| a.0.cmp(&b.0));
                        for (_name, full, meta) in long_items {
                            print_ls_info(&full, &meta, classify);
                        }
                    } else {
                        short_items.sort();
                        for name in short_items {
                            println!("{}", name);
                        }
                    }
                }
                Err(err) => eprintln!("ls: cannot access '{}': {}", path.display(), err),
            }
        } else {
            match fs::symlink_metadata(path) {
                Ok(metadata) => {
                    if long_format {
                        print_ls_info(path, &metadata, classify);
                    } else {
                        println!("{}", path.display());
                    }
                }
                Err(err) => eprintln!("ls: cannot access '{}': {}", path.display(), err),
            }
        }
    }
}

fn print_ls_info(name: &PathBuf, metadata: &fs::Metadata, classify: bool) {
    let file_type = if metadata.is_dir() {
        'd'
    } else if metadata.file_type().is_symlink() {
        'l'
    } else {
        '-'
    };

    let perms = metadata.permissions().mode();
    let perms_str = format!(
        "{}{}{}{}{}{}{}{}{}",
        if perms & 0o400 != 0 { 'r' } else { '-' },
        if perms & 0o200 != 0 { 'w' } else { '-' },
        if perms & 0o100 != 0 { 'x' } else { '-' },
        if perms & 0o040 != 0 { 'r' } else { '-' },
        if perms & 0o020 != 0 { 'w' } else { '-' },
        if perms & 0o010 != 0 { 'x' } else { '-' },
        if perms & 0o004 != 0 { 'r' } else { '-' },
        if perms & 0o002 != 0 { 'w' } else { '-' },
        if perms & 0o001 != 0 { 'x' } else { '-' },
    );

    let nlink = metadata.nlink();
    let uid = metadata.uid();
    let gid = metadata.gid();
    let size = metadata.size();

    let user_name = get_user_by_uid(uid)
        .map(|u| u.name().to_string_lossy().into_owned())
        .unwrap_or(uid.to_string());
    let group_name = get_group_by_gid(gid)
        .map(|g| g.name().to_string_lossy().into_owned())
        .unwrap_or(gid.to_string());
 
    let mtime = metadata.mtime();
    let datetime = DateTime::<Local>::from(UNIX_EPOCH + std::time::Duration::from_secs(mtime as u64));
    let time_str = datetime.format("%b %d %H:%M").to_string();

    let mut file_name = name
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| name.display().to_string());

    if classify {
        if metadata.is_dir() {
            file_name.push('/');
        } else if metadata.permissions().mode() & 0o111 != 0 {
            file_name.push('*');
        } else if metadata.file_type().is_symlink() {
            file_name.push('@');
        }
    }

    // Append " -> target" for symlinks
    if metadata.file_type().is_symlink() {
        if let Ok(target) = fs::read_link(name) {
            if let Some(t) = target.to_str() {
                file_name.push_str(" -> ");
                file_name.push_str(t);
            }
        }
    }

    println!(
        "{}{} {:>3} {:<8} {:<8} {:>8} {} {}",
        file_type, perms_str, nlink, user_name, group_name, size, time_str, file_name
    );
}
