pub fn echo(input: Vec<String>) {
    let output = input
        .into_iter()
        .map(|arg| arg.trim_matches(['\'', '\"']).to_owned())
        .collect::<Vec<String>>()
        .join(" ");

    println!("{}", output)
}
