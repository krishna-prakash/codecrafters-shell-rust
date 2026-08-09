use std::{os::unix::fs::MetadataExt, path::PathBuf};

use crate::{builtin_commands::{BuiltinCommands, echo::echo}, utilities::{exit, find_executable_file, find_file}};

pub fn builtin_type(arguments: Vec<String>, paths:  &[PathBuf]) {
    let command_input = arguments.first().cloned().unwrap_or_default();
    let command = BuiltinCommands::from((command_input.clone(), vec![]));
    let mut message = vec![];

    message.push(command_input.clone());

    if matches!(command, BuiltinCommands::NotFound(_, _)) {
        if let Some(dir_entry) = find_executable_file(&command_input, paths) {
            let path_buf = dir_entry.path();
            let path = path_buf.into_os_string().into_string().unwrap_or("Unknown path".to_owned());
    
            message.push(" is ".to_owned());
            message.push(path);
        } else {
            message.push(": not found".to_owned());
        }    
    } else {
        message.push(" is a shell builtin".to_owned());
    }

    let msg = message.join("");

    echo(&[&msg]);
}