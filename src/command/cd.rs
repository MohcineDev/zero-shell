
pub fn cd(args: &Vec<String>) {
    let target = args.get(0).map(|s| s.as_str()).unwrap_or("/home");

    if let Err(err) = std::env::set_current_dir(target) {
        eprintln!("cd : {} {}", target, err);
    }
}