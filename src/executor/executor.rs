use crate::executor::builtins::BUILTINS;
use crate::executor::{
    builtins::{cd::cd, echo::echo, pwd::pwd, type_cmd::type_cmd},
    external::run_external,
};
use crate::parser::ast::{BuiltinCmd, Command};

use std::fs::File;
use std::process::{Command as SysCmd, Stdio};
use std::io::Write;

pub fn execute(cmd: Command) -> bool {
    match cmd {
        Command::Redirect { cmd, stdout } => {
            if let Err(e) = execute_with_redirect(*cmd, &stdout) {
                eprintln!("redirection error: {}", e);
            }
            return true;
        }
        Command::Builtin(b) => match b {
            BuiltinCmd::Exit => return false,
            BuiltinCmd::Pwd => pwd(),
            BuiltinCmd::Cd(path) => cd(&path),
            BuiltinCmd::Echo(args) => echo(&args),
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

fn execute_with_redirect(cmd: Command, file_path: &str) -> std::io::Result<()> {
    let file = File::create(file_path)?; // overwrite (as spec)

    match cmd {
        // Builtins → write manually
        Command::Builtin(BuiltinCmd::Echo(args)) => {
            let mut f = file;
            writeln!(f, "{:?}", echo(&args))?;
        }

        Command::Builtin(BuiltinCmd::Type(args)) => {
            let mut f = file;
            for line in type_cmd(&args, BUILTINS) {
                writeln!(f, "{line}")?;
            }
        }

        // External → use OS-level redirection
        Command::External { program, args } => {
            SysCmd::new(program)
                .args(args)
                .stdout(Stdio::from(file)) // ✅ redirect stdout
                // stderr NOT redirected → goes to terminal
                .spawn()?
                .wait()?;
        }

        // For now, fallback
        _ => {}
    }

    Ok(())
}
