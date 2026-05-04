use crate::parser::ast::RedirectTarget;
use crate::parser::{
    ast::{BuiltinCmd, Command},
    lexer::split_shell_words,
};

pub fn parse(input: &str) -> Result<Command, String> {
    let parts = split_shell_words(input);

    if parts.is_empty() {
        return Err("empty command".into());
    }

    if let Some(pos) = parts
        .iter()
        .position(|p| matches!(p.as_str(), ">" | "1>" | "2>" | ">>" | "1>>" | "2>>"))
    {
        let op = &parts[pos];
        let file = parts.get(pos + 1).ok_or("no file specified")?.clone();

        let base = parse_command(&parts[..pos])?;

        let (stdout, stderr) = match op.as_str() {
            ">" | "1>" => (Some(RedirectTarget::Overwrite(file)), None),
            ">>" | "1>>" => (Some(RedirectTarget::Append(file)), None),
            "2>" => (None, Some(RedirectTarget::Overwrite(file))),
            "2>>" => (None, Some(RedirectTarget::Append(file))),
            _ => unreachable!(),
        };

        return Ok(Command::Redirect {
            cmd: Box::new(base),
            stdout,
            stderr,
        });
    }

    parse_command(&parts)
}
fn parse_command(parts: &[String]) -> Result<Command, String> {
    match parts[0].as_str() {
        "echo" => Ok(Command::Builtin(BuiltinCmd::Echo(parts[1..].to_vec()))),
        "cd" => Ok(Command::Builtin(BuiltinCmd::Cd(
            parts.get(1).cloned().unwrap_or_default(),
        ))),
        "pwd" => Ok(Command::Builtin(BuiltinCmd::Pwd)),
        "type" => Ok(Command::Builtin(BuiltinCmd::Type(parts[1..].to_vec()))),
        "exit" => Ok(Command::Builtin(BuiltinCmd::Exit)),
        _ => Ok(Command::External {
            program: parts[0].clone(),
            args: parts[1..].to_vec(),
        }),
    }
}
