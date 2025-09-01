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

pub fn count_backslashes(s: &str) -> usize {
    let mut count: usize = 0;
    for c in s.chars() {
        if c == '\\' {
            count += 1;
        }
    }

    count
}

pub fn trim_backslashes(s: &str) -> String {
    if has_backslash(s) {
        return replace_backslash(s);
    }

    let backslashes_count = count_backslashes(s);
    let (single_q, double_q) = quotes_count(s);

    if single_q == 0 && double_q == 0 && backslashes_count == 0 {
        s.to_string()
    } else {
        if single_q == 2 {
            s.to_string()
        } else {
            if double_q == 2 && backslashes_count == 1 {
                s.to_string()
            } else {
                if backslashes_count == 1 {
                    s.trim_matches('\\').to_string()
                } else {
                    let temp = s.trim_matches('\\');
                    let backslashes = "\\".repeat((backslashes_count as f32 / 2.0) as usize);
                    format!("{}{}", backslashes, temp)
                }
            }
        }
    }
}

pub fn has_backslash(s: &str) -> bool {
    match s.find('\\') {
        Some(i) => {
            if i != 0 {
                true
            } else {
                false
            }
        }
        None => false,
    }
}

pub fn replace_backslash(s: &str) -> String {
    let mut back_slash = String::new();

    for i in s.chars() {
        if i == '\\' {
            back_slash.push('\\')
        }
    }

    let temp = back_slash.clone();

    let backslashes_count = count_backslashes(s);
    let (single_q, double_q) = quotes_count(s);

    if single_q == 0 && double_q == 0 && backslashes_count == 0 {
        back_slash = back_slash.to_string()
    } else {
        if single_q == 2 {
            back_slash = back_slash.to_string()
        } else {
            if double_q == 2 && backslashes_count == 1 {
                back_slash = back_slash.to_string()
            } else {
                if backslashes_count == 1 {
                    back_slash = back_slash.trim_matches('\\').to_string()
                } else {
                    let backslashes = "\\".repeat((backslashes_count as f32 / 2.0) as usize);
                    back_slash = format!("{}{}", backslashes, back_slash.trim_matches('\\'))
                }
            }
        }
    }

    s.replace(&temp, &back_slash)
}
