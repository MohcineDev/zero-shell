use std::fs;
use std::path::Path;

use crate::helpers::get_current_dir;

pub fn mv(src: &[String], dist: &str) {
    if dist == "." || dist == get_current_dir().as_str() {
        eprintln!("Error: destination must be different from current directory");
        return;
    }

    let dist_path = Path::new(dist.trim());
    let is_dir = dist_path.is_dir();
    for path in src {
        let src_path = Path::new(path);
        let d = match is_dir {
            true => match src_path.file_name() {
                Some(filename) => dist_path.join(filename),
                None => {
                    eprintln!("Error: could not get filename for {:?}", path);
                    continue;
                }
            },

            false => dist_path.to_path_buf(),
        };

        println!("{:?} -> {:?}", src_path, d);
        match fs::rename(src_path, &d) {
            Ok(_) => println!("File {:?} moved succesfully", path),
            Err(err) => eprintln!("Error: moving files {}", err),
        }
    }
}
