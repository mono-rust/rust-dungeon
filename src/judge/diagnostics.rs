//! Reads the compiler's messages.
//!
//! With `--error-format=json`, rustc prints one JSON object per message. The structs here list
//! only the parts the game needs; serde skips the rest.

use serde::Deserialize;

/// One message from the compiler, boiled down to what the screen shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub is_error: bool,
    /// Such as `E0382`. Plain typing mistakes have no code.
    pub code: Option<String>,
    pub text: String,
    /// The short remark right under the code, such as "value moved here".
    pub label: String,
    /// Does it point into your code, or into the hidden code around it?
    pub yours: bool,
    /// The name of the file, if it's another one than the one the monster looks at.
    pub file: String,
    /// Where, counted from 1. All zero if the message has no place.
    pub line: usize,
    pub column: usize,
    pub end_column: usize,
    /// "help:" lines, with the change the compiler suggests, if it has one.
    pub help: Vec<String>,
    /// The whole message as rustc prints it in a terminal.
    pub full: String,
}

#[derive(Deserialize)]
struct Message {
    message: String,
    code: Option<Code>,
    level: String,
    spans: Vec<Span>,
    children: Vec<Child>,
    rendered: Option<String>,
}

#[derive(Deserialize)]
struct Code {
    code: String,
}

#[derive(Deserialize)]
struct Span {
    file_name: String,
    line_start: usize,
    line_end: usize,
    column_start: usize,
    column_end: usize,
    is_primary: bool,
    label: Option<String>,
    /// If it's inside a macro such as `format!`: where that macro was called.
    expansion: Option<Box<Expansion>>,
}

#[derive(Deserialize)]
struct Expansion {
    span: Span,
}

#[derive(Deserialize)]
struct Child {
    message: String,
    level: String,
    spans: Vec<Replacement>,
}

#[derive(Deserialize)]
struct Replacement {
    suggested_replacement: Option<String>,
}

pub fn read(output: &str) -> Vec<Problem> {
    let mut problems: Vec<Problem> = output
        .lines()
        .filter_map(|line| serde_json::from_str::<Message>(line).ok())
        .filter(|m| !m.message.starts_with("aborting due to") && !m.message.contains("warning emitted"))
        .filter(|m| !m.message.starts_with("For more information"))
        .filter(|m| !m.message.starts_with("Some errors have detailed"))
        .map(boil_down)
        .collect();
    // The hidden code calls your function many times, so one mistake there can repeat.
    let mut seen = Vec::new();
    problems.retain(|p| {
        let key = (p.yours, p.text.clone(), if p.yours { p.line } else { 0 });
        let new = !seen.contains(&key);
        seen.push(key);
        new
    });
    // Your own lines first: fixing those often makes the others go away.
    problems.sort_by_key(|p| !p.yours);
    problems
}

/// The modules of `harness.rs`, which your code is compiled together with. The compiler sees them
/// and would like to help: "consider importing this: `use crate::skill::parry`". That would be a
/// move you haven't earned, and a look behind the scenes.
const BACKSTAGE: [&str; 5] = ["crate::dungeon", "crate::stage", "crate::skill", "crate::ring", "crate::golem"];

fn backstage(text: &str) -> bool {
    BACKSTAGE.iter().any(|path| text.contains(path))
}

/// The compiler's own words, without the bits of advice that point backstage.
fn without_backstage(full: &str) -> String {
    let mut parts: Vec<String> = vec![String::new()];
    for line in full.lines() {
        if line.starts_with("help:") || line.trim().is_empty() {
            parts.push(String::new());
        }
        let part = parts.last_mut().expect("never empty");
        part.push_str(line);
        part.push('\n');
    }
    parts.retain(|part| !(part.starts_with("help:") && backstage(part)));
    parts.concat()
}

fn boil_down(m: Message) -> Problem {
    let mine = |s: &&Span| s.file_name != super::WRAPPER && !s.file_name.starts_with(['/', '<']) && !s.file_name.contains(":\\");
    // A mistake in `format!("...")` is somewhere deep inside of Rust's own code. Follow it back to your line.
    let from_you = |s| std::iter::successors(Some(s), |s: &&Span| s.expansion.as_ref().map(|e| &e.span)).find(mine);
    let first = || m.spans.iter().filter(|s| s.is_primary);
    let label = first().find_map(|s| from_you(s).and(s.label.clone()));
    let place = first().find_map(from_you).or_else(|| first().next());
    let help = m
        .children
        .iter()
        .filter(|c| c.level == "help" && !backstage(&c.message))
        .filter(|c| !c.spans.iter().any(|s| s.suggested_replacement.as_deref().is_some_and(backstage)))
        .map(|c| match c.spans.first().and_then(|s| s.suggested_replacement.as_deref()) {
            // "add `;` here" already says it all. "consider importing this" does not.
            Some(new) if !new.trim().is_empty() && c.spans.len() == 1 && !c.message.contains(new.trim()) => {
                format!("{}: `{}`", c.message.trim_end_matches(':'), new.trim())
            }
            _ => c.message.clone(),
        })
        .collect();
    Problem {
        is_error: m.level.starts_with("error"),
        code: m.code.map(|c| c.code),
        label: label.or_else(|| place.and_then(|s| s.label.clone())).unwrap_or_default(),
        yours: place.is_some_and(|s| mine(&s)),
        file: place.filter(|s| mine(s) && s.file_name != "spell.rs").map(|s| s.file_name.clone()).unwrap_or_default(),
        line: place.map_or(0, |s| s.line_start),
        column: place.map_or(0, |s| s.column_start),
        end_column: place.map_or(0, |s| if s.line_end == s.line_start { s.column_end } else { usize::MAX }),
        text: m.message,
        help,
        full: without_backstage(&m.rendered.unwrap_or_default()),
    }
}
