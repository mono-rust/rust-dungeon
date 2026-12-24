//! Cuts Rust code into small pieces: words, numbers, text in quotes, comments, signs.
//!
//! Such a piece is called a *token*. The game uses tokens for three things: to colour the code
//! in the editor, to count how long your answer is, and to see whether you used a word that a
//! monster forbids. It only has to be good enough for that. The real compiler has the last word.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Keyword,
    Type,
    Function,
    Macro,
    Name,
    Number,
    Text,
    Lifetime,
    Comment,
    Sign,
    Space,
}

/// One piece of code. `start` and `end` are byte positions in the source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: Kind,
    pub start: usize,
    pub end: usize,
}

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use",
    "where", "while",
];

const PLAIN_TYPES: &[&str] = &[
    "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize", "f32",
    "f64", "bool", "char", "str",
];

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub fn tokenize(src: &str) -> Vec<Token> {
    let chars: Vec<(usize, char)> = src.char_indices().collect();
    let at = |i: usize| chars.get(i).map(|&(_, c)| c);
    let byte = |i: usize| chars.get(i).map_or(src.len(), |&(b, _)| b);
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(c) = at(i) {
        let first = i;
        let kind = if c.is_whitespace() {
            while at(i).is_some_and(char::is_whitespace) {
                i += 1;
            }
            Kind::Space
        } else if c == '/' && at(i + 1) == Some('/') {
            while at(i).is_some_and(|c| c != '\n') {
                i += 1;
            }
            Kind::Comment
        } else if c == '/' && at(i + 1) == Some('*') {
            i += 2;
            while at(i).is_some() && !(at(i) == Some('*') && at(i + 1) == Some('/')) {
                i += 1;
            }
            i = (i + 2).min(chars.len());
            Kind::Comment
        } else if c == '"' {
            i = end_of_text(&chars, i);
            Kind::Text
        } else if c == '\'' {
            // 'a' is a letter, but 'a without a closing quote is a lifetime name.
            if at(i + 1) == Some('\\') {
                i += 3;
                while at(i).is_some_and(|c| c != '\'' && c != '\n') {
                    i += 1;
                }
                i = (i + 1).min(chars.len());
                Kind::Text
            } else if at(i + 2) == Some('\'') {
                i += 3;
                Kind::Text
            } else {
                i += 1;
                while at(i).is_some_and(is_word) {
                    i += 1;
                }
                Kind::Lifetime
            }
        } else if c.is_ascii_digit() {
            while at(i).is_some_and(is_word)
                || (at(i) == Some('.') && at(i + 1).is_some_and(|c| c.is_ascii_digit()))
            {
                i += 1;
            }
            Kind::Number
        } else if is_word(c) {
            while at(i).is_some_and(is_word) {
                i += 1;
            }
            let word = &src[byte(first)..byte(i)];
            if at(i) == Some('!') && at(i + 1) != Some('=') {
                i += 1;
                Kind::Macro
            } else if KEYWORDS.contains(&word) {
                Kind::Keyword
            } else if PLAIN_TYPES.contains(&word) || c.is_uppercase() {
                Kind::Type
            } else if at(i) == Some('(') {
                Kind::Function
            } else {
                Kind::Name
            }
        } else {
            i += 1;
            let pair: String = [Some(c), at(i)].into_iter().flatten().collect();
            const PAIRS: &[&str] = &[
                "->", "=>", "==", "!=", "<=", ">=", "&&", "||", "::", "..", "+=", "-=", "*=", "/=",
                "%=",
            ];
            if PAIRS.contains(&pair.as_str()) {
                i += 1;
            }
            Kind::Sign
        };
        out.push(Token { kind, start: byte(first), end: byte(i) });
    }
    out
}

fn end_of_text(chars: &[(usize, char)], open: usize) -> usize {
    let mut i = open + 1;
    while i < chars.len() {
        match chars[i].1 {
            '\\' => i += 2,
            '"' => return i + 1,
            _ => i += 1,
        }
    }
    chars.len()
}

/// How many pieces the code has, without spaces and comments. This is the "length" of an answer:
/// long names and nice formatting cost nothing. A comma behind the last thing in a list is
/// formatting too.
pub fn length(src: &str) -> usize {
    let pieces: Vec<&str> = tokenize(src).iter().filter(|t| !matches!(t.kind, Kind::Space | Kind::Comment)).map(|t| &src[t.start..t.end]).collect();
    let last_commas = pieces.windows(2).filter(|two| two[0] == "," && matches!(two[1], "}" | ")" | "]")).count();
    pieces.len() - last_commas
}

/// The pieces that carry the meaning: no spaces, no comments, and none of the signs that a program
/// such as `rustfmt` puts in or takes out when it tidies up. Two pieces of code that only look
/// different give the same list here.
pub fn bare(src: &str) -> Vec<&str> {
    tokenize(src)
        .iter()
        .filter(|t| !matches!(t.kind, Kind::Space | Kind::Comment))
        .map(|t| &src[t.start..t.end])
        .filter(|t| !matches!(*t, "," | ";" | "{" | "}" | "(" | ")"))
        .collect()
}

/// For each piece that `bare` gives: is there a `;` between it and the next one?
pub fn ends(src: &str) -> Vec<bool> {
    let mut out: Vec<bool> = Vec::new();
    for t in tokenize(src).iter().filter(|t| !matches!(t.kind, Kind::Space | Kind::Comment)) {
        match &src[t.start..t.end] {
            ";" => out.iter_mut().last().into_iter().for_each(|e| *e = true),
            "," | "{" | "}" | "(" | ")" => {}
            _ => out.push(false),
        }
    }
    out
}

/// Where the things at the top of a file begin and end: each `fn`, `struct`, `impl` or `use`, with
/// the `#[...]` that belongs to it.
pub fn items(src: &str) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut from = None;
    let mut first = "";
    let tokens = tokenize(src);
    for (i, t) in tokens.iter().enumerate().filter(|(_, t)| !matches!(t.kind, Kind::Space | Kind::Comment)) {
        let text = &src[t.start..t.end];
        let start = *from.get_or_insert(t.start);
        // The first real word, behind `#[...]` and `pub`. A `const fn` is a function and no constant.
        if depth == 0 && t.kind == Kind::Keyword && text != "pub" && (first.is_empty() || text == "fn" && first == "const") {
            first = text;
        }
        match text {
            "{" | "(" | "[" => depth += 1,
            "}" | ")" | "]" => depth -= 1,
            _ => {}
        }
        // `use a::{b, c};` goes on behind the bracket.
        let inner = text == "]" && src[start..].starts_with("#!");
        let ends = depth <= 0 && (inner || text == ";" || (text == "}" && !matches!(first, "use" | "const" | "static" | "type")));
        if ends || i + 1 == tokens.len() {
            out.push(start..t.end);
            (from, first, depth) = (None, "", 0);
        }
    }
    out
}

/// What such a thing is and what it's called: `struct Ham`, `fn grab`, `impl Actor for Ham`. There can't be
/// two with the same name in one program. An `impl` without a `for` has no name, because there may be many.
pub fn name(item: &str) -> Option<String> {
    let mut words = bare_of_marks(item).into_iter().skip_while(|w| matches!(*w, "pub" | "const" | "unsafe" | "async")).peekable();
    // `const X: i32` has lost its `const` now, so it's looked at once more.
    let first = *words.peek()?;
    match first {
        "fn" | "struct" | "enum" | "trait" | "type" | "mod" => Some(words.take(2).collect::<Vec<_>>().join(" ")),
        "impl" => {
            let head: Vec<&str> = words.take_while(|w| *w != "{").collect();
            head.contains(&"for").then(|| head.join(" "))
        }
        _ => None,
    }
}

/// The pieces of one thing, without the `#[...]` in front of it and without the brackets of `pub(crate)`.
fn bare_of_marks(item: &str) -> Vec<&str> {
    let pieces: Vec<&str> = tokenize(item).iter().filter(|t| !matches!(t.kind, Kind::Space | Kind::Comment)).map(|t| &item[t.start..t.end]).collect();
    let mut rest = &pieces[..];
    while let ["#", "[", ..] = rest {
        let mut depth = 0;
        let end = rest.iter().position(|p| {
            depth += (*p == "[") as i32 - (*p == "]") as i32;
            *p == "]" && depth == 0
        });
        rest = &rest[end.map_or(rest.len(), |i| i + 1)..];
    }
    if let ["pub", "(", _, ")", behind @ ..] = rest { behind.to_vec() } else { rest.to_vec() }
}

/// Does the code use this word (or sign) outside comments and quotes?
pub fn uses(src: &str, word: &str) -> bool {
    let word = word.trim_end_matches('!');
    tokenize(src).iter().any(|t| {
        !matches!(t.kind, Kind::Space | Kind::Comment | Kind::Text)
            && src[t.start..t.end].trim_end_matches('!') == word
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<(Kind, &str)> {
        tokenize(src)
            .into_iter()
            .filter(|t| t.kind != Kind::Space)
            .map(|t| (t.kind, &src[t.start..t.end]))
            .collect()
    }

    #[test]
    fn cuts_a_line_into_its_pieces() {
        assert_eq!(
            kinds("let x = hit(4); // go"),
            [
                (Kind::Keyword, "let"),
                (Kind::Name, "x"),
                (Kind::Sign, "="),
                (Kind::Function, "hit"),
                (Kind::Sign, "("),
                (Kind::Number, "4"),
                (Kind::Sign, ")"),
                (Kind::Sign, ";"),
                (Kind::Comment, "// go"),
            ]
        );
    }

    #[test]
    fn things_have_names() {
        let names = [
            ("#[derive(Debug, Clone)]\n#[allow(unused)]\npub(crate) struct Ham;", Some("struct Ham")),
            ("// Mine.\npub const fn main() {}", Some("fn main")),
            ("impl<'a> Foe for Rat<'a> {\n fn hit(&self) {}\n}", Some("impl < 'a > Foe for Rat < 'a >")),
            ("impl Rat { fn new() {} }", None),
            ("const X: i32 = 3;", None),
            ("use a::b;", None),
        ];
        for (code, name) in names {
            assert_eq!(super::name(code).as_deref(), name, "{code}");
        }
        assert_eq!(items("const fn a() {}\nconst X: Y = Y { z: 1 };\nfn b() {}").len(), 3);
    }

    #[test]
    fn a_tidy_file_counts_the_same() {
        let (rough, tidy) = ("struct Hen { eggs: i32 }\nfn a() { b(1, 2) }", "struct Hen {\n    eggs: i32,\n}\n\nfn a() {\n    b(1, 2)\n}\n");
        assert_eq!(length(rough), length(tidy));
        assert_eq!(bare(rough), bare(tidy));
    }

    #[test]
    fn finds_the_things_at_the_top() {
        let src = "// hi\n#![allow(dead_code)]\nuse a::{b, c};\n#[derive(Debug)]\nstruct Key(char);\npub struct Hen { eggs: i32 }\nconst X: Hen = Hen { eggs: 3 };\nimpl Hen {\n    fn lay(&self) {}\n}\nfn main() { let x = [1; 3]; }\n";
        let all: Vec<&str> = items(src).into_iter().map(|r| &src[r]).collect();
        assert_eq!(all.len(), 7, "{all:#?}");
        assert_eq!((all[2], all[4]), ("#[derive(Debug)]\nstruct Key(char);", "const X: Hen = Hen { eggs: 3 };"));
    }

    #[test]
    fn tells_letters_from_lifetimes() {
        assert_eq!(kinds("'a'"), [(Kind::Text, "'a'")]);
        assert_eq!(kinds("&'a str")[1], (Kind::Lifetime, "'a"));
        assert_eq!(kinds("'\\n'"), [(Kind::Text, "'\\n'")]);
    }

    #[test]
    fn ranges_are_not_decimals() {
        assert_eq!(kinds("0..5")[1], (Kind::Sign, ".."));
        assert_eq!(kinds("1.5"), [(Kind::Number, "1.5")]);
    }

    #[test]
    fn never_loses_a_letter() {
        for src in ["\"open", "'", "/* open", "é + 'é'", "a\\", "'\\"] {
            let joined: String = tokenize(src).iter().map(|t| &src[t.start..t.end]).collect();
            assert_eq!(joined, src);
        }
    }

    #[test]
    fn words_in_comments_do_not_count() {
        assert!(!uses("// clone\nlet a = \"clone\";", "clone"));
        assert!(uses("a.clone()", "clone"));
        assert!(uses("println!(\"\")", "println"));
        assert_eq!(length("a + b // sum"), 3);
    }
}
