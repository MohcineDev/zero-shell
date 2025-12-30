use chrono::{DateTime, Datelike, Local};
use colored::Colorize;
use nix::sys::stat::{major, minor};
use std::cmp::Ordering;
use std::fs;
use std::fs::Metadata;
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use terminal_size::{Width, terminal_size};
use users::{get_group_by_gid, get_user_by_uid};
use xattr::list;

// Main function to list directory contents with various options
pub fn ls(args: &Vec<String>) {
    let mut show_all = false; // -- -a
    let mut long_fmt = false; // -l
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
            paths.push(PathBuf::from(arg));
        }
    }

    // Default path is current directory
    if paths.is_empty() {
        paths.push(PathBuf::from("."));
    }

    // Iterate over each provided path
    for path in paths.clone() {
        let mut list: Vec<String> = Vec::new();
        let mut long_items = Vec::new();
        let mut long_items_total = Vec::new();

        if paths.len() > 1 {
            println!("{}:", path.display().to_string());
        }

        let metadata;
        if long_fmt {
            metadata = match fs::symlink_metadata(&path) {
                Ok(m) => m,
                Err(err) => {
                    eprintln!("ls: {}: {}", path.display().to_string(), err);
                    continue;
                }
            };
        } else {
            metadata = match fs::metadata(&path) {
                Ok(m) => m,
                Err(err) => {
                    eprintln!("ls: {}: {}", path.display().to_string(), err);
                    continue;
                }
            };
        }

        // Handle symlink
        if metadata.file_type().is_symlink() {
            if long_fmt {
                print_ls_info(&path, &metadata, classify, &path.display().to_string());
            } else {
                println!("{}", path.display());
            }
            continue; // Don't follow the symlink
        }

        // Handle file
        if metadata.is_file() {
            if long_fmt {
                print_ls_info(&path, &metadata, classify, &path.display().to_string());
            } else {
                println!("{}", path.display().to_string());
            }
            continue;
        }

        // Handle directories
        let entries = match fs::read_dir(path.display().to_string()) {
            Ok(e) => e,
            Err(err) => {
                eprintln!("ls: {}: {}", path.display().to_string(), err);
                return;
            }
        };

        // Handle '.' and '..' entries
        if let Ok(meta) = std::fs::symlink_metadata(path.join(".")) {
            long_items_total.push(("./".to_string(), meta));
        }
        if let Ok(meta) = std::fs::symlink_metadata(path.join("..")) {
            long_items_total.push(("../".to_string(), meta));
        }

        // Add entries to list
        for entry in entries {
            if let Ok(entry) = entry {
                let file_name = entry.file_name().display().to_string();
                if file_name == "." || file_name == ".." {
                    continue;
                }

                let metadata = match fs::symlink_metadata(entry.path()) {
                    Ok(m) => m,
                    Err(_) => continue,
                };
                long_items_total.push((file_name.clone(), metadata.clone()));

                // Handle long format
                if long_fmt {
                    if show_all || !file_name.starts_with('.') {
                        long_items.push((file_name, metadata));
                    }
                } else {
                    if show_all || !file_name.starts_with('.') {
                        let mut name = file_name.to_string();
                        if classify {
                            if metadata.is_dir() {
                                name.push('/');
                            } else if metadata.file_type().is_symlink() {
                                name.push('@');
                            } else if metadata.permissions().mode() & 0o111 != 0 {
                                name.push('*');
                            } else if metadata.file_type().is_fifo() {
                                name.push('|');
                            } else if metadata.file_type().is_socket() {
                                name.push('=');
                            }
                        }
                        list.push(name);
                    }
                }
            }
        }

        // Print long format information
        if long_fmt {
            if show_all {
                print_total(&long_items_total);
            } else {
                print_total(&long_items);
            }

            sort_ls_items(&mut long_items);
            for (n, m) in long_items {
                print_ls_info(&path.join(&n), &m, classify, &n);
            }
        } else {
            list.sort_by(|a, b| {
                let ka = sort_key(a);
                let kb = sort_key(b);

                ka.cmp(&kb)
            });
            if !list.is_empty() {
                print_entries(list);
            }
        }
    }
}

// Print list entries in a formatted manner
fn print_entries(entries: Vec<String>) {
    let term_width: usize = if let Some((Width(w), _)) = terminal_size() {
        w as usize
    } else {
        80
    };

    let n = entries.len();
    let mut number_row = n;
    let mut number_col = 1;
    let mut col_widths = vec![0];

    // Determine the best row/column configuration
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

        let total: usize = widths.iter().map(|w| w + 4).sum();
        if total <= term_width {
            number_row = rows;
            number_col = cols;
            col_widths = widths;
            break;
        }
    }

    // Print entries in a grid format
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

// Print detailed file information
fn print_ls_info(path: &PathBuf, metadata: &fs::Metadata, classify: bool, display_name: &str) {
    let link_meta_opt = fs::symlink_metadata(path).ok();
    let meta_ref = link_meta_opt.as_ref().unwrap_or(metadata);

    let ft = meta_ref.file_type();
    let modee = meta_ref.permissions();
    let s = format!("{:?}", modee);
    let mut res = s.split(' ').collect::<Vec<&str>>()[4]
        .trim_matches(|e| e == '(' || e == ')')
        .to_string();

    let mode = meta_ref.permissions().mode();
    if has_acl(path) {
        res.push('+');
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
                    } else if target_meta.file_type().is_fifo() {
                        target_name.push('|');
                    } else if target_meta.file_type().is_socket() {
                        target_name.push('=');
                    }
                }
            }
            name.push_str(&format!(" -> {}", target_name));
        }
    }

    if classify && !ft.is_symlink() {
        if ft.is_dir() {
            name.push('/');
        } else if ft.is_file() && mode & 0o111 != 0 { // if executable
            name.push('*');
        } else if ft.is_fifo() { 
            name.push('|');
        } else if ft.is_socket() { 
            name.push('=');
        }
    }

    let user_name = get_user_by_uid(uid)
        .map_or_else(|| uid.to_string(), |user| user.name().display().to_string());

    let group_name = get_group_by_gid(gid).map_or_else(
        || gid.to_string(),
        |group| group.name().display().to_string(),
    );

    // Print the file details
    let size_or_dev = if ft.is_char_device() || ft.is_block_device() {
        let rdev = metadata.rdev();
        format!("{:>3}, {:>3}", major(rdev), minor(rdev))
    } else {
        format!("{:>8}", size)
    };

    println!(
        "{:<11} {:>3} {:<3} {:<8} {} {} {}",
        res, nlink, user_name, group_name, size_or_dev, time_str, name
    );
}

// Check if the file has extended ACLs
pub fn has_acl(path: &Path) -> bool {
    list(path)
        .map(|mut attrs| attrs.any(|a| a == "system.posix_acl_access"))
        .unwrap_or(false)
}

// Print total disk blocks used by files
fn print_total(entries: &[(String, Metadata)]) {
    let mut total_blocks: u64 = 0;

    for (_, metadata) in entries.iter() {
        if metadata.file_type().is_dir() || metadata.file_type().is_file() {
            total_blocks += metadata.blocks();
        }
    }
    println!("total {}", total_blocks / 2);
}

// Sort files by their name
fn sort_key(name: &str) -> &str {
    name.trim_start_matches(|c: char| !c.is_alphanumeric())
}

// Sort long items in ls output
pub fn sort_ls_items(long_items: &mut Vec<(String, Metadata)>) {
    long_items.sort_by(|a, b| {
        let a_name = &a.0;
        let b_name = &b.0;

        match (a_name.as_str(), b_name.as_str()) {
            (".", "..") => Ordering::Less,
            ("..", ".") => Ordering::Greater,
            (".", _) => Ordering::Less,
            (_, ".") => Ordering::Greater,
            ("..", _) => Ordering::Less,
            (_, "..") => Ordering::Greater,
            _ => {
                let a_key = sort_key(a_name);
                let b_key = sort_key(b_name);
                a_key.to_lowercase().cmp(&b_key.to_lowercase())
            }
        }
    });
}

// Add single quotes to file names with special characters
fn add_quotes(name: &str) -> bool {
    if name == "." || name == ".." || name == "./" || name == "../" {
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
