use crate::{commands::Commands, echo::echo};

pub fn builtin_type(arguments: Vec<String>) {
    let command_input = arguments.first().cloned().unwrap_or_default();
    let command = Commands::from((command_input.clone(), vec![]));
    let mut message = vec![];

    message.push(command_input);

if matches!(command, Commands::NotFound(_)) {
        message.push(format!(": not found"));
    } else {
        message.push(" is a shell builtin".to_owned());
    }

    let msg = message.join("");

    echo(vec![msg]);
}