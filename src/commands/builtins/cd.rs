use std::env;
use std::path::Path;

pub fn cd(path: &str) {
    let target = if path == "~" {
        env::var("HOME").unwrap_or_default()
    } else {
        path.to_string()
    };

    if Path::new(&target).is_dir() {
        if let Err(e) = env::set_current_dir(&target) {
            eprintln!("cd error: {}", e);
        }
    } else {
        println!("cd: {}: No such file or directory", target);
    }
}
