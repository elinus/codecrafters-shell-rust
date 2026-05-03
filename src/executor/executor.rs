use crate::executor::builtins::BUILTINS;
use crate::executor::{
    builtins::{cd::cd, echo::echo, pwd::pwd, type_cmd::type_cmd},
    external::run_external,
};
use crate::parser::ast::{BuiltinCmd, Command};

pub fn execute(cmd: Command) -> bool {
    match cmd {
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
