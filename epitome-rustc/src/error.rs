//! The errors the compiler reports, as values: what went wrong and what the
//! message needs, with the wording in one place (`Display`) and rustc's error
//! code, where there is one, in another (`ErrorKind::code`).
//!
//! Every stage reports with these: `source::Error` (lexing, parsing, `cfg`,
//! macro expansion) pairs one with the source text it is at, and
//! `borrowck::Diagnostic` (from borrow checking and type checking) with a
//! file, line and column.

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
    ImplTraitPosition,
    ArgumentOrder,
    ConstraintHere,
    TraitAsType,
    AmbiguousAssoc,
    NonPrimitiveCast,
    InvalidCast,
    NoStructField,
    NoVariantField,
    MissingField,
    UnusedParameter,
    ImportedTwice,
    ImportedAndDefined,
    UndeclaredLabel,
    AnonymousHere,
    ConstInTrait,
    VisibilityHere,
    NotInAllPatterns,
    TwoImplsDefine,
    ManyTraits,
    AssocNotGiven,
    OuterGeneric,
    OuterLocal,
    LocalInConstant,
    NoSuchStruct,
    Overlap,
    Orphan,
    UncoveredParameter,
    Unconstrained,
    CopyAndDrop,
    NotCopy,
    ImplNeedsUnsafe,
    ImplNotUnsafe,
    SelfOnlyInImpl,
    SelfOnlyInTrait,
    NotDynCompatible,
    NotATrait,
    NoSuchTrait,
    /// An unstable thing without its feature.
    Unstable,
    PrivateField,
    PrivateFieldNamed,
    PrivateItem,
    PrivateName,
    DefinedTwice,
    MemberTwice,
    FieldTwice,
    ParameterTwice,
    ParameterBoundTwice,
    BoundTwice,
    UndeclaredLifetime,
    HoleInSignature,
    GenericCount,
    MissingMembers,
    NoTraitMethod,
    NoTraitType,
    NoTraitConst,
    ConstNotMember,
    MethodNotMember,
    TypeNotMember,
    InfiniteSize,
    /// An operation only `unsafe` code may do.
    NeedsUnsafe,
    /// A `match` that leaves values out.
    NonExhaustive,
    /// A pattern that may fail where none may.
    Refutable,
    /// An import of a name there is not.
    UnresolvedImport,
    /// A path through a module or type there is not.
    UnresolvedPrefix,
    /// Evaluating a constant panicked (or overflowed).
    ConstPanic(String),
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

    // ---- type checking (signatures, then bodies) ----
    SelfHereNoType,
    SelfOfNothing,
    InferInSignature,
    DynWithoutTrait,
    FieldOfNotFound,
    LocalInType,
    AssocPathSegments,
    AssocTypeWithoutSelf,
    AssocTypeNotInBounds,
    AssocTypeNotInTrait,
    AssocTypeOfConcrete,
    InherentAssocType,
    BadQualifiedTrait,
    BadTraitObject,
    BoundNotTrait,
    EmptyPathType,
    GenericParamNotFound,
    MissingGenericArg,
    NoFieldRepresentingType,
    NotAType,
    QualifiedPathSegments,
    QualifiedTraitNotFound,
    MacroInType,
    ImplOfNonTrait,
    RecursiveTypeAlias,
    AwaitNotFuture,
    TraitNotImplemented,
    TryNotTry,
    ArgumentsNotFound,
    SelfNoType,
    SelfAsValue,
    BoxWithoutBox,
    DerefPatternNotDeref,
    OffsetOfNotFound,
    TypeAsValue,
    AssocItemNotValue,
    AssocItemNotFound,
    AssocItemOfNonType,
    AssocTypeNotFound,
    BadQualifiedPath,
    CallNotFunction,
    ConstWithoutType,
    DerefNotDeref,
    FieldNotFound,
    FieldOfUnknown,
    TypeLeftUnknown,
    GenericParamAsValue,
    IndexOfUnknown,
    IndexNotIndex,
    NotIntoIterator,
    LocalWithoutType,
    UnexpandedMacro,
    MethodNotFound,
    MismatchedTypes,
    NoSuchPatternField,
    NoSuchQualifiedItem,
    NotAnExpression,
    BinaryOpNotImplemented,
    PathThroughAssocItem,
    PathNotValue,
    PatternOfOtherType,
    QualifiedPathNotValue,
    RangeTypeNotFound,
    RefPatternNotRef,
    StructLiteralOfNonStruct,
    StructAsValue,
    StructVariantAsValue,
    TupleRestOfUnknown,
    UnaryOpNotImplemented,
    UnknownOperator,
    UnresolvedPath,
    UnsupportedExpression,
    UnsupportedPattern,
    VariantAsValue,
    WrongArgCount,
    /// A path in a type that names nothing: its first segment.
    UnresolvedTypePath(String),
    /// A path in a type to something that is not a type: what it is.
    PathKindInType(String),
    /// `Self` where it has no type, with what was found there.
    SelfHereNoTypeAt { def: String, node: String },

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
            NoSuchPatternField => Code::E0026,
            WrongArgCount => Code::E0061,
            ConstPanic(_) => Code::E0080,
            NonExhaustive => Code::E0004,
            Refutable => Code::E0005,
            NeedsUnsafe => Code::E0133,
            DefinedTwice => Code::E0428,
            MemberTwice => Code::E0201,
            FieldTwice => Code::E0124,
            ParameterTwice => Code::E0403,
            ParameterBoundTwice => Code::E0415,
            BoundTwice => Code::E0416,
            UndeclaredLifetime => Code::E0261,
            HoleInSignature => Code::E0121,
            GenericCount => Code::E0107,
            MissingMembers => Code::E0046,
            NoTraitMethod => Code::E0407,
            NoTraitType => Code::E0437,
            NoTraitConst => Code::E0438,
            ConstNotMember => Code::E0323,
            MethodNotMember => Code::E0324,
            TypeNotMember => Code::E0325,
            InfiniteSize => Code::E0072,
            PrivateField => Code::E0616,
            PrivateFieldNamed => Code::E0451,
            PrivateItem => Code::E0624,
            PrivateName => Code::E0603,
            Unstable => Code::E0658,
            Overlap => Code::E0119,
            Orphan => Code::E0117,
            UncoveredParameter => Code::E0210,
            Unconstrained => Code::E0207,
            CopyAndDrop => Code::E0184,
            NotCopy => Code::E0204,
            ImplNeedsUnsafe => Code::E0200,
            ImplNotUnsafe => Code::E0199,
            SelfOnlyInImpl => Code::E0185,
            SelfOnlyInTrait => Code::E0186,
            NotDynCompatible => Code::E0038,
            NotATrait => Code::E0404,
            NoSuchTrait => Code::E0405,
            ImplTraitPosition => Code::E0562,
            ArgumentOrder => Code::E0747,
            ConstraintHere => Code::E0229,
            TraitAsType => Code::E0782,
            AmbiguousAssoc => Code::E0223,
            NonPrimitiveCast => Code::E0605,
            InvalidCast => Code::E0606,
            NoStructField => Code::E0560,
            NoVariantField => Code::E0559,
            MissingField => Code::E0063,
            UnusedParameter => Code::E0392,
            ImportedTwice => Code::E0252,
            ImportedAndDefined => Code::E0255,
            UndeclaredLabel => Code::E0426,
            AnonymousHere => Code::E0637,
            ConstInTrait => Code::E0379,
            VisibilityHere => Code::E0449,
            NotInAllPatterns => Code::E0408,
            TwoImplsDefine => Code::E0592,
            ManyTraits => Code::E0225,
            AssocNotGiven => Code::E0191,
            OuterGeneric => Code::E0401,
            OuterLocal => Code::E0434,
            LocalInConstant => Code::E0435,
            NoSuchStruct => Code::E0422,
            UnresolvedImport => Code::E0432,
            UnresolvedPrefix => Code::E0433,
            MissingGenericArg => Code::E0107,
            InferInSignature => Code::E0121,
            AssocTypeNotInBounds | AssocTypeNotInTrait | AssocTypeNotFound => Code::E0220,
            AssocTypeWithoutSelf => Code::E0223,
            DynWithoutTrait => Code::E0224,
            AwaitNotFuture | TryNotTry | NotIntoIterator | TraitNotImplemented => Code::E0277,
            FieldOfUnknown | IndexOfUnknown | TupleRestOfUnknown | TypeLeftUnknown => Code::E0282,
            MismatchedTypes | PatternOfOtherType | RefPatternNotRef => Code::E0308,
            BinaryOpNotImplemented => Code::E0369,
            RecursiveTypeAlias => Code::E0391,
            BoundNotTrait | ImplOfNonTrait => Code::E0404,
            UnresolvedTypePath(_) => Code::E0412,
            TypeAsValue | StructAsValue => Code::E0423,
            UnresolvedPath => Code::E0425,
            StructVariantAsValue => Code::E0533,
            NotAType => Code::E0573,
            StructLiteralOfNonStruct => Code::E0574,
            NoSuchQualifiedItem => Code::E0576,
            AssocItemNotFound | MethodNotFound => Code::E0599,
            UnaryOpNotImplemented => Code::E0600,
            IndexNotIndex => Code::E0608,
            OffsetOfNotFound | FieldNotFound => Code::E0609,
            DerefNotDeref => Code::E0614,
            CallNotFunction => Code::E0618,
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
            ConstPanic(why) => return f.write_str(why),
            NonExhaustive => "non-exhaustive patterns",
            Refutable => "refutable pattern",
            NeedsUnsafe => "this operation is unsafe and requires an unsafe function or block",
            DefinedTwice => "a name defined twice",
            MemberTwice => "duplicate definitions in an impl",
            FieldTwice => "a field declared twice",
            ParameterTwice => "a generic parameter named twice",
            ParameterBoundTwice => "bound twice in a parameter list",
            BoundTwice => "bound twice in a pattern",
            UndeclaredLifetime => "use of an undeclared lifetime",
            HoleInSignature => "`_` is not allowed in an item signature",
            GenericCount => "the wrong number of generic arguments",
            MissingMembers => "not all trait items implemented",
            NoTraitMethod => "a method that is not a member of the trait",
            NoTraitType => "a type that is not a member of the trait",
            NoTraitConst => "a constant that is not a member of the trait",
            ConstNotMember => "a constant where the trait has something else",
            MethodNotMember => "a method where the trait has something else",
            TypeNotMember => "a type where the trait has something else",
            InfiniteSize => "a recursive type of infinite size",
            PrivateField => "a private field",
            PrivateFieldNamed => "a private field named",
            PrivateItem => "a private associated item",
            PrivateName => "a private item",
            Unstable => "use of an unstable feature",
            Overlap => "conflicting implementations",
            Orphan => "only traits of this crate may be implemented for types outside it",
            UncoveredParameter => "a type parameter must be covered by a local type",
            Unconstrained => "an unconstrained parameter of an impl",
            CopyAndDrop => "`Copy` on a type with a destructor",
            NotCopy => "`Copy` cannot be implemented for this type",
            ImplNeedsUnsafe => "the trait requires an `unsafe impl`",
            ImplNotUnsafe => "an `unsafe impl` of a safe trait",
            SelfOnlyInImpl => "`self` in the impl but not the trait",
            SelfOnlyInTrait => "`self` in the trait but not the impl",
            NotDynCompatible => "the trait is not dyn compatible",
            NotATrait => "expected a trait",
            NoSuchTrait => "cannot find this trait",
            ImplTraitPosition => "`impl Trait` is not allowed here",
            ArgumentOrder => "a generic argument of the wrong sort here",
            ConstraintHere => "associated item constraints are not allowed here",
            TraitAsType => "expected a type, found a trait",
            AmbiguousAssoc => "ambiguous associated type",
            NonPrimitiveCast => "non-primitive cast",
            InvalidCast => "an invalid cast",
            NoStructField => "the struct has no field of this name",
            NoVariantField => "the variant has no field of this name",
            MissingField => "missing field in initializer",
            UnusedParameter => "a parameter that is never used",
            ImportedTwice => "a name imported twice",
            ImportedAndDefined => "a name imported and defined",
            UndeclaredLabel => "use of an undeclared label",
            AnonymousHere => "an anonymous lifetime cannot be used here",
            ConstInTrait => "functions in traits cannot be `const`",
            VisibilityHere => "visibility qualifiers are not permitted here",
            NotInAllPatterns => "a variable not bound in all patterns",
            TwoImplsDefine => "duplicate definitions in inherent impls",
            ManyTraits => "only auto traits can be added to a trait object",
            AssocNotGiven => "an associated type of the trait object is not given",
            OuterGeneric => "a generic parameter of an outer item",
            OuterLocal => "a local of an outer function",
            LocalInConstant => "a local used in a constant",
            NoSuchStruct => "cannot find this struct",
            UnresolvedImport => "unresolved import",
            UnresolvedPrefix => "cannot find a module or type of the path",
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

            SelfHereNoType => "`Self` here has no type",
            SelfOfNothing => "`Self` of nothing",
            InferInSignature => "`_` in a signature",
            DynWithoutTrait => "`dyn` with no trait",
            FieldOfNotFound => "`field_of` of a field not found",
            LocalInType => "a local variable in a type",
            AssocPathSegments => "associated item path of more than one segment",
            AssocTypeWithoutSelf => "associated type named without its self type",
            AssocTypeNotInBounds => "associated type not found in the parameter's bounds",
            AssocTypeNotInTrait => "associated type not found in the trait",
            AssocTypeOfConcrete => "associated type of a concrete type",
            InherentAssocType => "associated type of an inherent impl's `Self`",
            BadQualifiedTrait => "bad trait in qualified path",
            BadTraitObject => "bad trait object",
            BoundNotTrait => "bound is not a trait",
            EmptyPathType => "empty path type",
            GenericParamNotFound => "generic parameter not found",
            MissingGenericArg => "missing generic argument",
            NoFieldRepresentingType => "no `FieldRepresentingType`",
            NotAType => "not a type",
            QualifiedPathSegments => "qualified path of more than one segment",
            QualifiedTraitNotFound => "trait in qualified path not found",
            MacroInType => "unexpanded macro in a type",
            ImplOfNonTrait => "impl of something that is not a trait",
            RecursiveTypeAlias => "type alias that refers to itself",
            TraitNotImplemented => "a trait bound is not satisfied",
            AwaitNotFuture => "`.await` on something that is not a future",
            TryNotTry => "`?` on something other than `Option` or `Result` (needs `Try`)",
            ArgumentsNotFound => "`Arguments` not found",
            SelfNoType => "`Self` has no type",
            SelfAsValue => "`Self` used as a value",
            BoxWithoutBox => "`box` without `Box`",
            DerefPatternNotDeref => "`deref!` of something that does not implement `Deref`",
            OffsetOfNotFound => "`offset_of` of a field not found",
            TypeAsValue => "a type used as a value",
            AssocItemNotValue => "associated item is not a value",
            AssocItemNotFound => "associated item not found",
            AssocItemOfNonType => "associated item of something that is not a type",
            AssocTypeNotFound => "associated type not found",
            BadQualifiedPath => "bad qualified path",
            CallNotFunction => "call of something that is not a function",
            ConstWithoutType => "constant without a type",
            DerefNotDeref => "dereference of something that does not implement `Deref`",
            FieldNotFound => "field not found",
            FieldOfUnknown => "field of a value whose type is not yet known",
            TypeLeftUnknown => "type annotations needed",
            GenericParamAsValue => "generic parameter used as a value",
            IndexOfUnknown => "indexing a value whose type is not yet known",
            IndexNotIndex => "indexing something that does not implement `Index`",
            NotIntoIterator => "iterating needs `IntoIterator`",
            LocalWithoutType => "local without a type",
            UnexpandedMacro => "macro call",
            MethodNotFound => "method not found",
            MismatchedTypes => "mismatched types",
            NoSuchPatternField => "no such field in pattern",
            NoSuchQualifiedItem => "no such item in the trait of a qualified path",
            NotAnExpression => "not an expression",
            BinaryOpNotImplemented => "operator on types that do not implement it",
            PathThroughAssocItem => "path through an associated item",
            PathNotValue => "path to something that is not a value",
            PatternOfOtherType => "pattern of another type",
            QualifiedPathNotValue => "qualified path to something that is not a value",
            RangeTypeNotFound => "range type not found",
            RefPatternNotRef => "reference pattern on a value that is not a reference",
            StructLiteralOfNonStruct => "struct literal of something that is not a struct or variant",
            StructAsValue => "struct used as a value",
            StructVariantAsValue => "struct variant used as a value",
            TupleRestOfUnknown => "tuple pattern with `..` on a value whose type is not yet known",
            UnaryOpNotImplemented => "unary operator on a type that does not implement it",
            UnknownOperator => "unknown operator",
            UnresolvedPath => "unresolved path",
            UnsupportedExpression => "unsupported expression",
            UnsupportedPattern => "unsupported pattern",
            VariantAsValue => "variant used as a value",
            WrongArgCount => "wrong number of arguments",
            UnresolvedTypePath(first) => return write!(f, "unresolved path in a type: {first}"),
            PathKindInType(what) => return write!(f, "a path to a {what} in a type"),
            SelfHereNoTypeAt { def, node } => return write!(f, "`Self` here has no type ({def} {node})"),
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

/// Counts of errors by kind, most common first (then by wording).
pub fn most_common(counts: impl IntoIterator<Item = (ErrorKind, usize)>) -> Vec<(ErrorKind, usize)> {
    let mut v: Vec<(ErrorKind, String, usize)> = counts.into_iter().map(|(k, n)| { let s = k.to_string(); (k, s, n) }).collect();
    v.sort_by(|a, b| b.2.cmp(&a.2).then(a.1.cmp(&b.1)));
    v.into_iter().map(|(k, _, n)| (k, n)).collect()
}
