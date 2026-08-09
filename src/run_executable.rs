use std::{fs::DirEntry, os::unix::process::CommandExt};

pub fn run_executable(executable: DirEntry, arguments: Vec<String>) {
    let exe = executable.file_name();
    let mut  command  = std::process::Command::new(exe);
    // println!("{:?}", arguments);
    // println!("file name {:?}", executable.file_name());
    command.args(arguments);
    let Ok(mut child_process) = command.spawn() else {
        return;
    };

    let Ok(_result) = child_process.wait() else {
        return;
    };
}