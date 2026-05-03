use crate::parser::ast::{BuiltinCmd, Command};
use crate::parser::lexer;

pub fn parse(input: &str) -> Result<Command, String> {
    // let parts: Vec<String> = shell_split(input);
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

// fn shell_split(input: &str) -> Vec<String> {
//     let mut result = Vec::new();
//     let mut current = String::new();
//     let mut in_quotes = false;
// 
//     for c in input.chars() {
//         match c {
//             '"' => in_quotes = !in_quotes,
//             ' ' if !in_quotes => {
//                 if !current.is_empty() {
//                     result.push(current.clone());
//                     current.clear();
//                 }
//             }
//             _ => current.push(c),
//         }
//     }
// 
//     if !current.is_empty() {
//         result.push(current);
//     }
// 
//     result
// }