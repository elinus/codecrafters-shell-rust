mod builtins;
mod external;

use crate::{
    commands::{
        builtins::{cd::cd, echo::echo, pwd::pwd, type_cmd::type_cmd, BUILTINS},
        external::run_external,
    },
    parser::ast::{BuiltinCmd, Command, RedirectTarget},
};

use std::{
    fs::File,
    fs::OpenOptions,
    io::Write,
    process::{Command as SysCmd, Stdio},
};

pub fn execute(cmd: Command) -> bool {
    match cmd {
        Command::Redirect {
            cmd,
            stdout,
            stderr,
        } => {
            if let Err(e) = execute_with_redirect(*cmd, stdout, stderr) {
                eprintln!("redirection error: {}", e);
            }
            return true;
        }

        Command::Builtin(b) => match b {
            BuiltinCmd::Exit => return false,

            BuiltinCmd::Pwd => pwd(),

            BuiltinCmd::Cd(path) => cd(&path),

            BuiltinCmd::Echo(args) => {
                println!("{}", echo(&args));
            }

            BuiltinCmd::Type(args) => {
                for line in type_cmd(&args, BUILTINS) {
                    println!("{line}");
                }
            }
        },

        Command::External { program, args } => {
            if !run_external(&program, &args) {
                println!("{}: command not found", program);
            }
        }
    }

    true
}

fn execute_with_redirect(
    cmd: Command,
    stdout: Option<RedirectTarget>,
    stderr: Option<RedirectTarget>,
) -> std::io::Result<()> {
    match cmd {
        // ---------------- BUILTIN: ECHO ----------------
        Command::Builtin(BuiltinCmd::Echo(args)) => {
            let output = echo(&args);

            if let Some(ref target) = stdout {
                let mut f = open_file(target)?;
                writeln!(f, "{output}")?;
            } else {
                println!("{output}");
            }

            // echo has no stderr → just ensure file exists if requested
            if let Some(ref target) = stderr {
                let _ = open_file(target)?;
            }
        }

        // ---------------- BUILTIN: TYPE ----------------
        Command::Builtin(BuiltinCmd::Type(args)) => {
            let lines = type_cmd(&args, BUILTINS);

            if let Some(ref target) = stdout {
                let mut f = open_file(target)?;
                for line in lines {
                    writeln!(f, "{line}")?;
                }
            } else {
                for line in lines {
                    println!("{line}");
                }
            }

            if let Some(ref target) = stderr {
                let _ = open_file(target)?;
            }
        }

        // ---------------- EXTERNAL ----------------
        Command::External { program, args } => {
            let mut cmd = SysCmd::new(program);
            cmd.args(args);

            // stdout
            if let Some(ref target) = stdout {
                let file = open_file(target)?;
                cmd.stdout(Stdio::from(file));
            }

            // stderr
            if let Some(ref target) = stderr {
                let file = open_file(target)?;
                cmd.stderr(Stdio::from(file));
            }

            cmd.spawn()?.wait()?;
        }

        _ => {}
    }

    Ok(())
}

fn open_file(target: &RedirectTarget) -> std::io::Result<File> {
    match target {
        RedirectTarget::Overwrite(path) => OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(path),
        RedirectTarget::Append(path) => OpenOptions::new().create(true).append(true).open(path),
    }
}
