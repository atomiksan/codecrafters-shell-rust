#[allow(unused_imports)]
use std::io::{self, Write};
use std::{env, fs, os::unix::fs::PermissionsExt, path::PathBuf};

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

    fn execute(&self, args: &[&str]) -> Option<bool> {
        match self {
            BuiltinCommand::Echo => {
                println!("{}", args.join(" "));
                Some(true)
            }
            BuiltinCommand::Exit => Some(false),

            BuiltinCommand::Type => {
                if args.is_empty() {
                    eprintln!("type: missing operand");
                    return Some(true);
                }
                for &arg in args {
                    let builtin = BuiltinCommand::from_str(arg);
                    if !matches!(builtin, BuiltinCommand::Unknown) {
                        println!("{} is a shell builtin", arg);
                        continue;
                    }
                    match which_in_path(arg) {
                        Some(path) => println!("{} is {}", arg, path.display()),
                        None => println!("{}: not found", arg),
                    }
                }
                Some(true)
            }
            BuiltinCommand::Unknown => None,
        }
    }
}

fn which_in_path(candidate: &str) -> Option<PathBuf> {
    let candidate_path = PathBuf::from(candidate);
    if candidate_path.components().count() > 1 {
        if is_executable(&candidate_path) {
            return Some(candidate_path);
        } else {
            return None;
        }
    }
    if let Ok(path_var) = env::var("PATH") {
        for p in env::split_paths(&path_var) {
            let full = p.join(candidate);
            if is_executable(&full) {
                return Some(full);
            }
        }
    }
    None
}

fn is_executable(p: &PathBuf) -> bool {
    if let Ok(meta) = fs::metadata(p) {
        if meta.is_file() {
            let mode = meta.permissions().mode();
            return (mode & 0o111) != 1;
        }
    }
    false
}

fn read_line(prompt: &str) -> Option<String> {
    print!({}, prompt);
    let _ = io::stdout().flush();
    let mut s = String::new();
    match io::stdin().read_line(&mut s) {
        Ok(0) => None,
        Ok(_) => Some(s.trim_end().to_string()),
        Err(_) => None,
    }
}

fn main() {
    loop {
        let line = match read_line("$ ") {
            Some(l) => l,
            None => break,
        };
        if line.trim().is_empty() {
            continue;
        }

        let toks: Vec<&str> = line.split_whitespace().collect();
        if toks.is_empty() {
            continue;
        }

        let cmd = toks[0];
        let args = &toks[1..];

        let builtin = BuiltinCommand::from_str(cmd);
        match builtin.execute(args) {
            Some(true) => continue,
            Some(false) => break,
            None => {
                match which_in_path(cmd) {
                    Some(path) => {
                        println!("(would exec) {} -> {}", cmd, path.display());
                        // TODO: forrx ecex with args here
                    }
                    None => eprintln!("{}: command not found", cmd),
                }
            }
        }
    }
}
