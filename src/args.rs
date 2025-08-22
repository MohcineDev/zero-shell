#[derive(Debug)]
pub struct Args {
    pub command: String,
    pub args: Vec<String>,
}

impl Args {
    pub fn new(input: String) -> Self {
        let mut command_parts: Vec<String> =
            input.split(' ').map(|s| String::from(s.trim())).collect();

        Self {
            command: command_parts.remove(0),
            args: command_parts,
        }
    }
}
