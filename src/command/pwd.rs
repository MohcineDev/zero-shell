use crate::helpers::get_current_dir;

pub fn pwd() {
    println!("{}", get_current_dir())
}
