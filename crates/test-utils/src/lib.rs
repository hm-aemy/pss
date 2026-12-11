// SPDX-FileCopyrightText: 2026 HM Munich University of Applied Sciences, Stefan Wallentowitz
//
// SPDX-License-Identifier: MIT

//! Data-driven snapshot tests.
//!
//! Each `*.pss` file in a directory is fed to a function, and the output is
//! compared to a file with the same name and a different extension. Run the
//! tests with `UPDATE_EXPECT=1` to create or update the expected files.

use std::path::{Path, PathBuf};

/// All files with extension `ext` in `dir`, sorted by name.
pub fn collect_files(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == ext))
        .collect();
    files.sort();
    files
}

/// Runs `f` on every `.pss` file in `dir` and compares the result with the
/// file of the same name with extension `output_ext`.
///
/// Fails if an expected file has no `.pss` input any more, e.g. after the
/// input was renamed or deleted; such a file would never be checked again.
pub fn dir_tests(dir: &Path, output_ext: &str, f: impl Fn(&str) -> String) {
    let files = collect_files(dir, "pss");
    assert!(!files.is_empty(), "no .pss test files in {}", dir.display());
    for expected in collect_files(dir, output_ext) {
        assert!(
            expected.with_extension("pss").exists(),
            "{} has no .pss input; delete or rename it",
            expected.display()
        );
    }
    for path in files {
        let input = std::fs::read_to_string(&path).unwrap();
        let actual = f(&input);
        expect_test::expect_file![path.with_extension(output_ext)].assert_eq(&actual);
    }
}
