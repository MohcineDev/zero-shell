use std::env;

use crate::helpers::*;

#[derive(Debug)]
pub struct Input {
    pub command: String,
    pub args: Vec<String>,
}

impl Input {
    // Creates a new Input instance by parsing the input string into command and arguments
    pub fn new(input: String) -> Self {
        let mut command_parts = Self::parse(&input); // Parse the input string into command parts

        Self {
            command: command_parts
                .remove(0) // The first part is the command
                .trim_matches([' ', '\n', '\r', '\'', '\"']) // Remove leading/trailing whitespace and quotes
                .to_string(),
            args: command_parts,  
        }
    }

    // Parses the input string into individual command and argument components
    pub fn parse(input: &str) -> Vec<String> {
        let default = env::var("HOME").unwrap_or("/home".to_string()); // Default to "/home" if $HOME is not set
        
        // If there are no unbalanced quotes, split by spaces and return parts
        if quotes_count(input).0 < 2 && quotes_count(input).1 < 2 {
            return input
                .split(' ') // Split input by spaces
                .filter(|s| !s.trim().is_empty()) // Remove empty parts
                .map(|s| String::from(trim_backslashes(s.trim_matches(['\n', '\'', '\"'])).replacen('~', &default, 1))) // Replace '~' with $HOME
                .collect();
        }

        // Initialize variables for word parsing with quotes handling
        let mut words: Vec<String> = Vec::new();
        let mut word: String = String::new();
        let mut single_q: usize = 0; // Single quote count
        let mut double_q: usize = 0; // Double quote count
        let mut double_q_found: bool = false; // Flag for double quote completion
        let mut single_q_found: bool = false; // Flag for single quote completion
        let mut space_found: bool = false; // Flag for space detection

        // Iterate over each character in the input
        for c in input.chars() {
            // Handle space outside quotes
            if single_q == 0 && double_q == 0 && c == ' ' {
                space_found = true
            }

            // Handle double quote
            if single_q == 0 && c == '"' {
                double_q += 1;
            }

            // Handle single quote
            if double_q == 0 && c == '\'' {
                single_q += 1;
            }

            // Mark when double quote ends
            if double_q != 0 && double_q % 2 == 0 {
                double_q_found = true
            }

            // Mark when single quote ends
            if single_q != 0 && single_q % 2 == 0 {
                single_q_found = true
            }

            word.push(c); // Build current word

            // Process word if space is found and no quotes are open
            if space_found {
                if !word.trim().is_empty() {
                    words.push(trim_backslashes(word.trim())); // Add the word to the list
                    word = String::new();
                }

                // Reset flags after processing word
                space_found = false;
                single_q_found = false;
                double_q_found = false;
                single_q = 0;
                double_q = 0
            }
 
            if single_q_found {
                let temp = trim_backslashes(word
                    .trim()) // Remove backslashes  
                    .split('\'') // Split by single quote
                    .map(String::from)
                    .collect::<Vec<String>>()
                    .join("");  

                if !temp.is_empty() {
                    words.push(temp); 
                    word = String::new();
                }

 
                space_found = false;
                single_q_found = false;
                double_q_found = false;
                single_q = 0;
                double_q = 0
            }

            // Process word if double quote is closed
            if double_q_found {
                let temp = trim_backslashes(word
                    .trim()) // Remove backslashes from word
                    .split('"') // Split by double quote
                    .map(String::from)
                    .collect::<Vec<String>>()
                    .join(""); // Join parts without double quote

                if !temp.is_empty() {
                    words.push(temp); // Add to words list
                    word = String::new();
                }

                // Reset flags for double quote handling
                space_found = false;
                double_q_found = false;
                single_q_found = false;
                double_q = 0;
                single_q = 0
            }
        }

        // Add any remaining word (after last space or quote)
        if !word.trim().is_empty() {
            words.push(trim_backslashes(word.trim()));
        }
        
        words 
    }
}
