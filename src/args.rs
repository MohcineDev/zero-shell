#[derive(Debug)]
pub struct Input {
    pub command: String,
    pub args: Vec<String>,
    
}

impl Input {
    pub fn new(mut input: String) -> Self {
        let mut args: Vec<String> = Vec::new();
        let mut current = String::new();
        let mut in_quotes = false;
        input = input.trim_end().to_string();

        for c in input.chars() {
            match c {
                '"' => {
                    in_quotes = !in_quotes;
                }
                ' ' | '\t' if !in_quotes => {
                    if !current.is_empty() {
                        args.push(current.clone());
                        current.clear();
                    }
                }
                _ => {
                    current.push(c);
                }
            }
        }

        if !current.is_empty() {
            args.push(current);
        }
        Self {
            command: args.remove(0).trim_end().to_string(),
            args: args,
        }
    }
}
