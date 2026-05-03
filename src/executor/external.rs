use crate::utils::path::find_in_path;
use std::process::Command;

pub fn run_external(program: &str, args: &[String]) -> bool {
    if find_in_path(program).is_none() {
        return false;
    }

    Command::new(program)
        .args(args)
        .spawn()
        .and_then(|mut c| c.wait())
        .is_ok()
}
