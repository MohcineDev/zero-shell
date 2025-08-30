// src/ls.rs
use chrono::{DateTime, Datelike, Local};
use colored::Colorize;
use nix::sys::stat::{major, minor};
use std::cmp::{ Ordering};
use std::fs;
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use terminal_size::{Width, terminal_size};
use users::{get_group_by_gid, get_user_by_uid};
use xattr::list;

pub fn ls(args: &Vec<String>) {
    let mut show_all = false; // -- -a
    let mut long_fmt = false; // -l

    //add *  for exec and  / for dir
    let mut classify = false; // -F
    let mut paths: Vec<PathBuf> = Vec::new();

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
        ".", ".." “virtual” entries the kernel provides for navigation.
         */

        for entry in entries {
            if let Ok(entry) = entry {
                let file_name = entry.file_name();
                let file_name_str = file_name.display().to_string();
                // let file_name_str = file_name.to_string_lossy();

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
                        } else if metadata.file_type().is_symlink() {
                            name.push('@');
                        } else if metadata.permissions().mode() & 0o111 != 0 {
                            //checks “does this file have any execute permissions (owner, group, or others)”
                            // /means there is an exec permission =+> it's an executalble file 755
                            name.push('*');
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
            sort_ls_items(&mut long_items);

            for (n, m) in long_items {
                print_ls_info(&path.join(&n), &m, classify, &n);
            }
        } else {
            // list.sort();
            list.sort_by(|a, b| {
                let ka = sort_key(a);
                let kb = sort_key(b);

                ka.cmp(&kb)
            });
            print_entries(list);
        }
    }
}
use std::fs::Metadata;

/// Returns the "sort key" ignoring leading punctuation
fn sort_key(name: &str) -> String {
    name.trim_start_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase() // case-insensitive
}

/// Sorts long_items like GNU ls -al
pub fn sort_ls_items(long_items: &mut Vec<(String, Metadata)>) {
    long_items.sort_by(|a, b| {
        let a_name = &a.0;
        let b_name = &b.0;

        // "." and ".." always first
        if a_name == "." {
            return Ordering::Less;
        }
        if b_name == "." {
            return Ordering::Greater;
        }
        if a_name == ".." {
            return Ordering::Less;
        }
        if b_name == ".." {
            return Ordering::Greater;
        }

        let ka = sort_key(a_name);
        let kb = sort_key(b_name);

        ka.cmp(&kb)
    });
}

// check if the The file has extended ACLs (Access Control Lists).
// give another user which is not the wner of a file the permission to edit that file
// setfacl -m u:alice:rw demo.txt
// Give user alice read and write on demo.txt.”

fn has_acl(path: &Path) -> bool {
    list(path)
        .map(|mut attrs| attrs.any(|a| a == "system.posix_acl_access"))
        .unwrap_or(false)
}

fn print_entries(entries: Vec<String>) {
    let term_width: usize = if let Some((Width(w), _)) = terminal_size() {
        w as usize
    } else {
        80
    };

    if entries.is_empty() {
        return;
    }

    let n = entries.len();
    let mut number_row = n; 
    let mut number_col = 1;
    let mut col_widths = vec![0];

 
 // test how many rows i need to print the output
    for rows in 1..=n {
        let cols = (n + rows - 1) / rows;

  
        let mut widths = vec![0; cols];
        for c in 0..cols {
            for r in 0..rows {
                let i = r + c * rows;
                if i < n {
                    widths[c] = widths[c].max(entries[i].len());
                }
            }
        }

        // total width
        let total: usize = widths.iter().map(|w| w + 2).sum();
        if total <= term_width {
            number_row = rows;
            number_col = cols;
            col_widths = widths;
            break;
        }
    }

    // Print
    for r in 0..number_row {
        for c in 0..number_col {
            let i = r + c * number_row;
            if i < n {
                let mut name = entries[i].clone();
                if add_quotes(&name) {
                    name = format!("'{}'", name);
                }
                let pad = col_widths[c] + 4;
                print!("{:<width$}", name.red(), width = pad);
            }
        }
        println!();
    }
} 

// fn print_entries(entries: Vec<String>) {
//     let term_width: usize = if let Some((Width(w), _)) = terminal_size() {
//         w as usize
//     } else {
//         80
//     };

//     let long_file = if let Some(m) = entries.iter().map(|f| f.len()).max() {
//         m
//     } else {
//         0
//     };
//     let col_w = long_file + 2;
//     let number_col = cmp::max(1, (term_width / col_w) + 1);
//     let number_row = (entries.len() + number_col - 1) / number_col;

//     for r in 0..number_row {
//         for c in 0..number_col {
//             let i = c * number_row + r;
//             if i < entries.len() {
//                 let mut name = entries[i].clone();
//                 if add_quotes(&name)  {
//                     name = format!("'{}'", name);
//                 }
//                 //align left and add spaces until reaches n_width = word + spaces
//                 print!("{:<n_width$}", name.red(), n_width = col_w);
//             }
//         }

//         println!();
//     }
// }

fn print_ls_info(path: &PathBuf, metadata: &fs::Metadata, classify: bool, display_name: &str) {
    let link_meta_opt = fs::symlink_metadata(path).ok();
    let meta_ref = link_meta_opt.as_ref().unwrap_or(metadata);

    let ft = meta_ref.file_type();
    let file_type = if ft.is_symlink() {
        'l'
    } else if ft.is_dir() {
        'd'
    } else if ft.is_char_device() {
        //A character device file in /dev is a representation of a piece of hardware (or sometimes a kernel-provided pseudo-device) inside the filesystem.
        //-Real hardware devices : /dev/ttyS0 → serial port hardware // Keyboard, mouse, serial port
        //Virtual / pseudo devices  : dev/random → kernel’s random number generator
        'c'
    } else if ft.is_block_device() {
        //Used for devices that work in blocks (sectors), like disks
        //Supports buffered access (reading/writing chunks).
        // - USB storage → /dev/sdb, /dev/sdb1
        'b'
    } else if ft.is_fifo() {
        //It’s a special file that lets processes communicate with each other:
        // One process writes data to the FIFO.
        // Another process reads the data in the same order it was written (queue-like behavior).
        'p'
    } else if ft.is_socket() {
        //inter-process communication (IPC) Like TCP/IP sockets, but only work locally on the machine
        's'
    } else {
        '-'
    };

    let mode = meta_ref.permissions().mode();
    let mut perms = format!(
        "{}{}{}{}{}{}{}{}{}",
        if mode & 0o400 != 0 { "r" } else { "-" },
        if mode & 0o200 != 0 { "w" } else { "-" },
        if mode & 0o100 != 0 { "x" } else { "-" },
        if mode & 0o040 != 0 { "r" } else { "-" }, // 000 100 000
        if mode & 0o020 != 0 { "w" } else { "-" }, //000 001 000
        if mode & 0o010 != 0 { "x" } else { "-" },
        if mode & 0o004 != 0 { "r" } else { "-" },
        if mode & 0o002 != 0 { "w" } else { "-" },
        if mode & 0o001 != 0 { "x" } else { "-" },
    );
    if has_acl(path) {
        perms.push('+');
    }

    let nlink = meta_ref.nlink();
    let uid = meta_ref.uid();
    let gid = meta_ref.gid();
    let size = meta_ref.len();

    let modified = meta_ref.modified().unwrap_or(UNIX_EPOCH);
    let datetime: DateTime<Local> = modified.into();
    let current_year = Local::now().year();

    let time_str = if datetime.year() == current_year {
        datetime.format("%b %e %H:%M").to_string()
    } else {
        datetime.format("%b %e  %Y").to_string()
    };

    let mut name = display_name.to_string();

    if add_quotes(&name) && name != "." && name != ".." {
        name = format!("'{}'", name);
    }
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
        if metadata.file_type().is_symlink() {
            name.push('@');
        } else if ft.is_dir() {
            name.push('/');
        } else if mode & 0o111 != 0 {
            name.push('*');
        }
    }
 
 
    let user_name = get_user_by_uid(uid).map_or_else(
        || uid.to_string(),
        |user| user.name().display().to_string()
    );

       let group_name = get_group_by_gid(gid).map_or_else(
        || gid.to_string(),
        |group| group.name().display().to_string()
    );

 
    //if it's a regumar file or device file
    let size_or_dev = if ft.is_char_device() || ft.is_block_device() {
        //Returns a u64 called the raw device ID,
        let rdev = metadata.rdev();
        // Major number
        // Identifies the driver class that handles this type of device.
        // The kernel uses it to figure out which driver should process reads/writes for this device.
        //Minor number : Identifies the specific device instance within that driver.
        //major → which driver, minor → which device managed by that driver.
        format!("{:>3}, {:>3}", major(rdev), minor(rdev))
    } else {
        format!("{:>8}", size)
    };


    println!(
        "{}{:<4} {:>3} {:<8} {:<10} {} {} {}",
        file_type, perms, nlink, user_name, group_name, size_or_dev, time_str, name
    );
}

fn add_quotes(name: &str) -> bool {
    if name == "." || name == ".." || name == "./" || name == "../"{
        return false;
    }
    if name.chars().any(|c| c.is_whitespace()) {
        return true;
    }

    if !name.chars().any(|c| c.is_alphanumeric()) {
        return true;
    }

    false
}
