use std::env;

pub fn pwd() {
    if let Ok(path) = env::current_dir() {
        println!("{}", path.display());
    }
}
