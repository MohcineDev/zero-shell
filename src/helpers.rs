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
