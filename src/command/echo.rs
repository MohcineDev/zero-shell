pub fn echo(args: &Vec<String>) {
    let raw = args
        .iter()
        .map(|arg| arg.trim_matches(['\'', '\"']))
        .collect::<Vec<_>>()
        .join(" ");

    // println!(
    //     "{}",
    //     raw.replace("\\n", "\n")
    //         .replace("\\t", "\t")
    //         .replace("\\r", "\r")
    // );

    println!("{}", raw);
}
