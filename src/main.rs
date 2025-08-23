 
use zero_shell::*;

fn main() {
    print_welcome_msg();
    loop {
        print_propmt();
        let input = read_input();
        process_command(&input);
    }
}
