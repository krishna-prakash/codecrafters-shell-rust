use std::{io::{self, Write}};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();
        command = command.trim().to_string();
        if command == "exit" {
            break;
        }

        if command.starts_with("echo ") {
            println!("{}", &command[5..]);
            continue;
        }

        if command.starts_with("type ") {
            let arr = ["type", "echo", "exit"];
            let inp = &command[5..];

            if arr.contains(&inp) {
                println!("{} is a shell builtin", &inp);
            } else {
                println!("{} not found", &inp);
            }

            continue;
        }

        println!("{}: command not found", command.trim());
    }
}
