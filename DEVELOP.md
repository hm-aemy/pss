<!--
SPDX-FileCopyrightText: 2026 HM Munich University of Applied Sciences, Stefan Wallentowitz

SPDX-License-Identifier: CC-BY-4.0
-->

# Developing pss

Architecture, workflow and implementation notes. For what is supported, see
the feature table in [README.md](README.md#pss-31-support).

## Spec corpus (local only)

The PSS 3.1 PDF lives in the repo root and is git-ignored, together with
everything derived from it (Accellera copyright — never commit these):

* `tests/corpus/spec/example_NNN.pss` — the spec's 366 PSS code examples
  (plus 3 non-PSS ones as `.txt`).
* `tests/corpus/spec/index.tsv` — per example: number, the clause it appears
  in, file name and title.
* `tests/corpus/spec/clauses.tsv` — number and title of every clause.

The clauses tell which examples exercise a feature of the support table.
Regenerate the files with:

```sh
python3 -m venv .venv && .venv/bin/pip install pymupdf
.venv/bin/python scripts/extract_spec_examples.py Portable_Test_Stimulus_Standard_v3.1.pdf tests/corpus/spec
```

The script undoes the typesetting of the PDF: curly quotes become straight
ones, and `…`, which marks code the spec leaves out, becomes the comment
`/*…*/`. All examples lex without errors (`cargo test -p pss-lexer
spec_examples`).

## Git hooks

`.githooks/pre-commit` refuses a commit when `cargo fmt --all --check`
fails, the same check CI runs. Enable it once per clone:

```sh
git config core.hooksPath .githooks
```
