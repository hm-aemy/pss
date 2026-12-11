// SPDX-FileCopyrightText: 2026 HM Munich University of Applied Sciences, Stefan Wallentowitz
//
// SPDX-License-Identifier: MIT

//! The single `SyntaxKind` enum shared by lexer, parser and syntax tree.
//!
//! Token kinds, keywords and node kinds all live here so that the rowan tree
//! can store them as a plain `u16`.

macro_rules! syntax_kinds {
    (
        tokens { $($tok:ident,)* }
        punct { $($p_name:ident = $p_text:literal,)* }
        keywords { $($k_name:ident = $k_text:literal,)* }
        nodes { $($node:ident,)* }
    ) => {
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
        // 'rowan' uses u16, so this is how the enum must be stored
        #[repr(u16)]
        // Grammar terminal shall be upper case (see below terminals), silence warnings
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        pub enum SyntaxKind {
            $($tok,)*
            $($p_name,)*
            $($k_name,)*
            $($node,)*
        }

        impl SyntaxKind {
            /// Looks up a reserved keyword.
            pub fn from_keyword(text: &str) -> Option<SyntaxKind> {
                match text {
                    $($k_text => Some(SyntaxKind::$k_name),)*
                    _ => None,
                }
            }

            /// Looks up a punctuation token by its exact text.
            pub fn from_punct(text: &str) -> Option<SyntaxKind> {
                match text {
                    $($p_text => Some(SyntaxKind::$p_name),)*
                    _ => None,
                }
            }

            /// The fixed source text of a punctuation or keyword kind.
            pub fn text(self) -> Option<&'static str> {
                match self {
                    $(SyntaxKind::$p_name => Some($p_text),)*
                    $(SyntaxKind::$k_name => Some($k_text),)*
                    _ => None,
                }
            }

            /// Every kind, in declaration order: `ALL[k as usize] == k`.
            pub const ALL: &[SyntaxKind] =
                &[
                    $(SyntaxKind::$tok,)*
                    $(SyntaxKind::$p_name,)*
                    $(SyntaxKind::$k_name,)*
                    $(SyntaxKind::$node,)*
                ];
        }
    };
}

syntax_kinds! {
    tokens {
        ERROR,
        WHITESPACE,
        COMMENT,
        IDENT,
        INT_NUMBER,
        FLOAT_NUMBER,
        STRING,
        TRIPLE_STRING,
    }
    punct {
        L_PAREN = "(",
        R_PAREN = ")",
        L_BRACK = "[",
        R_BRACK = "]",
        L_CURLY = "{",
        R_CURLY = "}",
        SEMICOLON = ";",
        COMMA = ",",
        DOT = ".",
        DOT2 = "..",
        DOT3 = "...",
        COLON = ":",
        COLON2 = "::",
        QUESTION = "?",
        EQ = "=",
        EQ2 = "==",
        NEQ = "!=",
        LT = "<",
        LTEQ = "<=",
        GT = ">",
        // `>=`, `>>` and `>>=` are never produced by the lexer (it always
        // emits single `>`), so that `a<b<c>>` closes two template argument
        // lists. The parser glues adjacent `>` tokens where an operator is
        // expected.
        GTEQ = ">=",
        SHR = ">>",
        SHREQ = ">>=",
        SHL = "<<",
        SHLEQ = "<<=",
        PLUS = "+",
        MINUS = "-",
        STAR = "*",
        STAR2 = "**",
        SLASH = "/",
        PERCENT = "%",
        AMP = "&",
        AMP2 = "&&",
        PIPE = "|",
        PIPE2 = "||",
        CARET = "^",
        TILDE = "~",
        BANG = "!",
        THIN_ARROW = "->",
        PLUSEQ = "+=",
        MINUSEQ = "-=",
        AMPEQ = "&=",
        PIPEEQ = "|=",
        AT = "@",
    }
    // Exactly the reserved keywords of PSS 3.1, Table 3 (4.4).
    keywords {
        ABSTRACT_KW = "abstract",
        ACTION_KW = "action",
        ACTIVITY_KW = "activity",
        ANNOTATION_KW = "annotation",
        ARRAY_KW = "array",
        AS_KW = "as",
        ASSERT_KW = "assert",
        ATOMIC_KW = "atomic",
        BIND_KW = "bind",
        BINS_KW = "bins",
        BIT_KW = "bit",
        BODY_KW = "body",
        BOOL_KW = "bool",
        BREAK_KW = "break",
        BUFFER_KW = "buffer",
        CHANDLE_KW = "chandle",
        CLASS_KW = "class",
        COMPILE_KW = "compile",
        COMPONENT_KW = "component",
        CONCAT_KW = "concat",
        CONST_KW = "const",
        CONSTRAINT_KW = "constraint",
        CONTINUE_KW = "continue",
        COVER_KW = "cover",
        COVERGROUP_KW = "covergroup",
        COVERPOINT_KW = "coverpoint",
        CROSS_KW = "cross",
        DECLARATION_KW = "declaration",
        DEFAULT_KW = "default",
        DISABLE_KW = "disable",
        DIST_KW = "dist",
        DO_KW = "do",
        DYNAMIC_KW = "dynamic",
        ELSE_KW = "else",
        ENUM_KW = "enum",
        EVENTUALLY_KW = "eventually",
        EXEC_KW = "exec",
        EXPORT_KW = "export",
        EXTEND_KW = "extend",
        FALSE_KW = "false",
        FILE_KW = "file",
        FLOAT32_KW = "float32",
        FLOAT64_KW = "float64",
        FORALL_KW = "forall",
        FOREACH_KW = "foreach",
        FUNCTION_KW = "function",
        HAS_KW = "has",
        HEADER_KW = "header",
        IF_KW = "if",
        IFF_KW = "iff",
        IGNORE_BINS_KW = "ignore_bins",
        ILLEGAL_BINS_KW = "illegal_bins",
        IMPORT_KW = "import",
        IN_KW = "in",
        INIT_DOWN_KW = "init_down",
        INIT_UP_KW = "init_up",
        INOUT_KW = "inout",
        INPUT_KW = "input",
        INSTANCE_KW = "instance",
        INT_KW = "int",
        JOIN_BRANCH_KW = "join_branch",
        JOIN_FIRST_KW = "join_first",
        JOIN_NONE_KW = "join_none",
        JOIN_SELECT_KW = "join_select",
        LIST_KW = "list",
        LOCK_KW = "lock",
        MAP_KW = "map",
        MATCH_KW = "match",
        MONITOR_KW = "monitor",
        MUTABLE_KW = "mutable",
        NULL_KW = "null",
        NUMERIC_KW = "numeric",
        OUTPUT_KW = "output",
        OVERLAP_KW = "overlap",
        OVERRIDE_KW = "override",
        PACKAGE_KW = "package",
        PARALLEL_KW = "parallel",
        POOL_KW = "pool",
        POST_SOLVE_KW = "post_solve",
        PRE_BODY_KW = "pre_body",
        PRE_SOLVE_KW = "pre_solve",
        PRIVATE_KW = "private",
        PROTECTED_KW = "protected",
        PUBLIC_KW = "public",
        PURE_KW = "pure",
        RAND_KW = "rand",
        RANDOMIZE_KW = "randomize",
        REF_KW = "ref",
        REPEAT_KW = "repeat",
        REPLICATE_KW = "replicate",
        RESOURCE_KW = "resource",
        RETURN_KW = "return",
        RUN_END_KW = "run_end",
        RUN_START_KW = "run_start",
        SCHEDULE_KW = "schedule",
        SELECT_KW = "select",
        SEQUENCE_KW = "sequence",
        SET_KW = "set",
        SHARE_KW = "share",
        SOFT_KW = "soft",
        SOLVE_KW = "solve",
        STATE_KW = "state",
        STATIC_KW = "static",
        STREAM_KW = "stream",
        STRING_KW = "string",
        STRUCT_KW = "struct",
        SUPER_KW = "super",
        SYMBOL_KW = "symbol",
        TARGET_KW = "target",
        THIS_KW = "this",
        TRUE_KW = "true",
        TYPE_KW = "type",
        TYPEDEF_KW = "typedef",
        UNIQUE_KW = "unique",
        VOID_KW = "void",
        WHILE_KW = "while",
        WITH_KW = "with",
        YIELD_KW = "yield",
    }
    nodes {
    }
}

impl SyntaxKind {
    /// Converts a raw rowan kind back.
    ///
    /// # Panics
    /// If `raw` is not a valid kind.
    pub fn from_raw(raw: u16) -> SyntaxKind {
        SyntaxKind::ALL[raw as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::SyntaxKind;

    #[test]
    fn raw_roundtrip() {
        for (i, kind) in SyntaxKind::ALL.iter().enumerate() {
            assert_eq!(*kind as usize, i);
        }
    }

    #[test]
    fn keyword_and_punct_tables_are_consistent() {
        for kind in SyntaxKind::ALL {
            if let Some(text) = kind.text() {
                let back = SyntaxKind::from_keyword(text).or_else(|| SyntaxKind::from_punct(text));
                assert_eq!(back, Some(*kind));
            }
        }
    }
}
