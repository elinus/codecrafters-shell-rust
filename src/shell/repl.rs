use crate::parser::parser::parse;
use std::io;
use std::io::Write;
use rustyline::{DefaultEditor, Editor};
use rustyline::error::ReadlineError;
use crate::commands;


pub fn start() {

    let mut rl = DefaultEditor::new()
        .expect("failed to initialize line editor");
    loop {
        let readline = rl.readline("$ ");

        match readline {
            Ok(line) => {
                let input = line.trim();

                if input.is_empty() {
                    continue;
                }

                // optional history support
                rl.add_history_entry(input).ok();

                match parse(input) {
                    Ok(cmd) => {
                        if !commands::execute(cmd) {
                            break;
                        }
                    }

                    Err(e) => {
                        eprintln!("Error: {}", e);
                    }
                }
            }

            Err(ReadlineError::Interrupted) => {
                println!("^C");
                continue;
            }

            Err(ReadlineError::Eof) => {
                println!("^D");
                break;
            }

            Err(err) => {
                eprintln!("Error: {:?}", err);
                break;
            }
        }
    }

    // loop {
    //     print!("$ ");
    //     io::stdout().flush().unwrap();
    //
    //     let mut input = String::new();
    //     if io::stdin().read_line(&mut input).is_err() {
    //         continue;
    //     }
    //
    //     let input = input.trim();
    //     if input.is_empty() {
    //         continue;
    //     }
    //
    //     match parse(input) {
    //         Ok(cmd) => {
    //             if !commands::execute(cmd) {
    //                 break;
    //             }
    //         }
    //         Err(e) => eprintln!("Error: {}", e),
    //     }
    // }
}
