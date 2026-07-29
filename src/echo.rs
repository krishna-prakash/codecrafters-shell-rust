pub fn echo(arguments: Vec<String>) {
    let message = arguments.join(" ");
    println!("{message}");
}