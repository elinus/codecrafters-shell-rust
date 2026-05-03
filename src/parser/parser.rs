use crate::parser::ast::{BuiltinCmd, Command};
use crate::parser::lexer;

pub fn parse(input: &str) -> Result<Command, String> {
    let parts  = lexer::split_shell_words(input);

    if parts.is_empty() {
        return Err("empty command".into());
    }

    match parts[0].as_str() {
        "exit" => Ok(Command::Builtin(BuiltinCmd::Exit)),
        "pwd" => Ok(Command::Builtin(BuiltinCmd::Pwd)),
        "cd" => Ok(Command::Builtin(BuiltinCmd::Cd(
            parts.get(1).cloned().unwrap_or_default(),
        ))),
        "echo" => Ok(Command::Builtin(BuiltinCmd::Echo(parts[1..].to_vec()))),
        "type" => Ok(Command::Builtin(BuiltinCmd::Type(parts[1..].to_vec()))),
        _ => Ok(Command::External {
            program: parts[0].clone(),
            args: parts[1..].to_vec(),
        }),
    }
}
