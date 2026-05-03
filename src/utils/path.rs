use std::path::Path;
use std::{env, fs};

pub fn find_in_path(cmd: &str) -> Option<String> {
    let paths = env::var_os("PATH")?;

    for dir in env::split_paths(&paths) {
        let path = dir.join(cmd);

        if path.is_file() && is_executable(&path) {
            return Some(path.to_string_lossy().into());
        }
    }

    None
}

fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    fs::metadata(path)
        .map(|m| m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}
