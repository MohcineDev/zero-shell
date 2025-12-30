use std::fs;
use std::path::Path;

use crate::helpers::get_current_dir;

// Moves files from source paths to a destination
pub fn mv(paths: &Vec<String>) {
    let src = &paths[0..paths.len() - 1]; // All paths except the last one are source files
    let dist = &paths[paths.len() - 1]; // The last path is the destination

    let dist_path = Path::new(dist.trim());
    let is_dir = dist_path.is_dir(); // Check if the destination is a directory

    // Iterate over each source path and attempt to move to the destination
    for path in src {
        let src_path = Path::new(path);
        let d = match is_dir {
            true => match src_path.file_name() { // If destination is a directory, use the source file's name
                Some(filename) => dist_path.join(filename),
                None => {
                    println!("Error: could not get filename for {:?}", path);
                    continue;
                }
            },
            false => dist_path.to_path_buf(), // If destination is not a directory, use it directly
        };

        // Prevent moving files to the same directory
        if d.display().to_string() == get_current_dir()
            || d.display().to_string() == format!("./{}", path)
        {
            println!("Error: moving file, it's in the same directory");
            return;
        }

        // Try renaming (moving) the file to the new location
        match fs::rename(src_path, &d) {
            Ok(_) => println!("File {:?} moved successfully", src_path), // Success message
            Err(_) => println!(
                "Error: moving file {:?} no such file or directory", // Error message
                src_path
            ),
        }
    }
}
