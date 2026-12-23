//! Syntax colors for code: Rust (with `view!` markup), JavaScript and
//! TypeScript (with JSX), HTML, CSS, JSON, Python and Markdown.
//!
//! Colors come from the `--th-*` variables in `tokens.css`, so a theme is a
//! class that sets those variables.
//!
//! ponytail: a hand-rolled lexer, not a parser. It does not know regex
//! literals, nested template strings, or which `<` in TypeScript opens a tag
//! and which a generic. Swap in tree-sitter if the colors are visibly wrong.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Plain,
    Keyword,
    Type,
    Constant,
    Function,
    Macro,
    Tag,
    Attr,
    Str,
    Comment,
}

impl Kind {
    pub fn class(self) -> &'static str {
        match self {
            Kind::Plain => "",
            Kind::Keyword => "text-(--th-keyword)",
            Kind::Type => "text-(--th-type)",
            Kind::Constant => "text-(--th-number)",
            Kind::Function | Kind::Macro => "text-(--th-function)",
            Kind::Tag => "text-(--th-tag)",
            Kind::Attr => "text-(--th-attr)",
            Kind::Str => "text-(--th-string)",
            Kind::Comment => "text-(--th-comment)",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Lang {
    #[default]
    Rust,
    /// JavaScript and TypeScript, with or without JSX.
    Script,
    Html,
    Css,
    Json,
    Python,
    Markdown,
    Plain,
}

impl Lang {
    /// From a file extension or a name: `"rs"`, `"tsx"`, `"python"`, ...
    pub fn from_name(name: &str) -> Lang {
        match name.to_ascii_lowercase().as_str() {
            "rs" | "rust" => Lang::Rust,
            "js" | "jsx" | "ts" | "tsx" | "javascript" | "typescript" => Lang::Script,
            "html" | "htm" | "xml" | "svg" => Lang::Html,
            "css" => Lang::Css,
            "json" => Lang::Json,
            "py" | "python" => Lang::Python,
            "md" | "markdown" => Lang::Markdown,
            _ => Lang::Plain,
        }
    }
}

const RUST_KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "false",
    "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
    "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "use", "where",
    "while",
];
const SCRIPT_KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "case", "catch", "class", "const", "continue", "default",
    "do", "else", "export", "extends", "false", "finally", "for", "from", "function", "if",
    "import", "in", "instanceof", "interface", "let", "new", "null", "of", "return", "switch",
    "this", "throw", "true", "try", "type", "typeof", "undefined", "var", "void", "while",
];
const PYTHON_KEYWORDS: &[&str] = &[
    "and", "as", "class", "def", "elif", "else", "except", "False", "finally", "for", "from", "if",
    "import", "in", "is", "lambda", "None", "not", "or", "pass", "raise", "return", "True", "try",
    "while", "with", "yield",
];
const JSON_KEYWORDS: &[&str] = &["true", "false", "null"];

/// What one language looks like to the lexer.
struct Rules {
    keywords: &'static [&'static str],
    line_comment: Option<&'static str>,
    block_comment: Option<(&'static str, &'static str)>,
    quotes: &'static [u8],
    /// `-` counts as part of a word, as in `border-radius` and `aria-label`.
    dashed_words: bool,
    /// A word right after `<` or `</` is a tag.
    tags: bool,
    /// Rust only: `name!` macros, `'a'` characters, `'a` lifetimes, raw strings.
    rust: bool,
}

impl Lang {
    fn rules(self) -> Rules {
        let base = Rules {
            keywords: &[],
            line_comment: None,
            block_comment: None,
            quotes: &[],
            dashed_words: false,
            tags: false,
            rust: false,
        };
        match self {
            Lang::Rust => Rules {
                keywords: RUST_KEYWORDS,
                line_comment: Some("//"),
                block_comment: Some(("/*", "*/")),
                quotes: b"\"",
                tags: true,
                rust: true,
                ..base
            },
            Lang::Script => Rules {
                keywords: SCRIPT_KEYWORDS,
                line_comment: Some("//"),
                block_comment: Some(("/*", "*/")),
                quotes: b"\"'`",
                tags: true,
                ..base
            },
            Lang::Html => Rules {
                block_comment: Some(("<!--", "-->")),
                quotes: b"\"",
                dashed_words: true,
                tags: true,
                ..base
            },
            Lang::Css => Rules {
                block_comment: Some(("/*", "*/")),
                quotes: b"\"'",
                dashed_words: true,
                ..base
            },
            Lang::Json => Rules { keywords: JSON_KEYWORDS, quotes: b"\"", ..base },
            Lang::Python => Rules {
                keywords: PYTHON_KEYWORDS,
                line_comment: Some("#"),
                quotes: b"\"'",
                ..base
            },
            Lang::Markdown | Lang::Plain => base,
        }
    }
}

fn is_word(byte: u8, dashed: bool) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || (dashed && byte == b'-')
}

/// Length of the quoted run at the start of `text`, honoring backslashes.
/// Only backtick strings may run past the end of a line.
fn quoted_len(text: &str, quote: u8) -> usize {
    let bytes = text.as_bytes();
    let mut i = 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'\n' if quote != b'`' => return i,
            byte if byte == quote => return i + 1,
            _ => i += 1,
        }
    }
    text.len()
}

/// Length of a Rust raw string (`r"…"`, `r#"…"#`) at the start of `text`.
fn raw_string_len(text: &str) -> Option<usize> {
    let hashes = text[1..].bytes().take_while(|&b| b == b'#').count();
    if text.as_bytes().get(1 + hashes) != Some(&b'"') {
        return None;
    }
    let close = format!("\"{}", "#".repeat(hashes));
    let body = 2 + hashes;
    Some(text[body..].find(&close).map_or(text.len(), |end| body + end + close.len()))
}

fn word_kind(rules: &Rules, lang: Lang, src: &str, start: usize, word: &str) -> Kind {
    let before = &src[..start];
    let after = &src.as_bytes()[start + word.len()..];
    let upper = word.starts_with(|c: char| c.is_ascii_uppercase());
    let after_lt = before.ends_with('<') || before.ends_with("</");
    if rules.keywords.contains(&word) {
        Kind::Keyword
    } else if rules.rust && after.first() == Some(&b'!') && after.get(1) != Some(&b'=') {
        Kind::Macro
    } else if upper && word.len() > 1 && !word.contains(|c: char| c.is_ascii_lowercase()) {
        Kind::Constant
    } else if rules.tags && after_lt && !(rules.rust && upper) {
        // In Rust, `Vec<String>` is a generic, so only lowercase tags count.
        Kind::Tag
    } else if upper {
        Kind::Type
    } else if lang == Lang::Css && after.starts_with(b": ") {
        Kind::Attr
    } else if lang == Lang::Css && before.ends_with('.') {
        Kind::Function
    } else if after.first() == Some(&b'=') && !matches!(after.get(1), Some(b'=' | b'>')) {
        Kind::Attr
    } else if after.first() == Some(&b'(') {
        Kind::Function
    } else {
        Kind::Plain
    }
}

/// Splits `src` into colored runs. Joined back together they equal `src`.
pub fn tokens_for(lang: Lang, src: &str) -> Vec<(Kind, &str)> {
    let rules = lang.rules();
    let bytes = src.as_bytes();
    let mut out = Vec::new();
    let (mut i, mut plain_from) = (0, 0);
    while i < bytes.len() {
        let rest = &src[i..];
        let line_start = i == 0 || bytes[i - 1] == b'\n';
        let to_eol = rest.find('\n').unwrap_or(rest.len());
        let found = if lang == Lang::Markdown {
            match bytes[i] {
                b'#' if line_start => Some((Kind::Keyword, to_eol)),
                b'>' if line_start => Some((Kind::Comment, to_eol)),
                b'`' => Some((Kind::Str, quoted_len(rest, b'`'))),
                _ => None,
            }
        } else if let Some((open, close)) =
            rules.block_comment.filter(|(open, _)| rest.starts_with(open))
        {
            let end = rest[open.len()..].find(close).map_or(rest.len(), |at| open.len() + at + close.len());
            Some((Kind::Comment, end))
        } else if rules.line_comment.is_some_and(|start| rest.starts_with(start)) {
            Some((Kind::Comment, to_eol))
        } else if rules.rust && bytes[i] == b'r' && (i == 0 || !is_word(bytes[i - 1], false)) {
            match raw_string_len(rest) {
                Some(len) => Some((Kind::Str, len)),
                None => {
                    let len = rest.bytes().take_while(|&b| is_word(b, false)).count();
                    Some((word_kind(&rules, lang, src, i, &rest[..len]), len))
                }
            }
        } else if rules.rust && bytes[i] == b'\'' {
            // 'a' and '\n' are characters; 'static is a lifetime.
            let mut chars = rest[1..].chars();
            match (chars.next(), chars.next()) {
                (Some('\\'), _) => Some((Kind::Str, quoted_len(rest, b'\''))),
                (Some(c), Some('\'')) => Some((Kind::Str, c.len_utf8() + 2)),
                _ => {
                    let name = rest[1..].bytes().take_while(|&b| is_word(b, false)).count();
                    (name > 0).then_some((Kind::Type, name + 1))
                }
            }
        } else if rules.quotes.contains(&bytes[i]) {
            let len = quoted_len(rest, bytes[i]);
            // A JSON key is a string followed by a colon.
            let key = lang == Lang::Json && rest[len..].trim_start().starts_with(':');
            Some((if key { Kind::Attr } else { Kind::Str }, len))
        } else if bytes[i].is_ascii_digit() && (i == 0 || !is_word(bytes[i - 1], rules.dashed_words)) {
            let len = rest.bytes().take_while(|&b| is_word(b, false) || b == b'.').count();
            Some((Kind::Constant, len))
        } else if is_word(bytes[i], false) {
            let len = rest.bytes().take_while(|&b| is_word(b, rules.dashed_words)).count();
            Some((word_kind(&rules, lang, src, i, &rest[..len]), len))
        } else {
            None
        };
        match found {
            Some((kind, len)) if kind != Kind::Plain => {
                if plain_from < i {
                    out.push((Kind::Plain, &src[plain_from..i]));
                }
                out.push((kind, &src[i..i + len]));
                i += len;
                plain_from = i;
            }
            Some((_, len)) => i += len.max(1),
            None => i += rest.chars().next().map_or(1, char::len_utf8),
        }
    }
    if plain_from < src.len() {
        out.push((Kind::Plain, &src[plain_from..]));
    }
    out
}

/// Rust runs, one list per line of `src`.
pub fn lines(src: &str) -> Vec<Vec<(Kind, &str)>> {
    lines_for(Lang::Rust, src)
}

/// The runs of `src`, one list per line.
pub fn lines_for(lang: Lang, src: &str) -> Vec<Vec<(Kind, &str)>> {
    let mut lines = vec![Vec::new()];
    for (kind, text) in tokens_for(lang, src) {
        for (n, part) in text.split('\n').enumerate() {
            if n > 0 {
                lines.push(Vec::new());
            }
            if !part.is_empty() {
                lines.last_mut().unwrap().push((kind, part));
            }
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLES: &[(Lang, &str)] = &[
        (Lang::Script, "export function A({ n }: { n: number }) {\n  return <p className=\"x\">{`${n}%`} it's</p> // hi\n}\n/* end */"),
        (Lang::Html, "<!-- note -->\n<a href=\"/x\" aria-label=\"Go\">Don't go</a>"),
        (Lang::Css, ".card:hover {\n  border-radius: 0.75rem; /* round */\n  box-shadow: 0 4px rgb(0 0 0 / 0.08);\n}"),
        (Lang::Json, "{\n  \"name\": \"x\",\n  \"private\": true,\n  \"n\": 1.5\n}"),
        (Lang::Python, "def f(a: int) -> float:\n    \"\"\"Doc.\"\"\"\n    return a / 2  # half\nprint(f\"{f(4):.1f}%\")"),
        (Lang::Markdown, "# Title\n- it's `code` here\n> quote"),
        (Lang::Plain, "é ' \" ` unclosed"),
        (Lang::Rust, "let s = r#\"a \"quoted\" b\"#; let t = r\"x\"; let u = 'é';"),
    ];

    #[test]
    fn tokens_lose_nothing() {
        for &(lang, src) in SAMPLES.iter().chain([(Lang::Rust, "")].iter()) {
            let joined: String = tokens_for(lang, src).iter().map(|token| token.1).collect();
            assert_eq!(joined, src, "{lang:?}");
            assert_eq!(lines_for(lang, src).len(), src.split('\n').count(), "{lang:?}");
        }
    }

    #[test]
    fn tokens_are_classified() {
        let check = |lang, src, expected: &[(Kind, &str)]| {
            let found = tokens_for(lang, src);
            for item in expected {
                assert!(found.contains(item), "{lang:?}: {item:?} missing from {found:?}");
            }
        };
        check(
            Lang::Rust,
            r#"let s: &'static str = "a\"b"; // hi"#,
            &[(Kind::Keyword, "let"), (Kind::Type, "'static"), (Kind::Str, r#""a\"b""#), (Kind::Comment, "// hi")],
        );
        check(
            Lang::Rust,
            r##"view! { <Button size=Size::Xs>{ARROW_UP}</Button> <div class=x /> } r#"a "b""#"##,
            &[
                (Kind::Macro, "view"),
                (Kind::Type, "Button"),
                (Kind::Attr, "size"),
                (Kind::Constant, "ARROW_UP"),
                (Kind::Tag, "div"),
                (Kind::Str, r##"r#"a "b""#"##),
            ],
        );
        check(
            Lang::Script,
            "import { a } from \"b\"\nconst f = () => <Button onClick={go}>{`x`}</Button>",
            &[
                (Kind::Keyword, "import"),
                (Kind::Str, "\"b\""),
                (Kind::Tag, "Button"),
                (Kind::Attr, "onClick"),
                (Kind::Str, "`x`"),
            ],
        );
        check(Lang::Html, "<a aria-label=\"x\">", &[(Kind::Tag, "a"), (Kind::Attr, "aria-label")]);
        check(Lang::Css, "  border-radius: 1rem;", &[(Kind::Attr, "border-radius"), (Kind::Constant, "1rem")]);
        check(Lang::Json, "{ \"a\": \"b\", \"c\": true }", &[(Kind::Attr, "\"a\""), (Kind::Str, "\"b\""), (Kind::Keyword, "true")]);
        check(Lang::Python, "def f(): # x", &[(Kind::Keyword, "def"), (Kind::Function, "f"), (Kind::Comment, "# x")]);
        check(Lang::Markdown, "# Title\n> note", &[(Kind::Keyword, "# Title"), (Kind::Comment, "> note")]);
    }
}
