pub enum Command {
    Builtin(BuiltinCmd),
    External {
        program: String,
        args: Vec<String>,
    },
    Redirect {
        cmd: Box<Command>,
        stdout: Option<RedirectTarget>,
        stderr: Option<RedirectTarget>,
    },
}

pub enum BuiltinCmd {
    Cd(String),
    Echo(Vec<String>),
    Pwd,
    Exit,
    Type(Vec<String>),
}

pub enum RedirectTarget {
    Overwrite(String),
    Append(String),
}
