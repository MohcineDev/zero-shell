use ctrlc;
use zero_shell::*;

// zid hada f toml rah gla3to dali des errors
// users = "0.11.0"

fn main() {
    // /ctrl+c
    let _ = ctrlc::set_handler(move || {
        println!("");
        // print_propmt(&format!("~{} $ ", current_dir_name())) 
        print_propmt(&format!("$ ")) 

    });

    print_welcome_msg();
    loop {
        //   print_propmt();
        let input = read_input();
        process_command(&input);
    }
}
