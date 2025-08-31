pub fn echo(args: &Vec<String>) {
    let raw = args
        .iter()
        .map(|arg| arg.trim_matches(['\'', '\"']))
        .collect::<Vec<_>>()
        .join(" ");

    println!("{}", raw);

    // println!(
    //     "{}",
    //     raw.replace("\\n", "\n")
    //         .replace("\\t", "\t")
    //         .replace("\\r", "\r")
    // );

    //     let raw = args
    //     .iter()
    //     .map(|arg| arg.trim_matches(['\'', '\"']))
    //     .collect::<Vec<_>>()
    //     .join(" ");

    // let mut _output = String::new();
    // let out = raw
    //     .replace("\\n", "\n")
    //     .replace("\\t", "\t")
    //     .replace("\\r", "\r");
    // println!("{}", out);
}
