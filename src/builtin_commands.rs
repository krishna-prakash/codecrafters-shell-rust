pub mod echo;
pub mod builtin_types;
pub enum BuiltinCommands {
    Echo(Vec<String>),
    Type(Vec<String>),
    Exit,
    Pwd(String),
    NotFound(String, Vec<String>)
}

impl From<(String, Vec<String>)> for BuiltinCommands {
    fn from((command, arguments): (String, Vec<String>)) -> Self {
        match command.as_str() {
            "echo" => Self::Echo(arguments),
            "type" => Self::Type(arguments),
            "exit" => Self::Exit,
            "pwd" => Self::Pwd(command),
            _ => BuiltinCommands::NotFound(command, arguments)
        }
    }
}