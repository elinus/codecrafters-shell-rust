pub enum Command {
    Builtin(BuiltinCmd),
    External { program: String, args: Vec<String> },
    Redirect {
        cmd: Box<Command>,
        stdout: String,
    },
}

pub enum BuiltinCmd {
    Cd(String),
    Echo(Vec<String>),
    Pwd,
    Exit,
    Type(Vec<String>),
}
