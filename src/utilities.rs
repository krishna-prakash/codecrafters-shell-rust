use std::{fmt::Display, io::{self, Write}, process};

use anyhow::{Context, Result};

use crate::commands::Commands;

pub fn get_user_input() -> Result<String> {
    let mut user_input = String::new();
    io::stdin().read_line(&mut user_input).context("read user input")?;
    Ok(user_input.trim().to_string())
}

pub fn print_error(message: impl Display) {
    eprintln!("{message}");
}

pub fn print_prompt() {
    print!("$ ");
    io::stdout().flush().unwrap();
}

pub fn get_user_command() -> Result<Commands> {
    let user_input = get_user_input()?;
    let command = Commands::from(user_input.as_str());
    
    Ok(command)
}

pub fn exit(code: i32) {
    process::exit(code);
}