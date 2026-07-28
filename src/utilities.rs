use std::{fmt::Display, io};

use anyhow::{Context, Result};

pub fn get_user_input() -> Result<String> {
    let mut user_input = String::new();
    io::stdin().read_line(&mut user_input).context("read user input")?;
    Ok(user_input.trim().to_string())
}

pub fn print_error(message: impl Display) {
    eprintln!("{message}");
}