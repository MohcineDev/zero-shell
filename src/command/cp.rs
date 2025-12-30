use std::fs;
use std::path::Path;

use crate::helpers::get_current_dir;

// Copies files from source paths to a destination
pub fn cp(paths: &Vec<String>) {
    let src = &paths[0..paths.len() - 1]; // All paths except the last one are source files
    let dist = &paths[paths.len() - 1]; // The last path is the destination

    let dist_path = Path::new(dist.trim());
    let is_dir = dist_path.is_dir(); // Check if destination is a directory

    // Check for invalid copying scenarios
    if src.len() >= 2 && src.iter().map(Path::new).all(|p| !p.is_dir()) && !is_dir {
        eprintln!("Error: copying files {:?} is not a directory", dist_path);
        return;
    }

    // Iterate over each source path and attempt to copy to the destination
    for path in src {
        let src_path = Path::new(path);

        let d = match is_dir {
            true => match src_path.file_name() { // If destination is a directory, use the source file's name
                Some(filename) => dist_path.join(filename),
                None => {
                    eprintln!("Error: could not get filename for {:?}", path);
                    continue;
                }
            },
            false => dist_path.to_path_buf(), // If destination is not a directory, use it as the final path
        };

        // Prevent copying files to the same directory
        if d.display().to_string() == get_current_dir()
            || d.display().to_string() == format!("./{}", path)
        {
            eprintln!("Error: copying file, it's in the same directory");
            return;
        }

        println!("{:?} -> {:?}", src_path, d); // Show the copying operation
        match fs::copy(src_path, &d) {
            Ok(_) => println!("File {:?} copied successfully", path), // Success message
            Err(_) => eprintln!("Error: copying file {}", path), // Error message
        }
    }
}
