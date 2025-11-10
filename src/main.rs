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

impl BuiltinCommand {
    fn execute(&self, args: &[&str]) -> bool {
        match self {
            BuiltinCommand::Echo => {
                println!("{}", args.join(" "));
                true
            }
            BuiltinCommand::Exit => false,

            BuiltinCommand::Type => {
                if args.is_empty() {
                    eprintln!("type: missing operand");
                    return true;
                }
                for &arg in args {
                    let builtin = BuiltinCommand::from_str(arg);
                    match builtin {
                        BuiltinCommand::Unknown => {
                            println!("{}: not found", arg);
                        }
                        _ => {
                            println!("{} is a shell builtin", arg);
                        }
                    }
                }
                true
            }
            BuiltinCommand::Unknown => {
                eprintln!("command not found");
                true
            }
        }
    }
}

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("failed to read line");

        let parts: Vec<&str> = input.trim().split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }

        let cmd = BuiltinCommand::from_str(parts[0]);
        let should_continue = cmd.execute(&parts[1..]);

        if !should_continue {
            break;
        }
    }
}
