pub fn echo(args: &Vec<String>) {
    let output = args
        .join(" ");

    println!("{}", output)
}
