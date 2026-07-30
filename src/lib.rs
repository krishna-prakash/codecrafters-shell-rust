pub mod utilities;
mod errors;
pub mod commands;
mod echo;
mod builtin_types;

use anyhow::Result;

use crate::{builtin_types::builtin_type, commands::Commands, echo::echo, errors::CustomErrors, utilities::{exit, get_user_command, print_error, print_prompt}};

pub fn run() -> Result<()> {
    loop {
        print_prompt();
        let command = get_user_command()?;
        
        match command {
            Commands::Echo(arguments) => echo(arguments),
            Commands::Type(arguments) => builtin_type(arguments), 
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