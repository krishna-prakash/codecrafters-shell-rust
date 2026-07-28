pub mod utilities;
mod errors;
mod commands;

use anyhow::Result;

use crate::{commands::Commands, errors::CustomErrors, utilities::{exit, get_user_command, print_error, print_prompt}};

pub fn run() -> Result<()> {
    loop {
        print_prompt();
        let command = get_user_command()?;
        
        match command {
            Commands::Exit => exit(0), 
            Commands::NotFound(command_string) => {
                let error_message = CustomErrors::CommandNotFound(command_string);
                print_error(error_message);
            } 
        }

    }

    #[allow(unreachable_code)]
    Ok(())
}