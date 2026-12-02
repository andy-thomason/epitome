//! The errors the compiler reports, as values: what went wrong and what the
//! message needs, with the wording in one place (`Display`) and rustc's error
//! code, where there is one, in another (`ErrorKind::code`).
//!
//! Every stage reports with these: `source::Error` (lexing, parsing, `cfg`,
//! macro expansion) pairs one with the source text it is at, and
//! `borrowck::Diagnostic` with a file, line and column. `Other` holds what is
//! still made as text, until its stage is moved over.

use std::fmt;

pub use crate::error_codes::Code;

impl Code {
    pub fn parse(s: &str) -> Option<Code> {
        Code::ALL.iter().copied().find(|c| c.as_str() == s)
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// What the parser wanted where it stopped.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Expected {
    /// A particular token: `;`, `=>`, `for`.
    Token(String),
    /// `(`, `[` or `{`.
    Delimiter,
    /// `,` or `}` after a match arm.
    ArmSeparator,
    ConstOrMut,
    EndOfInput,
    Expression,
    Type,
    Pattern,
    PathSegment,
    /// What follows `::` in a `use`: a path, `*` or `{`.
    UseTree,
    Item,
    Name,
    /// A loop or block after a label.
    LabelTarget,
    LifetimeOrName,
    FieldOrMethodName,
}

impl fmt::Display for Expected {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let s = match self {
            Expected::Token(t) => return write!(f, "`{t}`"),
            Expected::Delimiter => "`(`, `[` or `{`",
            Expected::ArmSeparator => "`,` or `}` after a match arm",
            Expected::ConstOrMut => "`const` or `mut`",
            Expected::EndOfInput => "the end of the input",
            Expected::Expression => "an expression",
            Expected::Type => "a type",
            Expected::Pattern => "a pattern",
            Expected::PathSegment => "a path segment",
            Expected::UseTree => "a path, `*` or `{`",
            Expected::Item => "an item",
            Expected::Name => "a name",
            Expected::LabelTarget => "a loop or block after a label",
            Expected::LifetimeOrName => "a lifetime or a name",
            Expected::FieldOrMethodName => "a field or method name",
        };
        f.write_str(s)
    }
}

/// What went wrong.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum ErrorKind {
    // ---- lexing ----
    UnterminatedBlockComment,
    UnexpectedCharacter(char),
    UnterminatedChar,
    EmptyOrUnterminatedChar,
    BadEscape,
    UnterminatedString,
    /// `r#` not followed by `"`.
    RawStringQuote,
    UnterminatedRawString,

    // ---- parsing ----
    /// `found` is `None` at the end of the input.
    Expected { what: Expected, found: Option<String> },
    /// A closing delimiter that does not match the open one.
    Mismatched { close: String, open: String },
    Unclosed(String),

    // ---- `cfg` ----
    CfgEnd,
    CfgPredicate,
    CfgNameValue,
    CfgCommaOrParen,
    CfgNotArity,
    CfgOperator(String),
    CfgString,
    /// `#[cfg]` without `(predicate)`.
    CfgAttribute,
    /// `#[cfg_attr]` without `(predicate, attributes)`.
    CfgAttrAttribute,
    /// A `cfg!` without a predicate.
    CfgMacroPredicate,

    // ---- `macro_rules!` ----
    MatcherDelimiters,
    RuleArrow,
    TranscriberDelimiters,
    FragmentSpecifier(String),
    RepetitionOperator,
    MetavariableExpression,

    // ---- macro expansion ----
    NoProcMacroServer,
    RecursionLimit,
    NotFunctionLike(String),
    AsmTemplate,
    /// An error in a macro's expansion.
    Expanding { name: String, inner: Box<ErrorKind> },
    /// An error in what a proc macro gave back.
    ProcMacroOutput { name: String, inner: Box<ErrorKind> },
    InAsm(Box<ErrorKind>),
    /// A proc macro that failed.
    ProcMacro { name: String, inner: Box<ErrorKind> },
    /// A `macro_rules!` macro that could not be expanded.
    InMacro { name: String, inner: Box<ErrorKind> },
    /// `error` is the system's.
    CannotRead { path: String, error: String },
    /// `#[derive(Trait)]` on a union, for a trait that cannot be.
    DeriveOnUnion(String),
    /// `#[derive(Default)]` on an enum with no `#[default]` variant.
    DefaultNeedsVariant,
    DefaultVariantNotUnit,
    NotBuiltinDerive(String),
    GlobalAllocatorNotStatic,
    StaticWithoutName,
    /// `#[derive]` on something that is not a struct, enum or union.
    DeriveTarget,
    /// `mod name;` with both `name.rs` and `name/mod.rs`.
    ModuleInTwoFiles { name: String, flat: String, nested: String },
    /// `mod name;` with neither.
    ModuleFileMissing { name: String, flat: String, nested: String },

    // ---- `macro_rules!` expansion ----
    NoRuleMatches,
    /// Metavariables of one repetition that repeat different numbers of times.
    RepeatMismatch { name: String, count: usize, others: usize },
    StillRepeating(String),
    /// A repetition in a transcriber with no repeating metavariable in it.
    RepetitionWithoutVariable,
    /// `${index()}` outside a repetition.
    IndexOutsideRepetition,
    /// `${concat(..)}` of a metavariable that is not one token.
    ConcatToken(String),

    // ---- the proc-macro server ----
    /// `error` is the system's.
    ProcMacroStart { path: String, error: String },
    ProcMacroStopped,
    /// An answer to a request (`ListMacros`, `ExpandMacro`) not of its form.
    ProcMacroBadAnswer(&'static str),
    ProcMacroBadMacro,
    /// The server could not load a library: `error` is its report.
    ProcMacroLoad { lib: String, error: String },
    /// A macro's own error (its panic message).
    ProcMacroFailed(String),
    /// A token tree from the server without the part named.
    BadTokenTree(&'static str),

    // ---- built-in macros ----
    /// `compile_error!("message")`.
    CompileError(String),
    EnvNotSet(String),
    CfgSelectArrow,
    CfgSelectNoArm,
    FormatArgsNoString,
    BadFormatString,
    PositionalAfterNamed,
    FormatArgument { index: String, count: usize },
    FormatUnmatchedBrace,
    FormatUnmatchedOpenBrace,
    /// A width or precision over 65535.
    FormatCountTooLarge,
    /// `{inner}` whose precision is not one.
    FormatPrecision(String),
    /// `{inner}` that is not a placeholder.
    FormatPlaceholder(String),
    FormatTrait(String),

    // ---- borrow checking ----
    UseOfMoved,
    AssignToPartOfMoved,
    Uninitialized,
    PartlyInitialized,
    AssignTwice,
    MoveOutOfStatic,
    MoveOutOfBorrow,
    MoveOutOfIndex,
    MoveOutOfSlice,
    MoveOutOfDrop,
    BorrowAsMutable,
    AssignImmutable,
    UseWhileMutBorrowed,
    MutBorrowTwice,
    SharedWhileMutBorrowed,
    MutWhileShared,
    AssignBorrowed,
    MoveBorrowed,
    DoesNotLiveLongEnough,
    TemporaryDropped,
    ReturnsLocalData,
    /// A closure that outlives the function and borrows `place` of it.
    ClosureOutlivesFunction(Option<String>),
    ClosureOutlivesBlock,
    EscapesClosure,
    EscapesFunction,
}

impl ErrorKind {
    /// rustc's code for it, if it has one.
    pub fn code(&self) -> Option<Code> {
        use ErrorKind::*;
        Some(match self {
            UseOfMoved | AssignToPartOfMoved => Code::E0382,
            Uninitialized | PartlyInitialized => Code::E0381,
            AssignTwice => Code::E0384,
            MoveOutOfStatic | MoveOutOfBorrow => Code::E0507,
            MoveOutOfIndex | MoveOutOfSlice => Code::E0508,
            MoveOutOfDrop => Code::E0509,
            BorrowAsMutable => Code::E0596,
            AssignImmutable => Code::E0594,
            UseWhileMutBorrowed => Code::E0503,
            MutBorrowTwice => Code::E0499,
            SharedWhileMutBorrowed | MutWhileShared => Code::E0502,
            AssignBorrowed => Code::E0506,
            MoveBorrowed => Code::E0505,
            DoesNotLiveLongEnough => Code::E0597,
            TemporaryDropped => Code::E0716,
            ReturnsLocalData => Code::E0515,
            ClosureOutlivesFunction(_) | ClosureOutlivesBlock => Code::E0373,
            EscapesClosure | EscapesFunction => Code::E0521,
            _ => return None,
        })
    }
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use ErrorKind::*;
        let s = match self {
            UnterminatedBlockComment => "unterminated block comment",
            UnexpectedCharacter(c) => return write!(f, "unexpected character {c:?}"),
            UnterminatedChar => "unterminated character literal",
            EmptyOrUnterminatedChar => "empty or unterminated character literal",
            BadEscape => "bad escape",
            UnterminatedString => "unterminated string",
            RawStringQuote => "expected `\"` in raw string",
            UnterminatedRawString => "unterminated raw string",

            Expected { what, found: Some(t) } => return write!(f, "expected {what}, found `{t}`"),
            Expected { what, found: None } => return write!(f, "expected {what}, found the end of the input"),
            Mismatched { close, open } => return write!(f, "`{close}` does not match `{open}`"),
            Unclosed(o) => return write!(f, "unclosed `{o}`"),

            CfgEnd => "expected the end of the `cfg` predicate",
            CfgPredicate => "expected a `cfg` predicate",
            CfgNameValue => "expected `name = \"value\"`",
            CfgCommaOrParen => "expected `,` or `)`",
            CfgNotArity => "`not` takes one predicate",
            CfgOperator(name) => return write!(f, "unknown `cfg` operator `{name}`"),
            CfgString => "expected a string",
            CfgAttribute => "expected `cfg(predicate)`",
            CfgAttrAttribute => "expected `cfg_attr(predicate, attributes)`",
            CfgMacroPredicate => "expected a predicate",

            MatcherDelimiters => "expected a macro matcher in delimiters",
            RuleArrow => "expected `=>`",
            TranscriberDelimiters => "expected a macro transcriber in delimiters",
            FragmentSpecifier(s) => return write!(f, "unknown fragment specifier `{s}`"),
            RepetitionOperator => "expected `*`, `+` or `?` after a repetition",
            MetavariableExpression => "unknown metavariable expression",

            NoProcMacroServer => "proc-macro libraries need a proc-macro server",
            RecursionLimit => "recursion limit reached while expanding macros",
            NotFunctionLike(name) => return write!(f, "`{name}` is not a function-like macro"),
            AsmTemplate => "an `asm!` template that is not a string",
            Expanding { name, inner } => return write!(f, "expanding `{name}!`: {inner}"),
            ProcMacroOutput { name, inner } => return write!(f, "output of `{name}`: {inner}"),
            InAsm(inner) => return write!(f, "in `asm!`: {inner}"),
            ProcMacro { name, inner } => return write!(f, "proc macro `{name}`: {inner}"),
            InMacro { name, inner } => return write!(f, "in `{name}!`: {inner}"),
            CannotRead { path, error } => return write!(f, "cannot read `{path}`: {error}"),
            DeriveOnUnion(t) => return write!(f, "`{t}` cannot be derived for a union"),
            DefaultNeedsVariant => "`#[derive(Default)]` on an enum needs a `#[default]` variant",
            DefaultVariantNotUnit => "the `#[default]` variant must be a unit variant",
            NotBuiltinDerive(t) => return write!(f, "`{t}` is not a built-in derive"),
            GlobalAllocatorNotStatic => "`#[global_allocator]` applies only to statics",
            StaticWithoutName => "a static without a name",
            DeriveTarget => "`derive` applies only to structs, enums and unions",
            ModuleInTwoFiles { name, flat, nested } => return write!(f, "module `{name}` is in both `{flat}` and `{nested}`"),
            ModuleFileMissing { name, flat, nested } => return write!(f, "no file for module `{name}`: neither `{flat}` nor `{nested}`"),

            NoRuleMatches => "no rule of the macro matches this input",
            RepeatMismatch { name, count, others } => return write!(f, "metavariable `{name}` repeats {count} times, but others {others}"),
            StillRepeating(name) => return write!(f, "metavariable `{name}` is still repeating here"),
            RepetitionWithoutVariable => "a repetition in the transcriber uses no repeating metavariable",
            IndexOutsideRepetition => "`${index()}` outside a repetition",
            ConcatToken(v) => return write!(f, "`${{concat}}` needs `{v}` to be one token here"),

            ProcMacroStart { path, error } => return write!(f, "cannot start `{path}`: {error}"),
            ProcMacroStopped => "the proc-macro server stopped (a macro may have crashed it)",
            ProcMacroBadAnswer(req) => return write!(f, "bad answer to {req}"),
            ProcMacroBadMacro => "bad macro in ListMacros",
            ProcMacroLoad { lib, error } => return write!(f, "cannot load `{lib}`: {error}"),
            ProcMacroFailed(m) => m,
            BadTokenTree(what) => return write!(f, "bad token tree: no `{what}`"),

            CompileError(m) => m,
            EnvNotSet(var) => return write!(f, "environment variable `{var}` is not set"),
            CfgSelectArrow => "expected `=>` in `cfg_select!`",
            CfgSelectNoArm => "no arm of `cfg_select!` matches",
            FormatArgsNoString => "`format_args!` without a format string",
            BadFormatString => "bad format string",
            PositionalAfterNamed => "a positional argument after named ones in `format_args!`",
            FormatArgument { index, count } => return write!(f, "`format_args!` refers to argument {index}, but has {count}"),
            FormatUnmatchedBrace => "unmatched `}` in format string",
            FormatUnmatchedOpenBrace => "unmatched `{` in format string",
            FormatCountTooLarge => "a width or precision over 65535 in a format string",
            FormatPrecision(inner) => return write!(f, "bad precision in `{{{inner}}}`"),
            FormatPlaceholder(inner) => return write!(f, "bad placeholder `{{{inner}}}` in format string"),
            FormatTrait(t) => return write!(f, "unknown format trait `{t}`"),

            UseOfMoved => "use of moved value",
            AssignToPartOfMoved => "assign to part of moved value",
            Uninitialized => "used binding isn't initialized",
            PartlyInitialized => "partially assigned binding isn't fully initialized",
            AssignTwice => "cannot assign twice to immutable variable",
            MoveOutOfStatic => "cannot move out of a static item",
            MoveOutOfBorrow => "cannot move out of a borrow",
            MoveOutOfIndex => "cannot move out of an array or slice by an index",
            MoveOutOfSlice => "cannot move out of a slice",
            MoveOutOfDrop => "cannot move out of a type that implements `Drop`",
            BorrowAsMutable => "cannot borrow as mutable",
            AssignImmutable => "cannot assign",
            UseWhileMutBorrowed => "cannot use a value while it is mutably borrowed",
            MutBorrowTwice => "cannot borrow as mutable more than once at a time",
            SharedWhileMutBorrowed => "cannot borrow as immutable because it is also borrowed as mutable",
            MutWhileShared => "cannot borrow as mutable because it is also borrowed as immutable",
            AssignBorrowed => "cannot assign to a borrowed value",
            MoveBorrowed => "cannot move out of a value while it is borrowed",
            DoesNotLiveLongEnough => "a borrowed value does not live long enough",
            TemporaryDropped => "a temporary value is dropped while borrowed",
            ReturnsLocalData => "cannot return a value referencing data owned by the current function",
            ClosureOutlivesFunction(Some(p)) => return write!(f, "closure may outlive the current function, but it borrows `{p}`"),
            ClosureOutlivesFunction(None) => "closure may outlive the current function, but it borrows a variable",
            ClosureOutlivesBlock => "closure may outlive the current block, but it borrows a variable",
            EscapesClosure => "borrowed data escapes outside of closure",
            EscapesFunction => "borrowed data escapes outside of the function",

        };
        f.write_str(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip() {
        for &c in Code::ALL {
            assert_eq!(Code::parse(c.as_str()), Some(c));
        }
    }

    #[test]
    fn wording() {
        let e = ErrorKind::Expected { what: Expected::Token(";".into()), found: Some("}".into()) };
        assert_eq!(e.to_string(), "expected `;`, found `}`");
        let e = ErrorKind::Expanding { name: "foo".into(), inner: Box::new(ErrorKind::Expected { what: Expected::EndOfInput, found: Some(";".into()) }) };
        assert_eq!(e.to_string(), "expanding `foo!`: expected the end of the input, found `;`");
        assert_eq!(ErrorKind::DoesNotLiveLongEnough.code(), Some(Code::E0597));
        assert_eq!(ErrorKind::RecursionLimit.code(), None);
    }
}
