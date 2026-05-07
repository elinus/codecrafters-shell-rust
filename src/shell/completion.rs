use rustyline::completion::{Completer, Pair};
use rustyline::{Context, Result as RLResult};

pub struct ShellCompleter;

impl Completer for ShellCompleter {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        _ctx: &Context<'_>,
    ) -> RLResult<(usize, Vec<Pair>)> {
        let builtins = ["echo", "exit"];

        let word = &line[..pos];

        let matches: Vec<Pair> = builtins
            .iter()
            .filter(|cmd| cmd.starts_with(word))
            .map(|cmd| Pair {
                display: cmd.to_string(),
                replacement: format!("{} ", cmd),
            })
            .collect();

        Ok((0, matches))
    }
}