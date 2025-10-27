#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command = String::new();
        io::stdin()
            .read_line(&mut command)
            .expect("failed to read command");

        if command.trim() == "exit 0" {
            break;
        }
        println!("{}: command not found", command.trim())
    }
}
