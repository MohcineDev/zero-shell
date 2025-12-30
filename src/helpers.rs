// Reads a line from stdin and returns it as a Result
pub fn get_input(input: &mut String) -> Result<String, String> {
    match std::io::stdin().read_line(input) {
        Ok(bytes) => {
            if bytes == 0 {
                println!("");
                Err("EOF".to_string()) // Return EOF if no input is read
            } else {
                Ok(input.to_string()) // Return the input string
            }
        }
        Err(error) => Ok(format!("Error reading input: {}", error)), // Return error message
    }
}

// Counts the number of single and double quotes in the input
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

// Validates whether quotes are balanced and correctly paired
pub fn are_quotes_valid(single_q: usize, double_q: usize) -> bool {
    single_q == 0 && double_q == 0
        || single_q % 2 == 0 && double_q % 2 == 0
        || double_q % 2 == 0
        || single_q % 2 == 0
}

// Retrieves the current working directory as a string
pub fn get_current_dir() -> String {
    match std::env::current_dir() {
        Ok(current_dir) => current_dir.display().to_string(),
        Err(_) => String::from("Error: Error getting the current directory"), // Error handling
    }
}

// Gets the name of the current directory (last part of the path)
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
        None => "/".to_string(), // Return "/" if no directory name is found
    }
}

// Counts the number of backslashes in a string
pub fn count_backslashes(s: &str) -> usize {
    let mut count: usize = 0;
    for c in s.chars() {
        if c == '\\' {
            count += 1;
        }
    }
    count
}

// Trims backslashes in the string based on certain conditions
pub fn trim_backslashes(s: &str) -> String {
    if has_backslash(s) {
        return replace_backslash(s); // Handle backslash replacement if present
    }

    let backslashes_count = count_backslashes(s);
    let (single_q, double_q) = quotes_count(s);

    // Return string with appropriate trimming based on backslashes and quotes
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

// Checks if a string contains a backslash
pub fn has_backslash(s: &str) -> bool {
    match s.find('\\') {
        Some(i) => i != 0, // Return true if backslash is found, but not at the start
        None => false,
    }
}

// Replaces backslashes in the string following specific rules
pub fn replace_backslash(s: &str) -> String {
    let mut back_slash = String::new();

    for i in s.chars() {
        if i == '\\' {
            back_slash.push('\\'); // Add backslashes to new string
        }
    }

    let temp = back_slash.clone();
    let backslashes_count = count_backslashes(s);
    let (single_q, double_q) = quotes_count(s);

    // Replace backslashes based on the conditions of quotes and backslash count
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

    s.replace(&temp, &back_slash) // Replace backslashes in the original string
}
