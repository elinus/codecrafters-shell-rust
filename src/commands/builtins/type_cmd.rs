use crate::utils::path::find_in_path;

pub fn type_cmd(args: &[String], builtins: &[&str]) -> Vec<String> {
    args.iter()
        .map(|cmd| {
            if builtins.contains(&cmd.as_str()) {
                format!("{cmd} is a shell builtin")
            } else if let Some(path) = find_in_path(cmd) {
                format!("{cmd} is {path}")
            } else {
                format!("{cmd}: not found")
            }
        })
        .collect()
}
