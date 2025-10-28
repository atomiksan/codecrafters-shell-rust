#[allow(unused_imports)]
use std::io::{self, Write};

enum BuiltinCommand {
    Echo,
    Exit,
    Unknown,
}

impl BuiltinCommand {
    fn from_str(cmd: &str) -> Self {
        match cmd {
            "echo" => BuiltinCommand::Echo,
            "exit" => BuiltinCommand::Exit,
            _ => BuiltinCommand::Unknown,
        }
    }
}

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command = String::new();
        io::stdin()
            .read_line(&mut command)
            .expect("failed to read command");

        let parts: Vec<&str> = command.trim().split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }

        let cmd = BuiltinCommand::from_str(parts[0]);
        match cmd {
            BuiltinCommand::Echo => {
                println!("{}", parts[1..].join(" "))
            }
            BuiltinCommand::Exit => {
                break;
            }
            BuiltinCommand::Unknown => {
                println!("{}: command not found", parts[0])
            }
        }
    }
}
