use std::{fmt::Display, io::Write};

pub fn echo(arguments: &[impl Display]) {
    let mut inputs = arguments.iter();
    if let Some(input) = inputs.next() {
        print!("{input}");
    } 

    for input in inputs {
        print!(" {input}");
    }

    print!("\r\n");
    std::io::stdout().flush().unwrap();
}