use ctrlc;
use zero_shell::*;

fn main() {
    // handle for Ctrl+C to print an empty line and then show the prompt again
    let _ = ctrlc::set_handler(move || {
        println!("");
        print_propmt(&format!("$ ")) // Show prompt again after Ctrl+C
    });

    // Print a welcome message when the shell starts
    print_welcome_msg();

    // Start the command loop
    loop {
        let input = read_input(); // Read input from user
        process_command(&input);  // Process the entered command
    }
}
