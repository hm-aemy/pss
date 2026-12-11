// SPDX-FileCopyrightText: 2026 HM Munich University of Applied Sciences, Stefan Wallentowitz
//
// SPDX-License-Identifier: MIT

//! Lexer for the Portable Stimulus Standard (PSS 3.1).
//!
//! The lexer is *lossless*: every byte of the input belongs to exactly one
//! token, including whitespace, comments and invalid characters (which become
//! [`SyntaxKind::ERROR`] tokens). Problems are reported as [`LexError`]s
//! instead of aborting.

mod raw;
mod syntax_kind;

pub use syntax_kind::SyntaxKind;
pub use text_size::{TextRange, TextSize};

use logos::Logos;

/// Raw tokens produced by the lexer
///
/// The raw tokens are mapped to [`SyntaxKind`]s and their appearance here. This
/// is where keywords and punctuation are resolved to their own kinds so that
/// their spelling lives in one place. The mapping is deliberately permissive so
/// that malformed identifiers and literals stay one token; the [`check_ident`]
/// and [`check_int`] functions report what is wrong with them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
    pub kind: SyntaxKind,
    pub range: TextRange,
}

/// Error during lexer
///
/// Errors will be outside of the lexed vector and show a message and range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    pub message: String,
    pub range: TextRange,
}

/// Lexed PSS source code
///
/// The lexed source code contains a vector of tokens and a vector of errors. The
/// tokens cover the whole input, including whitespace, comments and invalid
/// characters. The errors are outside of the tokens and show a message and range.
#[derive(Debug, Default)]
pub struct Lexed {
    pub tokens: Vec<Token>,
    pub errors: Vec<LexError>,
}

/// Lex a PSS string
///
/// Lex a PSS string into a vector of tokens and a vector of errors. The tokens cover the
/// whole input, including whitespace, comments and invalid characters. The errors are
/// outside of the tokens and show a message and range.
///
/// `src` can only be 4GiB large.
pub fn lex(src: &str) -> Lexed {
    // Input can only be 4GiB in rowan too, so let's safe some memory..
    assert!(
        TextSize::try_from(src.len()).is_ok(),
        "input larger than 4 GiB"
    );

    let mut out = Lexed::default();
    let mut lexer = raw::RawToken::lexer(src);
    while let Some(result) = lexer.next() {
        let span = lexer.span();
        let range = TextRange::new(
            TextSize::try_from(span.start).unwrap(),
            TextSize::try_from(span.end).unwrap(),
        );
        let kind = match result {
            Ok(raw) => raw.to_kind(lexer.slice(), range, &mut out.errors),
            Err(()) => {
                out.errors.push(LexError {
                    message: format!("unexpected character(s) {:?}", lexer.slice()),
                    range,
                });
                SyntaxKind::ERROR
            }
        };
        out.tokens.push(Token { kind, range });
    }

    debug_assert!(is_contiguous(&out.tokens, src.len()));
    out
}

fn is_contiguous(tokens: &[Token], len: usize) -> bool {
    let mut pos = TextSize::new(0);
    for t in tokens {
        if t.range.start() != pos {
            return false;
        }
        pos = t.range.end();
    }
    pos == TextSize::new(len.try_into().unwrap())
}

/// Renders tokens and errors one per line
pub fn debug_dump(src: &str, lexed: &Lexed) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    for t in &lexed.tokens {
        let _ = writeln!(out, "{:?}@{:?} {:?}", t.kind, t.range, &src[t.range]);
    }
    for e in &lexed.errors {
        let _ = writeln!(out, "error {:?}: {}", e.range, e.message);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<SyntaxKind> {
        lex(src).tokens.iter().map(|t| t.kind).collect()
    }

    /// Every keyword and punctuation text lexes to its own kind, except
    /// the `>` combinations the lexer leaves to the parser.
    #[test]
    fn fixed_texts_lex_to_their_kind() {
        use SyntaxKind::*;
        for &kind in SyntaxKind::ALL {
            let Some(text) = kind.text() else { continue };
            let expected = match kind {
                GTEQ => vec![GT, EQ],
                SHR => vec![GT, GT],
                SHREQ => vec![GT, GT, EQ],
                _ => vec![kind],
            };
            assert_eq!(kinds(text), expected, "{text:?}");
        }
    }

    /// Bad input becomes `ERROR` tokens and errors; lexing goes on and the
    /// tokens still cover the whole input.
    #[test]
    fn errors_do_not_stop_lexing() {
        use SyntaxKind::*;
        let src = "a # b /* c";
        let lexed = lex(src);
        let text: String = lexed.tokens.iter().map(|t| &src[t.range]).collect();
        assert_eq!(text, src);
        assert_eq!(
            kinds(src),
            [
                IDENT, WHITESPACE, ERROR, WHITESPACE, IDENT, WHITESPACE, COMMENT
            ]
        );
        let messages: Vec<&str> = lexed.errors.iter().map(|e| e.message.as_str()).collect();
        assert_eq!(
            messages,
            [
                "unexpected character(s) \"#\"",
                "unterminated block comment"
            ]
        );
    }
}
