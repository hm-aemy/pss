<!--
SPDX-FileCopyrightText: 2026 HM Munich University of Applied Sciences, Stefan Wallentowitz

SPDX-License-Identifier: CC-BY-4.0
-->

# pss-lexer

A lossless lexer for the [Accellera Portable Test and Stimulus Standard](https://www.accellera.org/downloads/standards/portable-stimulus)
(PSS) 3.1.

## Features

- **Lossless.** Every byte of the input belongs to exactly one token, including
  whitespace, comments and invalid characters. You can rebuild the source
  exactly from the tokens.
- **Never fails.** Problems such as unterminated strings or comments, or bad
  digits in literals, are collected as `LexError`s. Lexing doesn't stop.
- **Exact to the spec.** Keywords follow Table 3 of PSS 3.1. The lexer handles
  based, hex and binary integer literals (with digit checks), `"""` triple-quoted
  strings and escaped identifiers.
- **Parser-friendly.** The lexer never joins `>` into longer operators, so
  `a<b<8>>` lexes correctly. A parser joins `>>` and `>=` itself where it
  expects an operator.

## Usage

```rust
use pss_lexer::SyntaxKind;

let src = "component pss_top { action A { rand bit[8] x; } }";
let lexed = pss_lexer::lex(src);

for t in &lexed.tokens {
    if !matches!(t.kind, SyntaxKind::WHITESPACE | SyntaxKind::COMMENT) {
        println!("{:?} {:?}", t.kind, &src[t.range]);
    }
}
for e in &lexed.errors {
    eprintln!("{:?}: {}", e.range, e.message);
}
```

## Status

Early and experimental! The lexer covers the full PSS 3.1 token set, but the API
may still change between minor versions.

This is part of the [pss](https://github.com/hm-aemy/pss) project, a PSS front
end and test generator in Rust. A parser and the later stages are being built on
top of it. Issues and contributions are welcome there.

## License

MIT
