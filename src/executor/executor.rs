use crate::{
    executor::{
        builtins::{BUILTINS, cd::cd, echo::echo, pwd::pwd, type_cmd::type_cmd},
        external::run_external,
    },
    parser::ast::{BuiltinCmd, Command},
};

use std::{
    fs::File,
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
    stdout_path: Option<String>,
    stderr_path: Option<String>,
) -> std::io::Result<()> {
    match cmd {
        Command::Builtin(BuiltinCmd::Echo(args)) => {
            let output = echo(&args);

            // stdout redirected? write to file, else print
            if let Some(path) = stdout_path {
                let mut f = File::create(path)?;
                writeln!(f, "{output}")?;
            } else {
                println!("{output}");
            }

            // echo has no stderr → ignore stderr_path

            if let Some(path) = stderr_path {
                let _ = File::create(path)?;
            }
        }

        Command::Builtin(BuiltinCmd::Type(args)) => {
            let lines = type_cmd(&args, BUILTINS);

            if let Some(path) = stdout_path {
                let mut f = File::create(path)?;
                for line in lines {
                    writeln!(f, "{line}")?;
                }
            } else {
                for line in lines {
                    println!("{line}");
                }
            }

            if let Some(path) = stderr_path {
                let _ = File::create(path)?;
            }
        }

        Command::External { program, args } => {
            let mut cmd = SysCmd::new(program);
            cmd.args(args);

            // stdout redirection
            if let Some(path) = stdout_path {
                let file = File::create(path)?;
                cmd.stdout(Stdio::from(file));
            }

            // stderr redirection
            if let Some(path) = stderr_path {
                let file = File::create(path)?;
                cmd.stderr(Stdio::from(file));
            }

            cmd.spawn()?.wait()?;
        }

        _ => {}
    }

    Ok(())
}
