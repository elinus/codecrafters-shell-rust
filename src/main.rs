#[allow(unused_imports)]
use std::io::{self, Write};
use std::{env, fs};
use std::os::unix::fs::PermissionsExt;

fn is_executable(path: &std::path::Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(path)
        .map(|m| m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

struct CommandPath {
    path: Option<String>
}

fn check_in_path(command_name: &str) -> Option<CommandPath> {
    // println!("check_in_path: {}", command_name);
    let paths = env::var_os("PATH")?;
    for dir in env::split_paths(&paths) {
        for entry in fs::read_dir(dir).ok()?.flatten() {
            let path = entry.path();
            let name = path.file_name().and_then(|n| n.to_str());
            // println!("{}", name.unwrap_or(""));
            if path.is_file() && is_executable(&path) && name == Some(command_name) {
                return Some(CommandPath {
                    path: Some(path.to_string_lossy().into_owned()),
                });
            }
        }
    }

    None
}

fn main() {

    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut input_string = String::new();
        io::stdin().read_line(&mut input_string)
            .expect("Failed to read line");

        let input_string = input_string.trim().to_string();

        if input_string == "exit" {
            break;
        }

        let builtins_cmds: Vec<&str> = vec!["exit", "echo", "type"];

        let input: Vec<&str>  = input_string.split(' ').collect();

        if input[0] == "echo" {
            for elem in input[1..].iter() {
                print!("{} ", elem);
            }
            println!();
        } else if input[0] == "type" {
            for cmd in input[1..].iter() {
                if builtins_cmds.contains(cmd) {
                    println!("{} is a shell builtin", cmd);
                } else {
                    if let Some(cmd_path) = check_in_path(cmd) {
                        match cmd_path.path {
                            Some(path) => println!("{cmd} is {path}"),
                            None => {}
                        }
                    } else {
                        println!("{}: not found", cmd);
                    }
                }

            }
        } else {
            println!("{input_string}: command not found");
        }
    }
}
