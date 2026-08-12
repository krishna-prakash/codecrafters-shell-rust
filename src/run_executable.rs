use std::{fs::DirEntry};

pub fn run_executable(executable: DirEntry, arguments: Option<Vec<String>>) {
    let exe = executable.file_name();
    let mut  command  = std::process::Command::new(exe);
    if let Some(arguments) = arguments {
        command.args(arguments);
    }
    
    let Ok(mut child_process) = command.spawn() else {
        return;
    };

    let Ok(_result) = child_process.wait() else {
        return;
    };
}