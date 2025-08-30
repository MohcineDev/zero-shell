use std::fs;
use std::path::Path;

use crate::helpers::get_current_dir;

pub fn mv(paths: &Vec<String>) {
    let src = &paths[0..paths.len() - 1];
    let dist = &paths[paths.len() - 1];

    let dist_path = Path::new(dist.trim());
    let is_dir = dist_path.is_dir();

    for path in src {
        let src_path = Path::new(path);
        let d = match is_dir {
            true => match src_path.file_name() {
                Some(filename) => dist_path.join(filename),
                None => {
                    println!("Error: could not get filename for {:?}", path);
                    continue;
                }
            },

            false => dist_path.to_path_buf(),
        };

        if d.display().to_string() == get_current_dir()
            || d.display().to_string() == format!("./{}", path)
        {
            println!("Error: copying file, it's in the same directory");
            return;
        }

        match fs::rename(src_path, &d) {
            Ok(_) => println!("File {:?} moved succesfully", src_path),
            Err(_) => println!(
                "Error: moving file {:?} no such file or directory",
                src_path
            ),
        }
    }
}
