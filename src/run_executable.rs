use std::fs::DirEntry;

pub fn run_executable(executable: DirEntry, arguments: Vec<String>) {
    let exe_path = executable.path();
    let mut  command  = std::process::Command::new(exe_path);
    command.args(arguments);
    let Ok(mut child_process) = command.spawn() else {
        return;
    };

    let Ok(_result) = child_process.wait() else {
        return;
    };
}