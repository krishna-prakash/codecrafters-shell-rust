use std::{env::{self, split_paths}, fmt::Display, fs::DirEntry, io::{self, Write}, os::unix::fs::MetadataExt, path::PathBuf, process};

use anyhow::{Context, Result, bail};

use crate::builtin_commands::{BuiltinCommands};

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

pub fn get_user_command() -> Result<BuiltinCommands> {
    let user_input = get_user_input()?;
    let mut split_user_input = user_input.split_whitespace();
    let command = split_user_input.next().unwrap_or(" ").to_owned();
    let arguments = split_user_input.map(ToOwned::to_owned).collect::<Vec<String>>();
    let command = BuiltinCommands::from((command, arguments));
    
    Ok(command)
}

pub fn exit(code: i32) {
    process::exit(code);
}

pub fn get_path() -> Result<Vec<PathBuf>> {
    let path = env::var("PATH").context("reading the path")?;
    let split_paths = split_paths(&path)
        .map(|path| 
            if path.is_file(){ 
                bail!("Path environment is malformed") 
            } else { 
                // println!("{:?}", path);
                Ok(path) 
            });
        

    split_paths.collect()
}

pub fn find_file(name: &str, paths: &[PathBuf]) -> Option<DirEntry> {
    for path in paths {
        let Ok(directory) = std::fs::read_dir(path) else {
            continue;
        };

        for dir_entry in directory {
            let Ok(dir_entry) = dir_entry else {
                continue;
            };

            let file_name = dir_entry.file_name();

            if name == file_name && if_exe(&dir_entry) {
                return Some(dir_entry);
            }
        }
    }

    None
}

pub fn if_exe(dir_entry: &DirEntry) -> bool {
    let Ok(metadata ) = dir_entry.metadata() else {
        return false
    };

    let mode = metadata.mode();
    let user_exec    = mode & 0o100 != 0;
    let group_exec    = mode & 0o010 != 0;
    let other_exec    = mode & 0o001 != 0;

    if user_exec && group_exec && other_exec {
        true
    } else {
        false
    }
}

pub fn find_executable_file(name: &str, paths: &[PathBuf]) -> Option<DirEntry> {
    let dir_entry = find_file(name, paths)?;
    let metadata = dir_entry.metadata().ok()?;
    let mode = metadata.mode();
    let user_exec    = mode & 0o100 != 0;
    let group_exec    = mode & 0o010 != 0;
    let other_exec    = mode & 0o001 != 0;

    if user_exec && group_exec && other_exec {
        Some(dir_entry)
    } else {
        None
    }

}