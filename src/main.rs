use nix::sys::wait::{waitpid, WaitStatus};
use nix::unistd::{execve, fork, ForkResult};
use std::ffi::CString;
use std::io::{self, ErrorKind, Write};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::{env, fs, os::unix::fs::PermissionsExt};

#[derive(Debug)]
pub struct ExitStatus {
    pub code: Option<i32>,   // exit(code)
    pub signal: Option<i32>, // killed by signal
}

#[derive(Debug)]
pub enum RunResult {
    Foreground(ExitStatus),
}

#[derive(Debug)]
pub enum ExecError {
    ForkFailed,
    ExecFailed,
    WaitFailed,
}

fn run_command(resolved_path: &Path, cmd: &str, args: &[&str]) -> Result<RunResult, ExecError> {
    // ---- Build argv ----
    // argv[0] = cmd as typed, not full path
    let mut argv = Vec::new();
    argv.push(CString::new(cmd).unwrap());
    for &arg in args {
        argv.push(CString::new(arg).unwrap());
    }

    // ---- Build env ----
    let envp: Vec<CString> = env::vars()
        .map(|(k, v)| CString::new(format!("{}={}", k, v)).unwrap())
        .collect();

    // ---- Build path ----
    let path_cstr =
        CString::new(resolved_path.as_os_str().as_bytes()).expect("path contains NUL byte");

    match unsafe { fork() } {
        Ok(ForkResult::Child) => {
            // ---- CHILD ----
            execve(&path_cstr, &argv, &envp).unwrap_or_else(|err| {
                eprintln!("exec failed: {}", err);
                std::process::exit(1);
            });
            unreachable!();
        }

        Ok(ForkResult::Parent { child }) => {
            // ---- PARENT ----
            match waitpid(child, None) {
                Ok(status) => {
                    let exit_status = match status {
                        WaitStatus::Exited(_, code) => ExitStatus {
                            code: Some(code),
                            signal: None,
                        },
                        WaitStatus::Signaled(_, sig, _) => ExitStatus {
                            code: None,
                            signal: Some(sig as i32),
                        },
                        _ => ExitStatus {
                            code: None,
                            signal: None,
                        },
                    };

                    Ok(RunResult::Foreground(exit_status))
                }
                Err(_) => Err(ExecError::WaitFailed),
            }
        }

        Err(_) => Err(ExecError::ForkFailed),
    }
}

enum BuiltinCommand {
    Echo,
    Exit,
    Type,
    Pwd,
    Cd,
    Unknown,
}

impl BuiltinCommand {
    fn from_str(cmd: &str) -> Self {
        match cmd {
            "echo" => BuiltinCommand::Echo,
            "exit" => BuiltinCommand::Exit,
            "type" => BuiltinCommand::Type,
            "pwd" => BuiltinCommand::Pwd,
            "cd" => BuiltinCommand::Cd,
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
            BuiltinCommand::Pwd => {
                match env::current_dir() {
                    Ok(path) => println!("{}", path.display()),
                    Err(_) => println!("pwd: error fetching current directory"),
                }
                Some(true)
            }
            BuiltinCommand::Cd => {
                let target = match args.first() {
                    None | Some(&"~") => match env::var("HOME") {
                        Ok(home) => home,
                        Err(_) => {
                            eprintln!("cd: HOME not set");
                            return Some(true);
                        }
                    },
                    Some(arg) if arg.starts_with("~/") => match env::var("HOME") {
                        Ok(home) => format!("{}/{}", home, &arg[2..]),
                        Err(_) => {
                            eprintln!("cd: HOME not set");
                            return Some(true);
                        }
                    },
                    Some(arg) => arg.to_string(),
                };
                if let Err(err) = env::set_current_dir(&target) {
                    let msg = match err.kind() {
                        ErrorKind::NotFound => "No such file or directory",
                        ErrorKind::PermissionDenied => "Permission denied",
                        _ => "Error",
                    };
                    eprintln!("cd: {}: {}", target, msg);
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
            return (mode & 0o111) != 0;
        }
    }
    false
}

fn read_line(prompt: &str) -> Option<String> {
    print!("{}", prompt);
    let _ = io::stdout().flush();
    let mut s = String::new();
    match io::stdin().read_line(&mut s) {
        Ok(0) => None,
        Ok(_) => Some(s.trim_end().to_string()),
        Err(_) => None,
    }
}

fn main() {
    while let Some(line) = read_line("$ ") {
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
            None => match which_in_path(cmd) {
                Some(path) => {
                    match run_command(&path, cmd, args) {
                        Ok(RunResult::Foreground(status)) => {
                            if let Some(code) = status.code {
                                // later: store this in $?
                                // println!("exit code: {}", code);
                            } else if let Some(sig) = status.signal {
                                eprintln!("terminated by signal {}", sig);
                            }
                        }
                        Err(err) => {
                            eprintln!("execution error: {:?}", err);
                        }
                    }
                }
                None => eprintln!("{}: command not found", cmd),
            },
        }
    }
}
