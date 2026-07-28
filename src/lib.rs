mod utilities;
mod errors;
use std::io::{self, Write};

use anyhow::Result;

use crate::{errors::CustomErrors, utilities::{get_user_input, print_error}};

pub fn run() -> Result<()> {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let user_input = get_user_input()?;
        let error_message = CustomErrors::CommandNotFound(user_input);
        print_error(error_message);
    }

    #[allow(unreachable_code)]
    Ok(())
}