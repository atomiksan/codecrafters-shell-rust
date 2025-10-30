#[allow(unused_imports)]
use std::io::{self, Write};

enum BuiltinCommand {
    Echo,
    Exit,
    Type,
    Unknown,
}

impl BuiltinCommand {
    fn from_str(cmd: &str) -> Self {
        match cmd {
            "echo" => BuiltinCommand::Echo,
            "exit" => BuiltinCommand::Exit,
            "type" => BuiltinCommand::Type,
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

        let parts: Vec<&str> = {
            let this = &command;
            this.trim_matches(char::is_whitespace)
        }
        .split_whitespace()
        .collect();

        if parts.is_empty() {
            continue;
        }

        //this comment is turd
        let cmd = BuiltinCommand::from_str(parts[0]);
        match cmd {
            BuiltinCommand::Echo => {
                println!("{}", parts[1..].join(" "))
            }
            BuiltinCommand::Exit => {
                break;
            }
            BuiltinCommand::Type => {
                let builtins = BuiltinCommand::from_str(parts[1]);
                match builtins {
                    BuiltinCommand::Unknown => {
                        println!("invalid_command: not found");
                    }
                    _ => {
                        println!("{} is a shell builtin", parts[1]);
                    }
                }
            }
            BuiltinCommand::Unknown => {
                println!("{}: command not found", parts[0]);
            }
        }
    }
}
