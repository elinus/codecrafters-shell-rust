#[allow(unused_imports)]
use std::io::{self, Write};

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
        let input: Vec<&str>  = input_string.split(' ').collect();
        if input[0] == "echo" {
            for elem in input[1..].iter() {
                print!("{} ", elem);
            }
            println!();
        } else {
            println!("{input_string}: command not found");
        }
    }
}
