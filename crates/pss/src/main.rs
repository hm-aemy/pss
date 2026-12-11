// SPDX-FileCopyrightText: 2026 HM Munich University of Applied Sciences, Stefan Wallentowitz
//
// SPDX-License-Identifier: MIT

//! The `pss` command-line tool.

use std::io::{self, BufWriter, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ariadne::{Color, Config, IndexType, Label, Report, ReportKind, Source};
use clap::{Parser, Subcommand};
use pss_lexer::{Lexed, TextRange};

#[derive(Parser)]
#[command(
    name = "pss",
    version,
    about = "Portable Stimulus Standard (PSS 3.1) tooling"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Print the token stream of a file and report lexical errors.
    Lex { file: PathBuf },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::Lex { file } => lex(&file),
    }
}

fn lex(file: &Path) -> ExitCode {
    let src = match std::fs::read_to_string(file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: cannot read {}: {e}", file.display());
            return ExitCode::FAILURE;
        }
    };

    let lexed = pss_lexer::lex(&src);
    match print_tokens(&src, &lexed) {
        // A broken pipe means the reader has stopped, e.g. `pss lex f | head`.
        // That is not an error, but the lex errors are still reported.
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => {}
        Err(e) => {
            eprintln!("error: cannot write output: {e}");
            return ExitCode::FAILURE;
        }
    }

    let errors: Vec<_> = lexed
        .errors
        .iter()
        .map(|e| (e.range, e.message.as_str()))
        .collect();
    report(&file.display().to_string(), &src, &errors)
}

/// Prints one line per token to stdout.
fn print_tokens(src: &str, lexed: &Lexed) -> io::Result<()> {
    // Lock stdout once and buffer the output, instead of locking and
    // flushing for every line as `println!` does.
    let mut out = BufWriter::new(io::stdout().lock());
    for t in &lexed.tokens {
        writeln!(out, "{:?}@{:?} {:?}", t.kind, t.range, &src[t.range])?;
    }
    // Dropping a BufWriter flushes it but ignores errors, so flush here.
    out.flush()
}

/// Prints each error with the offending source line underlined, and returns
/// a failing exit code if there were any.
fn report(name: &str, src: &str, errors: &[(TextRange, &str)]) -> ExitCode {
    let config = Config::default()
        // Our ranges count bytes, which is not ariadne's default (characters).
        .with_index_type(IndexType::Byte)
        // Color codes only make sense on a terminal, not in a file or pipe.
        .with_color(io::stderr().is_terminal());
    for (range, message) in errors {
        let span = (name, usize::from(range.start())..usize::from(range.end()));
        let _ = Report::build(ReportKind::Error, span.clone())
            .with_config(config)
            .with_message(*message)
            .with_label(
                Label::new(span)
                    .with_message(*message)
                    .with_color(Color::Red),
            )
            .finish()
            .eprint((name, Source::from(src)));
    }
    if errors.is_empty() {
        ExitCode::SUCCESS
    } else {
        eprintln!("{} error(s)", errors.len());
        ExitCode::FAILURE
    }
}
