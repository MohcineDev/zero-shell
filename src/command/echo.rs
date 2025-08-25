pub fn echo(args: &Vec<String>) {
    // let raw = args
    //     .iter()
    //     .map(|arg| arg.trim_matches(['\'', '\"']))
    //     .collect::<Vec<_>>()
    //     .join(" ");

    // let mut output = String::new();
    // let mut chars = raw.chars().peekable(); // look at the next char without consuming it

    // while let Some(c) = chars.next() {
    //     //Advances the iterator and returns the next value
    //     if c != '\\' {
    //         output.push(c);
    //         continue;
    //     }

    //     // count backslashes
    //     let mut count = 1;
    //     // count \ that is next to an other \
    //     while chars.peek() == Some(&'\\') {
    //         chars.next();
    //         count += 1;
    //     }

    //     match chars.peek() {
    //         Some('n') if count % 2 == 0 => {
    //             chars.next();
    //             output.push('\n');
    //         }
    //         Some('t') if count % 2 == 0 => {
    //             chars.next();
    //             output.push('\t');
    //         }
    //         Some(&ch) => {
    //             // output.push_str(&"\\");
    //             output.push_str(&"\\".repeat(count - 1));
    //             output.push(ch);
    //             chars.next();
    //         }
    //         None => output.push_str(&"\\"),
    //         // None => output.push_str(&"\\".repeat(count)),
    //     }
    // }

    println!("{}", args.join(" "));
}
