pub fn get_input(input: &mut String) -> Result<String, String> {
    match std::io::stdin().read_line(input) {
        Ok(bytes) => {
            if bytes == 0 {
                println!("");
                Err("EOF".to_string())
            } else {
                Ok(input.to_string())
            }
        }
        Err(error) => Ok(format!("Error reading input: {}", error)),
    }
}

pub fn quotes_count(input: &str) -> (usize, usize) {
    let mut single_q: usize = 0;
    let mut double_q: usize = 0;

    for c in input.chars() {
        if c == '\'' {
            single_q += 1;
        }

        if c == '\"' {
            double_q += 1;
        }
    }

    (single_q, double_q)
}

pub fn are_quotes_valid(single_q: usize, double_q: usize) -> bool {
    single_q == 0 && double_q == 0
        || single_q % 2 == 0 && double_q % 2 == 0
        || double_q % 2 == 0
        || single_q % 2 == 0
}

pub fn get_current_dir() -> String {
    match std::env::current_dir() {
        Ok(current_dir) => current_dir.display().to_string(),
        Err(_) => String::from("Error: Error getting the curent directory"),
    }
}

pub fn current_dir_name() -> String {
    let curr = get_current_dir();
    match curr
        .split("/")
        .map(String::from)
        .collect::<Vec<String>>()
        .into_iter()
        .last()
    {
        Some(dir) => dir,
        None => "/".to_string(),
    }
}
