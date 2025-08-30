pub fn echo(args: &Vec<String>) {
    let raw = args
        .iter()
        .map(|arg| arg.trim_matches(['\'', '\"']))
        .collect::<Vec<_>>()
        .join(" ");

    let mut _output = String::new();
    
    println!("output before = {}", raw);
    let out = raw
        .replace("\\n", "\n")
        .replace("\\t", "\t")
        .replace("\\r", "\r");
    println!("{}", out);
    // println!("{}", args.join(" "));
}
