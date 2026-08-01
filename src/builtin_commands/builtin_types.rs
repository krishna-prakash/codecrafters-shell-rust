use std::path::PathBuf;

use crate::builtin_commands::{BuiltinCommands, echo::echo};

pub fn builtin_type(arguments: Vec<String>, paths: Vec<PathBuf>) {
    let command_input = arguments.first().cloned().unwrap_or_default();
    let command = BuiltinCommands::from((command_input.clone(), vec![]));
    let mut message = vec![];

    message.push(command_input);

if matches!(command, BuiltinCommands::NotFound(_)) {
        message.push(format!(": not found"));
        for path in paths {
            let Ok(dir_entries) = std::fs::read_dir(path) else {
                echo(&[""]);
                continue;
            };

        }
    } else {
        message.push(" is a shell builtin".to_owned());
    }

    let msg = message.join("");

    echo(&[&msg]);
}