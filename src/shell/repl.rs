use crate::executor::executor::execute;
use crate::parser::parser::parse;
use std::io;
use std::io::Write;

pub fn start() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            continue;
        }

        let input = input.trim();
        if input.is_empty() {
            continue;
        }

        match parse(input) {
            Ok(cmd) => {
                if !execute(cmd) {
                    break;
                }
            }
            Err(e) => eprintln!("Error: {}", e),
        }
    }
}
