// SPDX-FileCopyrightText: 2026 HM Munich University of Applied Sciences, Stefan Wallentowitz
//
// SPDX-License-Identifier: MIT

use std::path::Path;

use pss_lexer::Lexed;

/// The tokens must add up to exactly the input: every byte belongs to one
/// token. `what` names the input in the failure message.
fn assert_lossless(src: &str, lexed: &Lexed, what: &str) {
    let text: String = lexed.tokens.iter().map(|t| &src[t.range]).collect();
    assert_eq!(text, src, "not lossless: {what}");
}

/// Lexes every `test_data/lexer/*.pss` file and compares the token dump with
/// the `.txt` file next to it.
#[test]
fn lexer_snapshots() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("test_data/lexer");
    test_utils::dir_tests(&dir, "txt", |src| {
        let lexed = pss_lexer::lex(src);
        assert_lossless(src, &lexed, "snapshot input");
        pss_lexer::debug_dump(src, &lexed)
    });
}

/// Lexes the code examples of the PSS specification, if they have been
/// extracted (see DEVELOP.md). They are not in git, so CI skips this test.
#[test]
fn spec_examples() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/corpus/spec");
    if !dir.is_dir() {
        eprintln!("skipped: no spec examples in {}", dir.display());
        return;
    }
    let files = test_utils::collect_files(&dir, "pss");
    assert!(!files.is_empty(), "no spec examples in {}", dir.display());
    let mut errors = Vec::new();
    for path in &files {
        let name = path.file_name().unwrap().to_string_lossy();
        let src = std::fs::read_to_string(path).unwrap();
        let lexed = pss_lexer::lex(&src);
        assert_lossless(&src, &lexed, &name);
        for e in &lexed.errors {
            errors.push(format!("{name} {:?}: {}", e.range, e.message));
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
    eprintln!("lexed {} spec examples", files.len());
}

/// Inputs that end in the middle of a token or contain odd characters still
/// produce tokens that add up to exactly the input.
#[test]
fn lexer_is_lossless_on_garbage() {
    let inputs = [
        "",
        "\"",
        "\"\"\"",
        "/*",
        "'h",
        "8'",
        "\\",
        "€ ü ∀",
        "a\u{0}b",
        "1..2 1.5 1e3 0x_ff 8'shFF",
        "a # b /* c",
    ];
    for src in inputs {
        assert_lossless(src, &pss_lexer::lex(src), &format!("{src:?}"));
    }
}
