// improve later
pub fn  echo(args: &Vec<String>) { 
    let output = args
        .into_iter()
        .map(|arg| arg.trim_matches(['\'', '\"']).to_owned())
        .collect::<Vec<String>>()
        .join(" ");

    println!("{}", output)
} 
