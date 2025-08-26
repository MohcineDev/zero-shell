// src/ls.rs
use chrono::{DateTime, Local};
use colored::Colorize;
use std::fs;
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
//use terminal_size::{Width, terminal_size};
use libc::strcoll;
use std::ffi::CString;
use users::{get_group_by_gid, get_user_by_uid};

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
        paths.push(PathBuf::from("."));
    }
    for path in paths.clone() {
        //Given a path, queries the file system to get information about a file, directory, etc
        if paths.len() > 1 {
            println!("{}:", path.display().to_string().trim_end_matches('"'));
        }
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
                print_ls_info(&path, &metadata, classify, &path.display().to_string());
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
            // if show_all {
            //     if let Ok(meta) = std::fs::metadata(".") {
            //         long_items.push((".".to_string(), meta));
            //     }
            //     if let Ok(meta) = std::fs::metadata("..") {
            //         long_items.push(("..".to_string(), meta));
            //     }
            // }
            // long_items.sort_by(|a, b| {
            //     let an = a.0.trim_start_matches('.');
            //     let bn = b.0.trim_start_matches('.');
            //     an.to_lowercase()
            //         .cmp(&bn.to_lowercase())
            //         .then_with(|| an.cmp(&bn))
            // });

            //long_items.sort_by(|a, b| a.0.cmp(&b.0));

            long_items.sort_by(|a, b| {
                let ca = CString::new(a.0.as_str()).unwrap();
                let cb = CString::new(b.0.as_str()).unwrap();
                let res = unsafe { strcoll(ca.as_ptr(), cb.as_ptr()) };
                res.cmp(&0)
            });

            // long_items.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));

            for (n, m) in long_items {
                print_ls_info(&path.join(&n), &m, classify, &n);
            }
        } else {
            list.sort();
            print_entries(list);
        }
    }
}

fn print_entries(entries: Vec<String>) {
    // let term_width: usize = if let Some((Width(w), _)) = terminal_size() {
    //     w as usize
    // } else {
    //     80
    // };

    // let mut line_len = 0;

    for entry in entries {
        let mut n = String::new();
        if entry.contains(" ") {
            n.push('\'');
            n.push_str(&entry);
            n.push('\'');
        } else {
            n = entry.clone();
        }
        // let entry_len = n.len() + 2;

        // if line_len + entry_len > term_width {
        //     // add new line
        //     println!();
        //     line_len = 0;
        // }

        print!("{}  ", n.red());
        //  line_len += entry_len;
    }

    println!();
}

fn print_ls_info(path: &PathBuf, metadata: &fs::Metadata, classify: bool, display_name: &str) {
    let link_meta_opt = fs::symlink_metadata(path).ok();
    let meta_ref = link_meta_opt.as_ref().unwrap_or(metadata);

    let ft = meta_ref.file_type();
    let file_type = if ft.is_symlink() {
        'l'
    } else if ft.is_dir() {
        'd'
    } else if ft.is_char_device() {
        'c'
    } else if ft.is_block_device() {
        'b'
    } else if ft.is_fifo() {
        'p'
    } else if ft.is_socket() {
        's'
    } else {
        '-'
    };

    let mode = meta_ref.permissions().mode();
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

    let nlink = meta_ref.nlink();
    let uid = meta_ref.uid();
    let gid = meta_ref.gid();
    let size = meta_ref.len();

    let modified = meta_ref.modified().unwrap_or(UNIX_EPOCH);
    let datetime: DateTime<Local> = modified.into();
    let time_str = datetime.format("%b %e %H:%M").to_string();

    // let mut name = path.file_name()
    //     .map(|s| s.to_string_lossy().to_string())
    //     .unwrap_or_else(|| path.display().to_string());
    let mut name = display_name.to_string();

    // if ft.is_symlink() {
    //     if let Ok(target) = fs::read_link(path) {
    //         name.push_str(&format!(" -> {}", target.display()));
    //     }
    // }

    // if classify {
    //     if ft.is_dir() {
    //         name.push('/');
    //     } else if mode & 0o111 != 0 {
    //         name.push('*');
    //     } else if ft.is_symlink() {
    //         name.push('@');
    //     }
    // }

    if ft.is_symlink() {
        if let Ok(target) = fs::read_link(path) {
            let mut target_name = target.display().to_string();

            if classify {
                let target_path = if target.is_absolute() {
                    target.clone()
                } else {
                    path.parent().unwrap_or(Path::new("")).join(&target)
                };

                if let Ok(target_meta) = fs::metadata(&target_path) {
                    if target_meta.is_dir() {
                        target_name.push('/');
                    } else if target_meta.permissions().mode() & 0o111 != 0 {
                        target_name.push('*');
                    }
                }
            }

            name.push_str(&format!(" -> {}", target_name));
        }
    } else if classify {
        // decorate non-symlinks
        if ft.is_dir() {
            name.push('/');
        } else if mode & 0o111 != 0 {
            name.push('*');
        }
    }

    let user_name = get_user_by_uid(uid)
        .map(|user| user.name().to_string_lossy().into_owned())
        .unwrap_or_else(|| uid.to_string());
    let group_name = get_group_by_gid(gid)
        .map(|group| group.name().to_string_lossy().into_owned())
        .unwrap_or_else(|| gid.to_string());

    println!(
        "{}{} {:>3} {:<8} {:<8} {:>8} {} {}",
        file_type, perms, nlink, user_name, group_name, size, time_str, name
    );
}
