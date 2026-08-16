pub mod utilities;
pub mod builtin_commands;
mod run_executable;
mod errors;

use anyhow::{Context, Result};

use crate::{builtin_commands::{BuiltinCommands, builtin_types::builtin_type, echo::echo}, errors::CustomErrors, utilities::{exit, find_file, get_path, get_user_command, print_error, print_prompt}};

pub fn run() -> Result<()> {
    let path = get_path().context("getting paths")?;
    loop {
        print_prompt();
        let command = get_user_command()?;
        
        match command {
            BuiltinCommands::Pwd => {
                let current_dir = std::env::current_dir().unwrap();
                println!("{}", current_dir.display());
            },
            BuiltinCommands::Cd(arguments) => {
                // find if the arguments shared are valid
                // let mut args = arguments.iter();
                // let first = args.next().unwrap();
                let first = arguments.first().unwrap();
                let p = std::fs::exists(first).unwrap();
                if p == true {
                    std::env::set_current_dir(first)?;
                } else {
                    println!("cd: {}: No such file or directory", first);
                }
            } 
            BuiltinCommands::Echo(arguments) => echo(&arguments),
            BuiltinCommands::Type(arguments) => builtin_type(arguments, &path), 
            BuiltinCommands::Exit => exit(0), 
            BuiltinCommands::NotFound(command_string, arguments) => {
                if let Some(executable) = find_file(&command_string, &path) {
                    run_executable::run_executable(executable, Some(arguments));
                } else {
                    let error_message = CustomErrors::CommandNotFound(command_string);
                    print_error(error_message);
                }
            } 
        }

    }

    #[allow(unreachable_code)]
    Ok(())
}