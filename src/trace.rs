//! Watching your code run.
//!
//! When your answer fights, the screen lights up the lines that run. For that, the game puts a
//! tiny call, `crate::dungeon::here(3);`, in front of every statement of a copy of your code,
//! always on the same line, so that line numbers stay what they were. If that copy doesn't
//! compile, for whatever reason, the game forgets about it and uses your code as it is. So this
//! file may be simple: it doesn't have to understand all of Rust.

use crate::tokens::{Kind, tokenize};

#[derive(Clone, Copy, PartialEq)]
enum Block {
    /// Statements: the body of a function, a loop, an `if`.
    Code,
    /// The arms of a `match`.
    Arms,
    /// Anything else in brackets.
    Other,
}

struct Open {
    block: Block,
    /// The word that announced a block and still waits for its `{`.
    header: Option<&'static str>,
    /// The statement we're in started with `if`, `for`, `while`, `loop` or `match`,
    /// so it's over at its closing bracket, without a `;`.
    big: bool,
    /// An arm without brackets of its own, which got some from us.
    arm: bool,
}

const HEADERS: &[&str] = &["fn", "if", "else", "for", "while", "loop", "unsafe", "match", "impl", "struct", "enum", "trait", "mod", "union"];

pub fn traced(src: &str) -> String {
    let mut out = String::with_capacity(src.len() * 2);
    let mut open = vec![Open { block: Block::Other, header: None, big: false, arm: false }];
    let mut line = 1;
    // The next real token starts a statement.
    let mut fresh = false;
    let mut before = "";
    for token in tokenize(src) {
        let text = &src[token.start..token.end];
        if matches!(token.kind, Kind::Space | Kind::Comment) {
            line += text.matches('\n').count();
            out += text;
            continue;
        }
        let top = open.last_mut().expect("the outside never closes");
        if fresh && !matches!(text, "}" | "else" | "." | "?" | ")" | ";" | ",") {
            out += &format!("crate::dungeon::here({line}); ");
            top.big = matches!(text, "if" | "for" | "while" | "loop" | "match" | "unsafe");
            top.header = None;
        }
        fresh = false;
        match text {
            "{" => {
                let block = match top.header.take() {
                    Some("match") => Block::Arms,
                    Some("fn" | "if" | "else" | "for" | "while" | "loop" | "unsafe") => Block::Code,
                    Some(_) => Block::Other,
                    None if before == "|" || before == "=>" => Block::Code,
                    None => Block::Other,
                };
                open.push(Open { block, header: None, big: false, arm: false });
                fresh = block == Block::Code;
            }
            "(" | "[" => open.push(Open { block: Block::Other, header: None, big: false, arm: false }),
            "}" | ")" | "]" => {
                if top.arm {
                    out += " }";
                }
                if open.len() > 1 {
                    open.pop();
                }
                let top = open.last().expect("the outside never closes");
                fresh = text == "}" && top.block == Block::Code && top.big;
            }
            ";" => {
                top.header = None;
                fresh = top.block == Block::Code;
            }
            "," if top.arm => {
                top.arm = false;
                out += " }";
            }
            word => {
                if let Some(word) = HEADERS.iter().find(|h| **h == word)
                    && top.header.is_none_or(|h| h == "else")
                {
                    top.header = Some(word);
                }
            }
        }
        out += text;
        if text == "=>" && open.last().is_some_and(|o| o.block == Block::Arms) {
            // `Some(n) => n,` becomes `Some(n) => { here(3); n },`
            let rest = &src[token.end..];
            let code = rest.trim_start();
            if !code.starts_with('{') && !code.starts_with("//") {
                let at = line + rest[..rest.len() - code.len()].matches('\n').count();
                out += &format!(" {{ crate::dungeon::here({at});");
                open.last_mut().expect("just looked").arm = true;
            }
        }
        line += text.matches('\n').count();
        before = text;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn short(src: &str) -> String {
        traced(src).replace("crate::dungeon::here", "H")
    }

    #[test]
    fn marks_every_statement_on_its_own_line() {
        let src = "fn a(n: i32) -> i32 {\n    let b = [0; 3];\n    if n > 1 {\n        0\n    } else {\n        n\n    }\n}";
        let expect = "fn a(n: i32) -> i32 {\n    H(2); let b = [0; 3];\n    H(3); if n > 1 {\n        H(4); 0\n    } else {\n        H(6); n\n    }\n}";
        assert_eq!(short(src), expect);
    }

    #[test]
    fn knows_where_a_statement_without_a_semicolon_ends() {
        assert_eq!(short("fn a() { for i in 0..3 { b(); }\n 5 }"), "fn a() { H(1); for i in 0..3 { H(1); b(); }\n H(2); 5 }");
        assert_eq!(short("fn a() { let b = if c { 1 } else { 2 };\n b }"), "fn a() { H(1); let b = if c { H(1); 1 } else { H(1); 2 };\n H(2); b }");
    }

    #[test]
    fn opens_the_arms_of_a_match() {
        let src = "fn a() {\n match b {\n  1 => c,\n  _ => { d }\n }\n}";
        assert_eq!(short(src), "fn a() {\n H(2); match b {\n  1 => { H(3); c },\n  _ => { H(4); d }\n }\n}");
    }

    #[test]
    fn leaves_other_brackets_alone() {
        for src in ["struct A { b: i32 }", "impl A for B { }", "enum E { A, B }", "const A: [i32; 2] = [1, 2];"] {
            assert_eq!(short(src), src);
        }
        assert_eq!(short("fn a() -> P { P { x: 1 } }"), "fn a() -> P { H(1); P { x: 1 } }");
    }
}
