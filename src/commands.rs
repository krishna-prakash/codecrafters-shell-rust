pub enum Commands {
    Echo(Vec<String>),
    Exit,
    NotFound(String)
}

impl From<(String, Vec<String>)> for Commands {
    fn from((command, arguments): (String, Vec<String>)) -> Self {
        match command.as_str() {
            "echo" => Self::Echo(arguments),
            "exit" => Self::Exit,
            _ => Commands::NotFound(command)
        }
    }
}