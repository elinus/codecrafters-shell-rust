#[allow(unused_imports)]
use std::io::{self, Write};
// use std::{env, fs};
// use std::path::Path;
// use std::process::Command;
use codecrafters_shell::shell::repl;
// const BUILTINS: &[&str] = &["exit", "echo", "type", "pwd", "cd"];
//
// fn is_executable(path: &Path) -> bool {
//     use std::os::unix::fs::PermissionsExt;
//     fs::metadata(path)
//         .map(|m| m.permissions().mode() & 0o111 != 0)
//         .unwrap_or(false)
// }
//
// fn find_in_path(command_name: &str) -> Option<String> {
//     let paths = env::var_os("PATH")?;
//     for dir in env::split_paths(&paths) {
//         for entry in fs::read_dir(dir).ok()?.flatten() {
//             let path = entry.path();
//             let name = path.file_name().and_then(|n| n.to_str());
//             if path.is_file() && is_executable(&path) && name == Some(command_name) {
//                 return Some(path.to_string_lossy().into_owned());
//             }
//         }
//     }
//     None
// }
//
// fn handle_single_quote(input: &str) {
//     if input.contains("echo") {
//         let output = input
//             .replace('\'', "")
//             .replace("echo ", "");
//         println!("{output}");
//     } else if input.contains("cat") {
//         let parts: Vec<&str> = input
//             .split(" \'")
//             .map(|part| part.trim_matches('\'').trim())
//             .collect();
//         execute_cmd(&parts);
//     }
// }
//
// fn handle_double_quote(input: &str) {
//     let parts: Vec<&str> = input
//         .split(" \"")
//         .map(|part| part.trim_matches('\"').trim())
//         .map(|part| part.trim())
//         .collect();
//
//     if input.contains("echo") {
//         let output = parts[1..].join(" ");
//         println!("{output}");
//     } else if input.contains("cat") {
//         execute_cmd(&parts);
//     }
// }
//
// fn handle_echo(args: &[&str]) {
//     println!("{}", args.join(" "));
// }
//
// fn handle_pwd() {
//     if let Ok(path) = env::current_dir() {
//         println!("{}", path.display());
//     }
// }
//
// fn handle_cd(abs_path: &str) {
//     if abs_path == "~" {
//         if let Some(home_dir) =  env::var_os("HOME") {
//             env::set_current_dir(home_dir).expect("Could not change current dir");
//         }
//     } else if Path::new(&abs_path).is_dir() {
//         env::set_current_dir(abs_path).expect("failed to change directory");
//     } else {
//         println!("cd: {abs_path}: No such file or directory");
//     }
// }
//
// fn handle_type(args: &[&str]) {
//     for cmd in args {
//         if BUILTINS.contains(cmd) {
//             println!("{} is a shell builtin", cmd);
//         } else if let Some(path) = find_in_path(cmd) {
//             println!("{} is {}", cmd, path);
//         } else {
//             println!("{}: not found", cmd);
//         }
//     }
// }
//
// fn execute_cmd(input: &[&str]) -> bool {
//     if find_in_path(input[0]).is_none() {
//         return false;
//     }
//     Command::new(input[0])
//         .args(&input[1..])
//         .spawn()
//         .and_then(|mut c| c.wait())
//         .is_ok()
// }

fn main() {
    repl::start();

    // loop {
    //     print!("$ ");
    //     io::stdout().flush().unwrap();
    //
    //     let mut input = String::new();
    //     io::stdin().read_line(&mut input).expect("Failed to read line");
    //
    //     let input = input.trim();
    //     if input.contains('\'') {
    //         handle_single_quote(input);
    //         continue;
    //     }
    //     if input.contains('\"') {
    //         handle_double_quote(input);
    //         continue;
    //     }
    //     let parts: Vec<&str> = input.split_whitespace().collect();
    //
    //     if parts.is_empty() {
    //         continue;
    //     }
    //
    //     match parts[0] {
    //         "exit" => break,
    //         "echo" => handle_echo(&parts[1..]),
    //         "type" => handle_type(&parts[1..]),
    //         "pwd" => handle_pwd(),
    //         "cd" => handle_cd(&parts[1]),
    //         _ => {
    //             if !execute_cmd(&parts) {
    //                 println!("{}: command not found", parts[0]);
    //             }
    //         }
    //     }
    // }
}