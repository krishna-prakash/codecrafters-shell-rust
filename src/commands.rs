pub enum Commands {
    Exit,
    NotFound(String)
}

impl From<&str> for Commands {
    fn from(user_input: &str) -> Self {
        match user_input {
            "exit" => Self::Exit,
            _ => Commands::NotFound(user_input.to_owned())
        }
    }
}