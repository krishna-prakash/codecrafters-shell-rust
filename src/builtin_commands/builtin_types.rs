use std::{os::unix::fs::MetadataExt, path::PathBuf};

use crate::{builtin_commands::{BuiltinCommands, echo::echo}, utilities::{exit, find_file}};

pub fn builtin_type(arguments: Vec<String>, paths:  &[PathBuf]) {
    let command_input = arguments.first().cloned().unwrap_or_default();
    let command = BuiltinCommands::from((command_input.clone(), vec![]));
    let mut message = vec![];

    message.push(command_input.clone());

    if matches!(command, BuiltinCommands::NotFound(_)) {
        if let Some(dir_entry) = find_file(&command_input, paths) {
            let Ok(metadata) = dir_entry.metadata() else {
                echo(&["Error", "unable to get the metadata"]);
                exit(1);
                return;
            };    
            let mode = metadata.mode();
            let user_exec    = mode & 0o100 != 0;
            let group_exec    = mode & 0o010 != 0;
            let other_exec    = mode & 0o001 != 0;
    
            if user_exec && group_exec && other_exec {

                let path_buf = dir_entry.path();
                let path = path_buf.into_os_string().into_string().unwrap_or("Unknown path".to_owned());
        
                message.push(" is ".to_owned());
                message.push(path);
            }
        } else {
            message.push(": not found".to_owned());
        }    
    } else {
        message.push(" is a shell builtin".to_owned());
    }

    let msg = message.join("");

    echo(&[&msg]);
}