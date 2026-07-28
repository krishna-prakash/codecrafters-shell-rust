mod utilities;
mod errors;
mod commands;
use std::{io::{self, Write}, process};

use anyhow::Result;

use crate::{commands::Commands, errors::CustomErrors, utilities::{get_user_input, print_error}};

pub fn run() -> Result<()> {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let user_input = get_user_input()?;
        let command = Commands::from(user_input.as_str());

        match command {
            Commands::Exit => process::exit(0),
            Commands::NotFound(command_string) => {
                let error_message = CustomErrors::CommandNotFound(command_string);
                print_error(error_message);
            } 
        }

    }

    #[allow(unreachable_code)]
    Ok(())
}