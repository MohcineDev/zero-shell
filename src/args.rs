use crate::helpers::*;

#[derive(Debug)]
pub struct Input {
    pub command: String,
    pub args: Vec<String>,
}

// impl Input {
//     pub fn new(mut input: String) -> Self {
//         let mut args: Vec<String> = Vec::new();
//         let mut current = String::new();
//         let mut in_quotes = false;
//         input = input.trim_end().to_string();

//         for c in input.chars() {
//             match c {
//                 '"' => {
//                     in_quotes = !in_quotes;
//                 }
//                 ' ' | '\t' if !in_quotes => {
//                     if !current.is_empty() {
//                         args.push(current.clone());
//                         current.clear();
//                     }
//                 }
//                 _ => {
//                     current.push(c);
//                 }
//             }
//         }

//         if !current.is_empty() {
//             args.push(current);
//         }
//         Self {
//             command: args.remove(0).trim_end().to_string(),
//             args: args,
//         }
//     }
// }

impl Input {
    pub fn new(input: String) -> Self {
        let mut command_parts = Self::parse(&input);
        if command_parts.len() > 0 {
            Self {
                command: command_parts
                    .remove(0)
                    .trim_matches([' ', '\n', '\r', '\'', '\"'])
                    .to_string(),
                args: command_parts,
            }
        } else {
            Self {
                command: String::new(),
                args: Vec::new(),
            }
        }
    }

    pub fn parse(input: &str) -> Vec<String> {
        // println!("{}", input);

        if quotes_count(input).0 < 2 && quotes_count(input).1 < 2 {
            return input
                .split(' ')
                .filter(|s| !s.trim().is_empty())
                .map(|s| trim_backslashes(s.trim_matches(['\n', '\'', '\"'])))
                .collect();
        }

        let mut words: Vec<String> = Vec::new();
        let mut word: String = String::new();
        let mut single_q: usize = 0;
        let mut double_q: usize = 0;
        let mut double_q_found: bool = false;
        let mut single_q_found: bool = false;
        let mut space_found: bool = false;

        for c in input.chars() {
            if single_q == 0 && double_q == 0 && c == ' ' {
                space_found = true
            }

            if single_q == 0 && c == '"' {
                double_q += 1;
            }

            if double_q == 0 && c == '\'' {
                single_q += 1;
            }

            if double_q != 0 && double_q % 2 == 0 {
                double_q_found = true
            }

            if single_q != 0 && single_q % 2 == 0 {
                single_q_found = true
            }

            word.push(c);

            if space_found {
                if !word.trim().is_empty() {
                    words.push(trim_backslashes(&word.trim()));
                    word = String::new();
                }

                space_found = false;
                single_q_found = false;
                double_q_found = false;
                single_q = 0;
                double_q = 0
            }

            if single_q_found {
                let temp = trim_backslashes(
                    &word
                        .split('\'')
                        .map(String::from)
                        .collect::<Vec<String>>()
                        .join(""),
                );

                if !temp.trim().is_empty() {
                    words.push(temp);
                    word = String::new();
                }

                space_found = false;
                single_q_found = false;
                double_q_found = false;
                single_q = 0;
                double_q = 0
            }

            if double_q_found {
                let temp = trim_backslashes(
                    &word
                        .split('"')
                        .map(String::from)
                        .collect::<Vec<String>>()
                        .join(""),
                );

                if !temp.trim().is_empty() {
                    words.push(temp);
                    word = String::new();
                }

                space_found = false;
                double_q_found = false;
                single_q_found = false;
                double_q = 0;
                single_q = 0
            }
        }
        if !word.trim().is_empty() {
            words.push(trim_backslashes(word.trim()));
        }

        words
    }
}
