use std::fs;
use std::path::Path;

use crate::helpers::get_current_dir;

pub fn cp(paths: &Vec<String>) {
    let src = &paths[0..paths.len() - 1];
    let dist = &paths[paths.len() - 1];

    let dist_path = Path::new(dist.trim());
    let is_dir = dist_path.is_dir();

    if src.len() >= 2 && src.iter().map(Path::new).all(|p| !p.is_dir()) && !is_dir {
        eprintln!("Error: copying files {:?} is not a directory", dist_path);
        return;
    }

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

        if d.display().to_string() == get_current_dir()
            || d.display().to_string() == format!("./{}", path)
        {
            eprintln!("Error: copying file, it's in the same directory");
            return;
        }

        println!("{:?} -> {:?}", src_path, d);
        match fs::copy(src_path, &d) {
            Ok(_) => println!("File {:?} copied succesfully", path),
            Err(_) => eprintln!("Error: copying file {}", path),
        }
    }
}
