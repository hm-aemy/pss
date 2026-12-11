// SPDX-FileCopyrightText: 2026 HM Munich University of Applied Sciences, Stefan Wallentowitz
//
// SPDX-License-Identifier: MIT

//! The logos-generated raw tokenizer. Keywords and punctuation are resolved
//! to [`SyntaxKind`]s afterwards so that their spelling lives in one place.

use logos::{Lexer, Logos};

use crate::{LexError, SyntaxKind, TextRange};

#[derive(Logos, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RawToken {
    #[regex(r"[ \t\r\n\f]+")]
    Whitespace,

    #[regex(r"//[^\n]*", allow_greedy = true)]
    LineComment,

    #[token("/*", block_comment)]
    BlockComment(bool),

    // Identifiers (B.1). The patterns are deliberately permissive so a
    // malformed identifier stays one token; `check_ident` reports what is wrong
    // with it.
    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*")]
    Ident,

    /// Escaped identifier: `\` followed by printable non-whitespace ASCII
    /// (terminated by whitespace or end of file, 4.3).
    #[regex(r"\\[\x21-\x7E]+")]
    EscapedIdent,

    // Integer literals (B.20). The patterns are deliberately permissive
    // (any hex digit in any radix, digits optional) so a malformed literal
    // stays one token; `check_int` reports what is wrong with it.
    //
    // dec_number / oct_number
    #[regex(r"[0-9][0-9_]*")]
    // hex_number / bin_number
    #[regex(r"0[xXbB][0-9a-fA-F_]*")]
    // based numbers: [dec_number] ' [s] (b|o|d|h) digits
    #[regex(r"([0-9][0-9_]*)?'[sS]?[bBoOdDhH][0-9a-fA-F_]*")]
    Int,

    #[regex(r"[0-9][0-9_]*\.[0-9][0-9_]*([eE][+-]?[0-9][0-9_]*)?")]
    #[regex(r"[0-9][0-9_]*[eE][+-]?[0-9][0-9_]*")]
    Float,

    #[regex(r#""([^"\\\n]|\\.)*""#)]
    String,

    #[regex(r#""([^"\\\n]|\\.)*"#)]
    UnterminatedString,

    #[token(r#"""""#, triple_string)]
    TripleString(bool),

    // Note: no `>=`, `>>`, `>>=` – see `SyntaxKind::GTEQ`.
    #[token("(")]
    #[token(")")]
    #[token("[")]
    #[token("]")]
    #[token("{")]
    #[token("}")]
    #[token(";")]
    #[token(",")]
    #[token(".")]
    #[token("..")]
    #[token("...")]
    #[token(":")]
    #[token("::")]
    #[token("?")]
    #[token("=")]
    #[token("==")]
    #[token("!=")]
    #[token("<")]
    #[token("<=")]
    #[token(">")]
    #[token("<<")]
    #[token("<<=")]
    #[token("+")]
    #[token("-")]
    #[token("*")]
    #[token("**")]
    #[token("/")]
    #[token("%")]
    #[token("&")]
    #[token("&&")]
    #[token("|")]
    #[token("||")]
    #[token("^")]
    #[token("~")]
    #[token("!")]
    #[token("->")]
    #[token("+=")]
    #[token("-=")]
    #[token("&=")]
    #[token("|=")]
    #[token("@")]
    Punct,
}

/// Consumes the rest of a `/* ... */` comment. Returns whether it was closed.
fn block_comment(lex: &mut Lexer<RawToken>) -> bool {
    consume_until(lex, "*/")
}

/// Consumes the rest of a `"""..."""` string. Returns whether it was closed.
fn triple_string(lex: &mut Lexer<RawToken>) -> bool {
    consume_until(lex, r#"""""#)
}

fn consume_until(lex: &mut Lexer<RawToken>, terminator: &str) -> bool {
    let rest = lex.remainder();
    match rest.find(terminator) {
        Some(i) => {
            lex.bump(i + terminator.len());
            true
        }
        None => {
            lex.bump(rest.len());
            false
        }
    }
}

impl RawToken {
    pub(crate) fn to_kind(
        self,
        text: &str,
        range: TextRange,
        errors: &mut Vec<LexError>,
    ) -> SyntaxKind {
        let mut err = |message: &str| {
            errors.push(LexError {
                message: message.to_string(),
                range,
            })
        };
        match self {
            RawToken::Whitespace => SyntaxKind::WHITESPACE,
            RawToken::LineComment => SyntaxKind::COMMENT,
            RawToken::BlockComment(closed) => {
                if !closed {
                    err("unterminated block comment");
                }
                SyntaxKind::COMMENT
            }
            RawToken::Ident => SyntaxKind::from_keyword(text).unwrap_or(SyntaxKind::IDENT),
            RawToken::EscapedIdent => SyntaxKind::IDENT,
            RawToken::Int => {
                if let Some(message) = check_int(text) {
                    err(&message);
                }
                SyntaxKind::INT_NUMBER
            }
            RawToken::Float => SyntaxKind::FLOAT_NUMBER,
            RawToken::String => SyntaxKind::STRING,
            RawToken::UnterminatedString => {
                err("unterminated string literal");
                SyntaxKind::STRING
            }
            RawToken::TripleString(closed) => {
                if !closed {
                    err("unterminated triple-quoted string");
                }
                SyntaxKind::TRIPLE_STRING
            }
            RawToken::Punct => SyntaxKind::from_punct(text)
                .unwrap_or_else(|| unreachable!("punct token {text:?} unkown")),
        }
    }
}

/// Validates the digits of an integer literal against its radix (B.20).
fn check_int(text: &str) -> Option<String> {
    let (digits, radix, leading_underscore_ok) = if let Some(i) = text.find('\'') {
        let rest = &text[i + 1..];
        let rest = rest.strip_prefix(['s', 'S']).unwrap_or(rest);
        let radix = match rest.as_bytes()[0] {
            b'b' | b'B' => 2,
            b'o' | b'O' => 8,
            b'd' | b'D' => 10,
            _ => 16,
        };
        (&rest[1..], radix, false)
    } else if let Some(rest) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        (rest, 16, false)
    } else if let Some(rest) = text.strip_prefix("0b").or_else(|| text.strip_prefix("0B")) {
        (rest, 2, false)
    } else if text.len() > 1 && text.starts_with('0') {
        // oct_number ::= 0 { oct_digit | _ }
        (&text[1..], 8, true)
    } else {
        (text, 10, true)
    };

    if digits.is_empty() || (!leading_underscore_ok && digits.starts_with('_')) {
        return Some("integer literal is missing digits".to_string());
    }
    if let Some(bad) = digits.chars().find(|&c| c != '_' && !c.is_digit(radix)) {
        let base = match radix {
            2 => "binary",
            8 => "octal",
            10 => "decimal",
            _ => "hexadecimal",
        };
        return Some(format!("invalid digit `{bad}` in {base} literal"));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::check_int;

    #[test]
    fn int_literal_validation() {
        for ok in [
            "0", "42", "1_000", "017", "0_7", "0x1F", "0b1_0", "'h1F", "8'shFF", "4'b1010", "'d9",
        ] {
            assert_eq!(check_int(ok), None, "{ok}");
        }
        for bad in ["0x", "0x_f", "0b", "0b12", "09", "'h", "8'b102", "'o8"] {
            assert!(check_int(bad).is_some(), "{bad}");
        }
    }
}
