//! rustc's error codes: written by `tools/error_codes.py` from
//! `rustc --explain` (rustc 1.99.1 (58cf8f9c3 2026-10-13)). Do not edit.

/// An error code that rustc explains.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum Code {
    /// (No longer emitted, rustc says.) This error suggests that the expression arm corresponding to the noted pattern will never be reached as for all possible values of the expression being matched, one of the preceding patterns will match.
    E0001,
    /// (No longer emitted, rustc says.) This error indicates that an empty match expression is invalid because the type it is matching on is non-empty (there exist values of this type).
    E0002,
    /// This error indicates that the compiler cannot guarantee a matching pattern for one or more possible inputs to a match expression.
    E0004,
    /// Patterns used to bind names must be irrefutable, that is, they must guarantee that a name will be extracted in all cases.
    E0005,
    /// (No longer emitted, rustc says.) This error indicates that the bindings in a match arm would require a value to be moved into more than one location, thus violating unique ownership.
    E0007,
    /// (No longer emitted, rustc says.) In a pattern, all values that don't implement the `Copy` trait have to be bound the same way.
    E0009,
    /// (No longer emitted, rustc says.) The value of statics and constants must be known at compile time, and they live for the entire lifetime of a program.
    E0010,
    /// (No longer emitted, rustc says.) Static and const variables can refer to other const variables.
    E0013,
    /// (No longer emitted, rustc says.) Constants can only be initialized by a constant value or, in a future version of Rust, a call to a const function.
    E0014,
    /// A non-`const` function was called in a `const` context.
    E0015,
    /// A pattern attempted to extract an incorrect number of fields from a variant.
    E0023,
    /// Each field of a struct can only be bound once in a pattern.
    E0025,
    /// A struct pattern attempted to extract a nonexistent field from a struct.
    E0026,
    /// A pattern for a struct fails to specify a sub-pattern for every one of the struct's fields.
    E0027,
    /// Something other than numbers and characters has been used for a range.
    E0029,
    /// When matching against a range, the compiler verifies that the range is non-empty.
    E0030,
    /// A trait type has been dereferenced.
    E0033,
    /// The compiler doesn't know what method to call because more than one method has the same prototype.
    E0034,
    /// For any given trait `Trait` there may be a related _type_ called the _trait object type_ which is typically written as `dyn Trait`.
    E0038,
    /// It is not allowed to manually call destructors in Rust.
    E0040,
    /// You cannot use type or const parameters on foreign items.
    E0044,
    /// Variadic parameters have been used on a non-C ABI function.
    E0045,
    /// Items are missing in a trait implementation.
    E0046,
    /// An attempted implementation of a trait method has the wrong number of type or const parameters.
    E0049,
    /// An attempted implementation of a trait method has the wrong number of function parameters.
    E0050,
    /// The parameters of any trait method must match between a trait implementation and the trait definition.
    E0053,
    /// It is not allowed to cast to a bool.
    E0054,
    /// During a method call, a value is automatically dereferenced as many times as needed to make the value's type match the method's receiver.
    E0055,
    /// An invalid number of arguments was given when calling a closure.
    E0057,
    /// The built-in function traits are generic over a tuple of the function arguments.
    E0059,
    /// External C functions are allowed to be variadic.
    E0060,
    /// An invalid number of arguments was passed when calling a function.
    E0061,
    /// A struct's or struct-like enum variant's field was specified more than once.
    E0062,
    /// A struct's or struct-like enum variant's field was not provided.
    E0063,
    /// An invalid left-hand side expression was used on an assignment operation.
    E0067,
    /// The compiler found a function whose body contains a `return;` statement but whose return type is not `()`.
    E0069,
    /// An assignment operator was used on a non-place expression.
    E0070,
    /// A structure-literal syntax was used to create an item that is not a structure or enum variant.
    E0071,
    /// A recursive type has infinite size because it doesn't have an indirection.
    E0072,
    /// (No longer emitted, rustc says.) You cannot define a struct (or enum) `Foo` that requires an instance of `Foo` in order to make a new `Foo` value.
    E0073,
    /// (No longer emitted, rustc says.) When using the `#[simd]` attribute on a tuple struct, the components of the tuple struct must all be of a concrete, nongeneric type so the compiler can reason about how to use SIMD with them.
    E0074,
    /// A `#[simd]` attribute was applied to an empty or multi-field struct.
    E0075,
    /// The type of the field in a tuple struct isn't an array when using the `#[simd]` attribute.
    E0076,
    /// A tuple struct's element isn't a machine type when using the `#[simd]` attribute.
    E0077,
    /// A constant value failed to get evaluated.
    E0080,
    /// A discriminant value is present more than once.
    E0081,
    /// An unsupported representation was attempted on a zero-variant enum.
    E0084,
    /// (No longer emitted, rustc says.) Too many type arguments were supplied for a function.
    E0087,
    /// (No longer emitted, rustc says.) You gave too many lifetime arguments.
    E0088,
    /// (No longer emitted, rustc says.) Too few type arguments were supplied for a function.
    E0089,
    /// (No longer emitted, rustc says.) You gave too few lifetime arguments.
    E0090,
    /// An unnecessary type parameter was given in a type alias.
    E0091,
    /// (No longer emitted, rustc says.) An undefined atomic operation function was declared.
    E0092,
    /// An unknown intrinsic function was declared.
    E0093,
    /// An invalid number of generic parameters was passed to an intrinsic function.
    E0094,
    /// This error indicates that a lifetime is missing from a type.
    E0106,
    /// An incorrect number of generic arguments was provided.
    E0107,
    /// You tried to provide a generic argument to a type which doesn't need it.
    E0109,
    /// (No longer emitted, rustc says.) You tried to provide a lifetime to a type which doesn't need it.
    E0110,
    /// An inherent implementation was defined for a type outside the current crate.
    E0116,
    /// Only traits defined in the current crate can be implemented for arbitrary types.
    E0117,
    /// An inherent implementation was defined for something which isn't a struct, enum, union, or trait object.
    E0118,
    /// There are conflicting trait implementations for the same type.
    E0119,
    /// `Drop` was implemented on a trait object or reference, which is not allowed; only structs, enums, and unions can implement Drop.
    E0120,
    /// The type placeholder `_` was used within a type on an item's signature.
    E0121,
    /// A struct was declared with two fields having the same name.
    E0124,
    /// A type parameter with default value is using forward declared identifier.
    E0128,
    /// A pattern was declared as an argument in a foreign function declaration.
    E0130,
    /// The `main` function was defined with generic parameters.
    E0131,
    /// (No longer emitted, rustc says.) A function with the `start` attribute was declared with type parameters.
    E0132,
    /// Unsafe code was used outside of an unsafe block.
    E0133,
    /// (No longer emitted, rustc says.) More than one `main` function was found.
    E0136,
    /// (No longer emitted, rustc says.) More than one function was declared with the `#[main]` attribute.
    E0137,
    /// (No longer emitted, rustc says.) More than one function was declared with the `#[start]` attribute.
    E0138,
    /// (No longer emitted, rustc says.) There are various restrictions on transmuting between types in Rust; for example types being transmuted must have the same size.
    E0139,
    /// A lang item was redefined.
    E0152,
    /// (No longer emitted, rustc says.) Imports (`use` statements) are not allowed after non-item statements, such as variable declarations and expression statements.
    E0154,
    /// A generic parameter or `static` has been referenced in a pattern.
    E0158,
    /// A value was moved whose size was not known at compile time.
    E0161,
    /// (No longer emitted, rustc says.) An `if let` pattern attempts to match the pattern, and enters the body if the match was successful.
    E0162,
    /// Something which is neither a tuple struct nor a tuple variant was used as a pattern.
    E0164,
    /// (No longer emitted, rustc says.) A `while let` pattern attempts to match the pattern, and enters the body if the match was successful.
    E0165,
    /// A pattern binding is using the same name as one of the variants of a type.
    E0170,
    /// The `+` type operator was used in an ambiguous context.
    E0178,
    /// Manual implementation of a `Fn*` trait.
    E0183,
    /// The `Copy` trait was implemented on a type with a `Drop` implementation.
    E0184,
    /// An associated function for a trait was defined to be static, but an implementation of the trait declared the same function to be a method (i.e., to take a `self` parameter).
    E0185,
    /// An associated function for a trait was defined to be a method (i.e., to take a `self` parameter), but an implementation of the trait declared the same function to be static.
    E0186,
    /// An associated type wasn't specified for a trait object.
    E0191,
    /// (No longer emitted, rustc says.) A negative impl was added on a trait implementation.
    E0192,
    /// (No longer emitted, rustc says.) `where` clauses must use generic type parameters.
    E0193,
    /// The lifetime parameters of the method do not match the trait declaration.
    E0195,
    /// An inherent implementation was marked unsafe.
    E0197,
    /// A negative implementation was marked as unsafe.
    E0198,
    /// A trait implementation was marked as unsafe while the trait is safe.
    E0199,
    /// An unsafe trait was implemented without an unsafe implementation.
    E0200,
    /// Two associated items (like methods, associated types, associated functions, etc.) were defined with the same identifier.
    E0201,
    /// Having duplicate relaxed default bounds is unsupported.
    E0203,
    /// The `Copy` trait was implemented on a type which contains a field that doesn't implement the `Copy` trait.
    E0204,
    /// (No longer emitted, rustc says.) An attempt to implement the `Copy` trait for an enum failed because one of the variants does not implement `Copy`.
    E0205,
    /// The `Copy` trait was implemented on a type which is neither a struct, an enum, nor a union.
    E0206,
    /// A type, const or lifetime parameter that is specified for `impl` is not constrained.
    E0207,
    /// (No longer emitted, rustc says.) 
    E0208,
    /// This error indicates a violation of one of Rust's orphan rules for trait implementations.
    E0210,
    /// (No longer emitted, rustc says.) You used a function or type which doesn't fit the requirements for where it was used.
    E0211,
    /// Cannot use the associated type of a trait with uninferred generic parameters.
    E0212,
    /// A generic type was described using parentheses rather than angle brackets.
    E0214,
    /// The associated type used was not defined in the trait.
    E0220,
    /// An attempt was made to retrieve an associated type, but the type was ambiguous.
    E0221,
    /// An attempt was made to constrain an associated type.
    E0222,
    /// An attempt was made to retrieve an associated type, but the type was ambiguous.
    E0223,
    /// A trait object was declared with no traits.
    E0224,
    /// Multiple types were used as bounds for a closure or trait object.
    E0225,
    /// More than one explicit lifetime bound was used on a trait object.
    E0226,
    /// This error indicates that the compiler is unable to determine whether there is exactly one unique region in the set of derived region bounds.
    E0227,
    /// The lifetime bound for this object type cannot be deduced from context and must be specified.
    E0228,
    /// An associated item constraint was written in an unexpected context.
    E0229,
    /// (No longer emitted, rustc says.) The `#[rustc_on_unimplemented]` attribute used to raise this error for various misuses of the attribute; these are now warnings.
    E0230,
    /// (No longer emitted, rustc says.) 
    E0231,
    /// (No longer emitted, rustc says.) The compiler used this error for invalid `rustc_on_unimplemented` filters.
    E0232,
    /// (No longer emitted, rustc says.) This error indicates that not enough type parameters were found in a type or trait.
    E0243,
    /// (No longer emitted, rustc says.) This error indicates that too many type parameters were found in a type or trait.
    E0244,
    /// (No longer emitted, rustc says.) Two items of the same name cannot be imported without rebinding one of the items under a new local name.
    E0251,
    /// Two items of the same name cannot be imported without rebinding one of the items under a new local name.
    E0252,
    /// (No longer emitted, rustc says.) Attempt was made to import an unimportable type.
    E0253,
    /// Attempt was made to import an item whereas an extern crate with this name has already been imported.
    E0254,
    /// You can't import a value whose name is the same as another value defined in the module.
    E0255,
    /// (No longer emitted, rustc says.) You can't import a type or module when the name of the item being imported is the same as another type or submodule defined in the module.
    E0256,
    /// The name chosen for an external crate conflicts with another external crate that has been imported into the current module.
    E0259,
    /// The name for an item declaration conflicts with an external crate's name.
    E0260,
    /// An undeclared lifetime was used.
    E0261,
    /// An invalid name was used for a lifetime parameter.
    E0262,
    /// (No longer emitted, rustc says.) A lifetime was declared more than once in the same scope.
    E0263,
    /// An unknown external lang item was used.
    E0264,
    /// A loop keyword (`break` or `continue`) was used inside a closure but outside of any loop.
    E0267,
    /// A loop keyword (`break` or `continue`) was used outside of a loop.
    E0268,
    /// A type mismatched an associated type of a trait.
    E0271,
    /// An evaluation of a trait requirement overflowed.
    E0275,
    /// A trait implementation has stricter requirements than the trait definition.
    E0276,
    /// You tried to use a type which doesn't implement some trait in a place which expected that trait.
    E0277,
    /// (No longer emitted, rustc says.) You tried to supply a type which doesn't implement some trait in a location which expected that trait.
    E0281,
    /// The compiler could not infer a type and asked for a type annotation.
    E0282,
    /// The compiler could not infer a type and asked for a type annotation.
    E0283,
    /// This error occurs when the compiler is unable to unambiguously infer the return type of a function or method which is generic on return type, such as the `collect` method for `Iterator`s.
    E0284,
    /// (No longer emitted, rustc says.) Patterns used to bind names must be irrefutable.
    E0297,
    /// (No longer emitted, rustc says.) Mutable borrows are not allowed in pattern guards, because matching cannot have side effects.
    E0301,
    /// (No longer emitted, rustc says.) Assignments are not allowed in pattern guards, because matching cannot have side effects.
    E0302,
    /// (No longer emitted, rustc says.) Sub-bindings, e.g.
    E0303,
    /// The `self` parameter in a method has an invalid "receiver type".
    E0307,
    /// Expected type did not match the received type.
    E0308,
    /// A parameter type is missing an explicit lifetime bound and may not live long enough.
    E0309,
    /// A parameter type is missing a lifetime constraint or has a lifetime that does not live long enough.
    E0310,
    /// This error occurs when there is an unsatisfied outlives bound involving an elided region and a generic type parameter or associated type.
    E0311,
    /// (No longer emitted, rustc says.) Reference's lifetime of borrowed content doesn't match the expected lifetime.
    E0312,
    /// A `where` clause contains a nested quantification over lifetimes.
    E0316,
    /// An `if` expression is missing an `else` block.
    E0317,
    /// Recursion limit reached while creating drop-check rules.
    E0320,
    /// A cross-crate opt-out trait was implemented on something which wasn't a struct or enum type.
    E0321,
    /// A built-in trait was implemented explicitly.
    E0322,
    /// An associated const was implemented when another trait item was expected.
    E0323,
    /// A method was implemented when another trait item was expected.
    E0324,
    /// An associated type was implemented when another trait item was expected.
    E0325,
    /// An implementation of a trait doesn't match the type constraint.
    E0326,
    /// The Unsize trait should not be implemented directly.
    E0328,
    /// (No longer emitted, rustc says.) An attempt was made to access an associated constant through either a generic type parameter or `Self`.
    E0329,
    /// Private items cannot be publicly re-exported.
    E0364,
    /// Private modules cannot be publicly re-exported.
    E0365,
    /// An attempt was made to implement `Drop` on a concrete specialization of a generic type.
    E0366,
    /// An attempt was made to implement `Drop` on a specialization of a generic type.
    E0367,
    /// A binary assignment operator like `+=` or `^=` was applied to a type that doesn't support it.
    E0368,
    /// A binary operation was attempted on a type which doesn't support it.
    E0369,
    /// The maximum value of an enum was reached, so it cannot be automatically set in the next enum value.
    E0370,
    /// A trait was implemented on another which already automatically implemented it.
    E0371,
    /// A captured variable in a closure may not live long enough.
    E0373,
    /// `CoerceUnsized` or `DispatchFromDyn` was implemented on a struct which does not contain a field that is being unsized.
    E0374,
    /// `CoerceUnsized` or `DispatchFromDyn` was implemented on a struct which contains more than one field that is being unsized.
    E0375,
    /// (No longer emitted, rustc says.) `CoerceUnsized` or `DispatchFromDyn` was implemented between two types that are not structs.
    E0376,
    /// `CoerceUnsized` or `DispatchFromDyn` may only be implemented between structs of the same type.
    E0377,
    /// The `DispatchFromDyn` trait was implemented on something which is not a pointer or a newtype wrapper around a pointer.
    E0378,
    /// A trait method was declared const.
    E0379,
    /// An auto trait was declared with a method or an associated item.
    E0380,
    /// It is not allowed to use or capture an uninitialized variable.
    E0381,
    /// A variable was used after its contents have been moved elsewhere.
    E0382,
    /// (No longer emitted, rustc says.) This error occurs when an attempt is made to partially reinitialize a structure that is currently uninitialized.
    E0383,
    /// An immutable variable was reassigned.
    E0384,
    /// (No longer emitted, rustc says.) This error occurs when an attempt is made to mutate the target of a mutable reference stored inside an immutable container.
    E0386,
    /// (No longer emitted, rustc says.) This error occurs when an attempt is made to mutate or mutably reference data that a closure has captured immutably.
    E0387,
    /// (No longer emitted, rustc says.) 
    E0388,
    /// (No longer emitted, rustc says.) An attempt was made to mutate data using a non-mutable reference.
    E0389,
    /// A method or constant was implemented on a primitive type.
    E0390,
    /// A type dependency cycle has been encountered.
    E0391,
    /// A type or lifetime parameter has been declared but is not actually used.
    E0392,
    /// A type parameter which references `Self` in its default value was not specified.
    E0393,
    /// (No longer emitted, rustc says.) In Rust 1.3, the default object lifetime bounds are expected to change, as described in [RFC 1156].
    E0398,
    /// (No longer emitted, rustc says.) You implemented a trait, overriding one or more of its associated types but did not reimplement its default methods.
    E0399,
    /// Inner items do not inherit the generic parameters from the items they are embedded in.
    E0401,
    /// Some type parameters have the same name.
    E0403,
    /// A type that is not a trait was used in a trait position, such as a bound or `impl`.
    E0404,
    /// The code refers to a trait that is not in scope.
    E0405,
    /// A definition of a method not in the implemented trait was given in a trait implementation.
    E0407,
    /// An "or" pattern was used where the variable bindings are not consistently bound across patterns.
    E0408,
    /// An "or" pattern was used where the variable bindings are not consistently bound across patterns.
    E0409,
    /// The `Self` keyword was used outside an impl, trait, or type definition.
    E0411,
    /// (No longer emitted, rustc says.) Erroneous code examples.
    E0412,
    /// More than one function parameter have the same name.
    E0415,
    /// An identifier is bound more than once in a pattern.
    E0416,
    /// An identifier that is neither defined nor a struct was used.
    E0422,
    /// An identifier was used like a function name or a value was expected and the identifier exists but it belongs to a different namespace.
    E0423,
    /// The `self` keyword was used inside of an associated function without a "`self` receiver" parameter.
    E0424,
    /// An unresolved name was used.
    E0425,
    /// An undeclared label was used.
    E0426,
    /// A type or module has been defined more than once.
    E0428,
    /// (No longer emitted, rustc says.) The `self` keyword cannot appear alone as the last segment in a `use` declaration.
    E0429,
    /// (No longer emitted, rustc says.) The `self` import appears more than once in the list.
    E0430,
    /// (No longer emitted, rustc says.) An invalid `self` import was made.
    E0431,
    /// An import was unresolved.
    E0432,
    /// An undeclared crate, module, or type was used.
    E0433,
    /// A variable used inside an inner function comes from a dynamic environment.
    E0434,
    /// A non-constant value was used in a constant expression.
    E0435,
    /// The functional record update syntax was used on something other than a struct.
    E0436,
    /// An associated type whose name does not match any of the associated types in the trait was used when implementing the trait.
    E0437,
    /// An associated constant whose name does not match any of the associated constants in the trait was used when implementing the trait.
    E0438,
    /// (No longer emitted, rustc says.) The length of the platform-intrinsic function `simd_shuffle` wasn't specified.
    E0439,
    /// (No longer emitted, rustc says.) A private trait was used on a public type parameter bound.
    E0445,
    /// A private type or trait was used in a public associated type signature.
    E0446,
    /// (No longer emitted, rustc says.) The `pub` keyword was used inside a function.
    E0447,
    /// (No longer emitted, rustc says.) The `pub` keyword was used inside a public enum.
    E0448,
    /// A visibility qualifier was used where one is not permitted.
    E0449,
    /// A struct constructor with private fields was invoked.
    E0451,
    /// An invalid lint attribute has been given.
    E0452,
    /// A lint check attribute was overruled by a `forbid` directive set as an attribute on an enclosing scope, or on the command line with the `-F` option.
    E0453,
    /// A link name was given with an empty name.
    E0454,
    /// Some linking kinds are target-specific and not supported on all platforms.
    E0455,
    /// (No longer emitted, rustc says.) Plugin `..` only found in rlib format, but must be available in dylib format.
    E0457,
    /// (No longer emitted, rustc says.) An unknown "kind" was specified for a link attribute.
    E0458,
    /// A link was used without a name parameter.
    E0459,
    /// Found possibly newer version of crate `..` which `..` depends on.
    E0460,
    /// Couldn't find crate `..` with expected target triple `..`.
    E0461,
    /// Found `staticlib` `..` instead of `rlib` or `dylib`.
    E0462,
    /// A crate was declared but cannot be found.
    E0463,
    /// The compiler found multiple library files with the requested crate name.
    E0464,
    /// (No longer emitted, rustc says.) Macro import declaration was malformed.
    E0466,
    /// A non-root module tried to import macros from another crate.
    E0468,
    /// A macro listed for import was not found.
    E0469,
    /// Inline assembly (`asm!`) is not supported on this target.
    E0472,
    /// The coerced type does not outlive the value being coerced to.
    E0476,
    /// (No longer emitted, rustc says.) The type does not fulfill the required lifetime.
    E0477,
    /// A lifetime bound was not satisfied.
    E0478,
    /// (No longer emitted, rustc says.) A lifetime of a returned value does not outlive the function call.
    E0482,
    /// A reference has a longer lifetime than the data it references.
    E0491,
    /// A borrow of a constant containing interior mutability was attempted.
    E0492,
    /// A value with a custom `Drop` implementation may be dropped during const-eval.
    E0493,
    /// (No longer emitted, rustc says.) A lifetime cannot be determined in the given situation.
    E0495,
    /// A lifetime name is shadowing another lifetime name.
    E0496,
    /// (No longer emitted, rustc says.) A stability attribute was used outside of the standard library.
    E0497,
    /// (No longer emitted, rustc says.) The `plugin` attribute was malformed.
    E0498,
    /// A variable was borrowed as mutable more than once.
    E0499,
    /// A borrowed variable was used by a closure.
    E0500,
    /// A mutable variable is used but it is already captured by a closure.
    E0501,
    /// A variable already borrowed with a certain mutability (either mutable or immutable) was borrowed again with a different mutability.
    E0502,
    /// A value was used after it was mutably borrowed.
    E0503,
    /// (No longer emitted, rustc says.) This error occurs when an attempt is made to move a borrowed variable into a closure.
    E0504,
    /// A value was moved out while it was still borrowed.
    E0505,
    /// An attempt was made to assign to a borrowed value.
    E0506,
    /// A borrowed value was moved out.
    E0507,
    /// A value was moved out of a non-copy fixed-size array.
    E0508,
    /// This error occurs when an attempt is made to move out of a value whose type implements the `Drop` trait.
    E0509,
    /// The matched value was assigned in a match guard.
    E0510,
    /// Invalid monomorphization of an intrinsic function was used.
    E0511,
    /// Transmute with two differently sized types was attempted.
    E0512,
    /// Dependency compiled with different version of `rustc`.
    E0514,
    /// A reference to a local variable was returned.
    E0515,
    /// (No longer emitted, rustc says.) The `typeof` keyword is currently reserved but unimplemented.
    E0516,
    /// (No longer emitted, rustc says.) This error code was replaced with the `attribute cannot be used on...` diagnostic that does not have an error code.
    E0517,
    /// (No longer emitted, rustc says.) An `#[inline(..)]` attribute was incorrectly placed on something other than a function or method.
    E0518,
    /// The current crate is indistinguishable from one of its dependencies, in terms of metadata.
    E0519,
    /// A non-default implementation was already made on this type so it cannot be specialized further.
    E0520,
    /// Borrowed data escapes outside of closure.
    E0521,
    /// The lang attribute was used in an invalid context.
    E0522,
    /// (No longer emitted, rustc says.) The compiler found multiple library files with the requested crate name.
    E0523,
    /// A variable which requires unique access is being used in more than one closure at the same time.
    E0524,
    /// A closure was used but didn't implement the expected trait.
    E0525,
    /// The number of elements in an array or slice pattern differed from the number of elements in the array being matched.
    E0527,
    /// An array or slice pattern required more elements than were present in the matched array.
    E0528,
    /// An array or slice pattern was matched against some other type.
    E0529,
    /// A binding shadowed something it shouldn't.
    E0530,
    /// An unknown tuple struct/variant has been used.
    E0531,
    /// Pattern arm did not match expected kind.
    E0532,
    /// An item which isn't a unit struct, a variant, nor a constant has been used as a match pattern.
    E0533,
    /// (No longer emitted, rustc says.) This is because it was too specific to the `inline` attribute.
    E0534,
    /// (No longer emitted, rustc says.) This is because it was too specific to the `inline` attribute.
    E0535,
    /// (No longer emitted, rustc says.) The `not` cfg-predicate was malformed.
    E0536,
    /// (No longer emitted, rustc says.) An unknown predicate was used inside the `cfg` attribute.
    E0537,
    /// Attribute contains same meta item more than once.
    E0538,
    /// An invalid meta-item was used inside an attribute.
    E0539,
    /// (No longer emitted, rustc says.) An unknown meta item was used.
    E0541,
    /// The `since` value is missing in a stability attribute.
    E0542,
    /// The `note` value is missing in a stability attribute.
    E0543,
    /// Multiple stability attributes were declared on the same item.
    E0544,
    /// The `issue` value is incorrect in a stability attribute.
    E0545,
    /// The `feature` value is missing in a stability attribute.
    E0546,
    /// The `issue` value is missing in a stability attribute.
    E0547,
    /// A `deprecated` attribute wasn't paired with a `stable`/`unstable` attribute with `#![feature(staged_api)]` enabled.
    E0549,
    /// (No longer emitted, rustc says.) More than one `deprecated` attribute has been put on an item.
    E0550,
    /// (No longer emitted, rustc says.) An invalid meta-item was used inside an attribute.
    E0551,
    /// (No longer emitted, rustc says.) This error code was replaced by `E0539`.
    E0552,
    /// Feature attributes are only allowed on the nightly release channel.
    E0554,
    /// (No longer emitted, rustc says.) The `feature` attribute was badly formed.
    E0556,
    /// A feature attribute named a feature that has been removed.
    E0557,
    /// An unknown field was specified into an enum's structure variant.
    E0559,
    /// An unknown field was specified into a structure.
    E0560,
    /// A non-ident or non-wildcard pattern has been used as a parameter of a function pointer type.
    E0561,
    /// `impl Trait` is only allowed as a function return and argument type.
    E0562,
    /// A literal was used in a built-in attribute that doesn't support literals.
    E0565,
    /// Conflicting representation hints have been used on a same item.
    E0566,
    /// Generics have been used on an auto trait.
    E0567,
    /// A super trait has been added to an auto trait.
    E0568,
    /// If an impl has a generic parameter with the `#[may_dangle]` attribute, then that impl must be declared as an `unsafe impl`.
    E0569,
    /// The requested ABI is unsupported by the current target.
    E0570,
    /// A `break` statement with an argument appeared in a non-`loop` loop.
    E0571,
    /// A return statement was found outside of a function body.
    E0572,
    /// Something other than a type has been used when one was expected.
    E0573,
    /// Something other than a struct, variant or union has been used when one was expected.
    E0574,
    /// Something other than a type or an associated type was given.
    E0575,
    /// An associated item wasn't found in the given type.
    E0576,
    /// Something other than a module was found in visibility scope.
    E0577,
    /// (No longer emitted, rustc says.) A module cannot be found and therefore, the visibility cannot be determined.
    E0578,
    /// A lower range wasn't less than the upper range.
    E0579,
    /// The `main` function was incorrectly declared.
    E0580,
    /// In a `fn` type, a lifetime appears only in the return type and not in the arguments types.
    E0581,
    /// A lifetime is only present in an associated-type binding, and not in the input types to the trait.
    E0582,
    /// A file wasn't found for an out-of-line module.
    E0583,
    /// A doc comment that is not attached to anything has been encountered.
    E0584,
    /// A documentation comment that doesn't document anything was found.
    E0585,
    /// An inclusive range was used with no end.
    E0586,
    /// A type has both `packed` and `align` representation hints.
    E0587,
    /// A type with `packed` representation hint has a field with `align` representation hint.
    E0588,
    /// The value of `N` that was specified for `repr(align(N))` was not a power of two, or was greater than 2^29.
    E0589,
    /// `break` or `continue` keywords were used in a condition of a `while` loop without a label.
    E0590,
    /// Per [RFC 401][rfc401], if you have a function declaration `foo`.
    E0591,
    /// This error occurs when you defined methods or associated functions with same name.
    E0592,
    /// You tried to supply an `Fn`-based type with an incorrect number of arguments than what was expected.
    E0593,
    /// A non-mutable value was assigned a value.
    E0594,
    /// (No longer emitted, rustc says.) Closures cannot mutate immutable captured variables.
    E0595,
    /// This error occurs because you tried to mutably borrow a non-mutable variable.
    E0596,
    /// This error occurs because a value was dropped while it was still borrowed.
    E0597,
    /// This error occurs when a method is used on a type which doesn't implement it.
    E0599,
    /// An unary operator was used on a type which doesn't implement it.
    E0600,
    /// No `main` function was found in a binary crate.
    E0601,
    /// An unknown or invalid lint was used on the command line.
    E0602,
    /// A private item was used outside its scope.
    E0603,
    /// A cast to `char` was attempted on a type other than `u8`.
    E0604,
    /// An invalid cast was attempted.
    E0605,
    /// An incompatible cast was attempted.
    E0606,
    /// A cast between a thin and a wide pointer was attempted.
    E0607,
    /// Attempted to index a value whose type doesn't implement the `std::ops::Index` trait.
    E0608,
    /// Attempted to access a nonexistent field in a struct.
    E0609,
    /// Attempted to access a field on a primitive type.
    E0610,
    /// Attempted to dereference a variable which cannot be dereferenced.
    E0614,
    /// Attempted to access a method like a field.
    E0615,
    /// Attempted to access a private field on a struct.
    E0616,
    /// Attempted to pass an invalid type of variable into a variadic function.
    E0617,
    /// Attempted to call something which isn't a function nor a method.
    E0618,
    /// (No longer emitted, rustc says.) The type-checker needed to know the type of an expression, but that type had not yet been inferred.
    E0619,
    /// A cast to an unsized type was attempted.
    E0620,
    /// This error code indicates a mismatch between the lifetimes appearing in the function signature (i.e., the parameter types and the return type) and the data-flow found in the function body.
    E0621,
    /// (No longer emitted, rustc says.) An intrinsic was declared without being a function.
    E0622,
    /// A lifetime didn't match what was expected.
    E0623,
    /// A private item was used outside of its scope.
    E0624,
    /// A compile-time const variable is referring to a thread-local static variable.
    E0625,
    /// This error occurs because a borrow in a movable coroutine persists across a yield point.
    E0626,
    /// A yield expression was used outside of the coroutine literal.
    E0627,
    /// More than one parameter was used for a coroutine.
    E0628,
    /// This error indicates a type mismatch in closure arguments.
    E0631,
    /// (No longer emitted, rustc says.) An explicit generic argument was provided when calling a function that uses `impl Trait` in argument position.
    E0632,
    /// (No longer emitted, rustc says.) The `unwind` attribute was malformed.
    E0633,
    /// A type has conflicting `packed` representation hints.
    E0634,
    /// The `#![feature]` attribute specified an unknown feature.
    E0635,
    /// (No longer emitted, rustc says.) The same feature is enabled multiple times with `#![feature]` attributes
    E0636,
    /// `'_` lifetime name or `&T` without an explicit lifetime name has been used in an illegal place.
    E0637,
    /// This error indicates that the struct, enum or enum variant must be matched non-exhaustively as it has been marked as `non_exhaustive`.
    E0638,
    /// This error indicates that the struct, enum or enum variant cannot be instantiated from outside of the defining crate as it has been marked as `non_exhaustive` and as such more fields/variants may be added in future that could cause adverse side effects for this code.
    E0639,
    /// (No longer emitted, rustc says.) 
    E0640,
    /// Attempted to cast to/from a pointer with an unknown kind.
    E0641,
    /// Trait methods currently cannot take patterns as arguments.
    E0642,
    /// This error indicates that there is a mismatch between generic parameters and impl Trait parameters in a trait declaration versus its impl.
    E0643,
    /// A closure or generator was constructed that references its own type.
    E0644,
    /// It is not possible to define `main` with a where clause.
    E0646,
    /// (No longer emitted, rustc says.) The `start` function was defined with a where clause.
    E0647,
    /// An `export_name` attribute contains null characters (`\0`).
    E0648,
    /// An `impl Trait` captured a higher-ranked lifetime, which is not supported.
    E0657,
    /// An unstable feature was used.
    E0658,
    /// An item usage is ambiguous.
    E0659,
    /// (No longer emitted, rustc says.) The argument to the `llvm_asm` macro is not well-formed.
    E0660,
    /// (No longer emitted, rustc says.) An invalid syntax was passed to the second argument of an `llvm_asm` macro line.
    E0661,
    /// (No longer emitted, rustc says.) An invalid input operand constraint was passed to the `llvm_asm` macro (third line).
    E0662,
    /// (No longer emitted, rustc says.) An invalid input operand constraint was passed to the `llvm_asm` macro (third line).
    E0663,
    /// (No longer emitted, rustc says.) A clobber was surrounded by braces in the `llvm_asm` macro.
    E0664,
    /// The `Default` trait was derived on an enum without specifying the default variant.
    E0665,
    /// `impl Trait` types cannot appear nested in the generic arguments of other `impl Trait` types.
    E0666,
    /// (No longer emitted, rustc says.) `impl Trait` is not allowed in path parameters.
    E0667,
    /// (No longer emitted, rustc says.) Malformed inline assembly rejected by LLVM.
    E0668,
    /// (No longer emitted, rustc says.) Cannot convert inline assembly operand to a single LLVM value.
    E0669,
    /// Rust 2015 does not permit the use of `async fn`.
    E0670,
    /// (No longer emitted, rustc says.) Const parameters cannot depend on type parameters.
    E0671,
    /// (No longer emitted, rustc says.) In-band lifetimes cannot be used in `fn`/`Fn` syntax.
    E0687,
    /// (No longer emitted, rustc says.) In-band lifetimes were mixed with explicit lifetime binders.
    E0688,
    /// A method was called on an ambiguous numeric type.
    E0689,
    /// A struct with the representation hint `repr(transparent)` had two or more fields that were not guaranteed to be zero-sized.
    E0690,
    /// (No longer emitted, rustc says.) A struct, enum, or union with the `repr(transparent)` representation hint contains a zero-sized field that requires non-trivial alignment.
    E0691,
    /// A `repr(transparent)` type was also annotated with other, incompatible representation hints.
    E0692,
    /// (No longer emitted, rustc says.) This error code was replaced by `E0539`.
    E0693,
    /// A `break` statement without a label appeared inside a labeled block.
    E0695,
    /// A function is using `continue` keyword incorrectly.
    E0696,
    /// A closure has been used as `static`.
    E0697,
    /// (No longer emitted, rustc says.) When using coroutines (or async) all type variables must be bound so a coroutine can be constructed.
    E0698,
    /// (No longer emitted, rustc says.) A method was called on a raw pointer whose inner type wasn't completely known.
    E0699,
    /// The `impl Trait` return type captures lifetime parameters that do not appear within the `impl Trait` itself.
    E0700,
    /// (No longer emitted, rustc says.) This error indicates that a `#[non_exhaustive]` attribute was incorrectly placed on something other than a struct or enum.
    E0701,
    /// Invalid ABI (Application Binary Interface) used in the code.
    E0703,
    /// An incorrect visibility restriction was specified.
    E0704,
    /// (No longer emitted, rustc says.) A `#![feature]` attribute was used for a feature that is stable in the current edition, but not in all editions.
    E0705,
    /// (No longer emitted, rustc says.) `async fn`s are not yet supported in traits in Rust.
    E0706,
    /// (No longer emitted, rustc says.) `async` non-`move` closures with parameters are currently not supported.
    E0708,
    /// An unknown tool name was found in a scoped lint.
    E0710,
    /// Feature declared with conflicting stability requirements.
    E0711,
    /// A borrow of a thread-local variable was made inside a function which outlived the lifetime of the function.
    E0712,
    /// This error occurs when an attempt is made to borrow state past the end of the lifetime of a type that implements the `Drop` trait.
    E0713,
    /// A `#[marker]` trait contained an associated item.
    E0714,
    /// An `impl` for a `#[marker]` trait tried to override an associated item.
    E0715,
    /// A temporary value is being dropped while a borrow is still in active use.
    E0716,
    /// 
    E0717,
    /// (No longer emitted, rustc says.) A `#[lang = ".."]` attribute was placed on the wrong item type.
    E0718,
    /// An associated item was specified more than once in a trait object.
    E0719,
    /// An `impl Trait` type expands to a recursive type.
    E0720,
    /// (No longer emitted, rustc says.) This is because it was too specific to the `optimize` attribute.
    E0722,
    /// (No longer emitted, rustc says.) `#[ffi_returns_twice]` was used on something other than a foreign function declaration.
    E0724,
    /// A feature attribute named a feature that was disallowed in the compiler command line flags.
    E0725,
    /// An argument lifetime was elided in an async function.
    E0726,
    /// A `yield` clause was used in an `async` context.
    E0727,
    /// [`await`] has been used outside [`async`] function or [`async`] block.
    E0728,
    /// (No longer emitted, rustc says.) Support for Non-Lexical Lifetimes (NLL) has been included in the Rust compiler since 1.31, and has been enabled on the 2015 edition since 1.36.
    E0729,
    /// An array without a fixed length was pattern-matched.
    E0730,
    /// An enum with the representation hint `repr(transparent)` had zero or more than one variants.
    E0731,
    /// An `enum` with a discriminant must specify a `#[repr(inttype)]`.
    E0732,
    /// An [`async`] function used recursion without boxing.
    E0733,
    /// (No longer emitted, rustc says.) This error code was replaced by the more generic E0658.
    E0734,
    /// Type parameter defaults cannot use `Self` on structs, enums, or unions.
    E0735,
    /// Functions marked with the `#[naked]` attribute are restricted in what other attributes they may be marked with.
    E0736,
    /// `#[track_caller]` requires functions to have the `"Rust"` ABI for implicitly receiving caller location.
    E0737,
    /// (No longer emitted, rustc says.) `#[track_caller]` must  be applied to a function
    E0739,
    /// A `union` was declared with fields with destructors.
    E0740,
    /// A non-structural-match type was used as the type of a const generic parameter.
    E0741,
    /// Visibility is restricted to a module which isn't an ancestor of the current item.
    E0742,
    /// The C-variadic type `...` has been nested inside another type.
    E0743,
    /// (No longer emitted, rustc says.) An unsupported expression was used inside a const context.
    E0744,
    /// The address of temporary value was taken.
    E0745,
    /// An unboxed trait object was used as a return value.
    E0746,
    /// Generic arguments were not provided in the same order as the corresponding generic parameters are declared.
    E0747,
    /// A raw string isn't correctly terminated because the trailing `#` count doesn't match its leading `#` count.
    E0748,
    /// An item was added on a negative impl.
    E0749,
    /// A negative impl was made default impl.
    E0750,
    /// There are both a positive and negative trait implementation for the same type.
    E0751,
    /// The entry point of the program was marked as `async`.
    E0752,
    /// An inner doc comment was used in an invalid context.
    E0753,
    /// A non-ASCII identifier was used in an invalid context.
    E0754,
    /// (No longer emitted, rustc says.) The `ffi_pure` attribute was used on a non-foreign function.
    E0755,
    /// (No longer emitted, rustc says.) The `ffi_const` attribute was used on something other than a foreign function declaration.
    E0756,
    /// A function was given both the `ffi_const` and `ffi_pure` attributes.
    E0757,
    /// A multi-line (doc-)comment is unterminated.
    E0758,
    /// (No longer emitted, rustc says.) Return type involving a trait did not require `'static` lifetime.
    E0759,
    /// (No longer emitted, rustc says.) `async fn`/`impl trait` return type cannot contain a projection or `Self` that references lifetimes from a parent scope.
    E0760,
    /// Multiple candidate files were found for an out-of-line module.
    E0761,
    /// A character literal wasn't ended with a quote.
    E0762,
    /// A byte constant wasn't correctly ended.
    E0763,
    /// A mutable reference was used in a constant.
    E0764,
    /// A double quote string (`"`) was not terminated.
    E0765,
    /// A double quote byte string (`b"`) was not terminated.
    E0766,
    /// An unreachable label was used.
    E0767,
    /// A number in a non-decimal base has no digits.
    E0768,
    /// A tuple struct or tuple variant was used in a pattern as if it were a struct or struct variant.
    E0769,
    /// The type of a const parameter references other generic parameters.
    E0770,
    /// (No longer emitted, rustc says.) A non-`'static` lifetime was used in a const generic.
    E0771,
    /// (No longer emitted, rustc says.) A trait object has some specific lifetime `'1`, but it was used in a way that requires it to have a `'static` lifetime.
    E0772,
    /// (No longer emitted, rustc says.) This was triggered when multiple macro definitions used the same `#[rustc_builtin_macro(..)]`.
    E0773,
    /// `derive` was applied on something which is not a struct, a union or an enum.
    E0774,
    /// (No longer emitted, rustc says.) `#[cmse_nonsecure_entry]` is only valid for targets with the TrustZone-M extension.
    E0775,
    /// (No longer emitted, rustc says.) `#[cmse_nonsecure_entry]` functions require a C ABI
    E0776,
    /// A literal value was used inside `#[derive]`.
    E0777,
    /// (No longer emitted, rustc says.) The `instruction_set` attribute was malformed.
    E0778,
    /// (No longer emitted, rustc says.) An unknown argument was given to the `instruction_set` attribute.
    E0779,
    /// Cannot use `doc(inline)` with anonymous imports
    E0780,
    /// The `cmse-nonsecure-call` ABI can only be used with function pointers.
    E0781,
    /// Trait objects must include the `dyn` keyword.
    E0782,
    /// The range pattern `...` is no longer allowed.
    E0783,
    /// A union expression does not have exactly one field.
    E0784,
    /// An inherent `impl` was written on a dyn auto trait.
    E0785,
    /// A metadata file was invalid.
    E0786,
    /// An unsupported naked function definition.
    E0787,
    /// (No longer emitted, rustc says.) A `#[coverage(off|on)]` attribute was found in a position where it is not allowed.
    E0788,
    /// The internal `rustc_allowed_through_unstable_modules` attribute must be used on an item with a `stable` attribute.
    E0789,
    /// You need to specify a specific implementation of the trait in order to call the method.
    E0790,
    /// Static variables with the `#[linkage]` attribute within external blocks must have one of the following types, which are equivalent to a nullable pointer in C.
    E0791,
    /// A type alias impl trait can only have its hidden type assigned when used fully generically (and within their defining scope).
    E0792,
    /// An unaligned reference to a field of a [packed] `struct` or `union` was created.
    E0793,
    /// A lifetime parameter of a function definition is called *late-bound* if it both.
    E0794,
    /// Invalid argument for the `offset_of!` macro.
    E0795,
    /// (No longer emitted, rustc says.) You have created a reference to a mutable static.
    E0796,
    /// Struct update syntax was used without a base expression.
    E0797,
    /// Functions marked as `cmse-nonsecure-call` place restrictions on their inputs and outputs.
    E0798,
    /// Something other than a type or const parameter has been used when one was expected.
    E0799,
    /// A type or const parameter of the given name is not in scope.
    E0800,
    /// The `self` parameter in a method has an invalid generic "receiver type".
    E0801,
    /// The target of `derive(CoercePointee)` macro has inadmissible specification for a meaningful use.
    E0802,
    /// A trait implementation returns a reference without an explicit lifetime linking it to `self`.
    E0803,
    /// An auto trait cannot be added to the bounds of a `dyn Trait` type via a pointer cast.
    E0804,
    /// An attribute was given an invalid number of arguments
    E0805,
    /// An externally implementable item is not compatible with its declaration.
    E0806,
}

impl Code {
    /// Every code, in order.
    pub const ALL: &[Code] = &[
        Code::E0001,
        Code::E0002,
        Code::E0004,
        Code::E0005,
        Code::E0007,
        Code::E0009,
        Code::E0010,
        Code::E0013,
        Code::E0014,
        Code::E0015,
        Code::E0023,
        Code::E0025,
        Code::E0026,
        Code::E0027,
        Code::E0029,
        Code::E0030,
        Code::E0033,
        Code::E0034,
        Code::E0038,
        Code::E0040,
        Code::E0044,
        Code::E0045,
        Code::E0046,
        Code::E0049,
        Code::E0050,
        Code::E0053,
        Code::E0054,
        Code::E0055,
        Code::E0057,
        Code::E0059,
        Code::E0060,
        Code::E0061,
        Code::E0062,
        Code::E0063,
        Code::E0067,
        Code::E0069,
        Code::E0070,
        Code::E0071,
        Code::E0072,
        Code::E0073,
        Code::E0074,
        Code::E0075,
        Code::E0076,
        Code::E0077,
        Code::E0080,
        Code::E0081,
        Code::E0084,
        Code::E0087,
        Code::E0088,
        Code::E0089,
        Code::E0090,
        Code::E0091,
        Code::E0092,
        Code::E0093,
        Code::E0094,
        Code::E0106,
        Code::E0107,
        Code::E0109,
        Code::E0110,
        Code::E0116,
        Code::E0117,
        Code::E0118,
        Code::E0119,
        Code::E0120,
        Code::E0121,
        Code::E0124,
        Code::E0128,
        Code::E0130,
        Code::E0131,
        Code::E0132,
        Code::E0133,
        Code::E0136,
        Code::E0137,
        Code::E0138,
        Code::E0139,
        Code::E0152,
        Code::E0154,
        Code::E0158,
        Code::E0161,
        Code::E0162,
        Code::E0164,
        Code::E0165,
        Code::E0170,
        Code::E0178,
        Code::E0183,
        Code::E0184,
        Code::E0185,
        Code::E0186,
        Code::E0191,
        Code::E0192,
        Code::E0193,
        Code::E0195,
        Code::E0197,
        Code::E0198,
        Code::E0199,
        Code::E0200,
        Code::E0201,
        Code::E0203,
        Code::E0204,
        Code::E0205,
        Code::E0206,
        Code::E0207,
        Code::E0208,
        Code::E0210,
        Code::E0211,
        Code::E0212,
        Code::E0214,
        Code::E0220,
        Code::E0221,
        Code::E0222,
        Code::E0223,
        Code::E0224,
        Code::E0225,
        Code::E0226,
        Code::E0227,
        Code::E0228,
        Code::E0229,
        Code::E0230,
        Code::E0231,
        Code::E0232,
        Code::E0243,
        Code::E0244,
        Code::E0251,
        Code::E0252,
        Code::E0253,
        Code::E0254,
        Code::E0255,
        Code::E0256,
        Code::E0259,
        Code::E0260,
        Code::E0261,
        Code::E0262,
        Code::E0263,
        Code::E0264,
        Code::E0267,
        Code::E0268,
        Code::E0271,
        Code::E0275,
        Code::E0276,
        Code::E0277,
        Code::E0281,
        Code::E0282,
        Code::E0283,
        Code::E0284,
        Code::E0297,
        Code::E0301,
        Code::E0302,
        Code::E0303,
        Code::E0307,
        Code::E0308,
        Code::E0309,
        Code::E0310,
        Code::E0311,
        Code::E0312,
        Code::E0316,
        Code::E0317,
        Code::E0320,
        Code::E0321,
        Code::E0322,
        Code::E0323,
        Code::E0324,
        Code::E0325,
        Code::E0326,
        Code::E0328,
        Code::E0329,
        Code::E0364,
        Code::E0365,
        Code::E0366,
        Code::E0367,
        Code::E0368,
        Code::E0369,
        Code::E0370,
        Code::E0371,
        Code::E0373,
        Code::E0374,
        Code::E0375,
        Code::E0376,
        Code::E0377,
        Code::E0378,
        Code::E0379,
        Code::E0380,
        Code::E0381,
        Code::E0382,
        Code::E0383,
        Code::E0384,
        Code::E0386,
        Code::E0387,
        Code::E0388,
        Code::E0389,
        Code::E0390,
        Code::E0391,
        Code::E0392,
        Code::E0393,
        Code::E0398,
        Code::E0399,
        Code::E0401,
        Code::E0403,
        Code::E0404,
        Code::E0405,
        Code::E0407,
        Code::E0408,
        Code::E0409,
        Code::E0411,
        Code::E0412,
        Code::E0415,
        Code::E0416,
        Code::E0422,
        Code::E0423,
        Code::E0424,
        Code::E0425,
        Code::E0426,
        Code::E0428,
        Code::E0429,
        Code::E0430,
        Code::E0431,
        Code::E0432,
        Code::E0433,
        Code::E0434,
        Code::E0435,
        Code::E0436,
        Code::E0437,
        Code::E0438,
        Code::E0439,
        Code::E0445,
        Code::E0446,
        Code::E0447,
        Code::E0448,
        Code::E0449,
        Code::E0451,
        Code::E0452,
        Code::E0453,
        Code::E0454,
        Code::E0455,
        Code::E0457,
        Code::E0458,
        Code::E0459,
        Code::E0460,
        Code::E0461,
        Code::E0462,
        Code::E0463,
        Code::E0464,
        Code::E0466,
        Code::E0468,
        Code::E0469,
        Code::E0472,
        Code::E0476,
        Code::E0477,
        Code::E0478,
        Code::E0482,
        Code::E0491,
        Code::E0492,
        Code::E0493,
        Code::E0495,
        Code::E0496,
        Code::E0497,
        Code::E0498,
        Code::E0499,
        Code::E0500,
        Code::E0501,
        Code::E0502,
        Code::E0503,
        Code::E0504,
        Code::E0505,
        Code::E0506,
        Code::E0507,
        Code::E0508,
        Code::E0509,
        Code::E0510,
        Code::E0511,
        Code::E0512,
        Code::E0514,
        Code::E0515,
        Code::E0516,
        Code::E0517,
        Code::E0518,
        Code::E0519,
        Code::E0520,
        Code::E0521,
        Code::E0522,
        Code::E0523,
        Code::E0524,
        Code::E0525,
        Code::E0527,
        Code::E0528,
        Code::E0529,
        Code::E0530,
        Code::E0531,
        Code::E0532,
        Code::E0533,
        Code::E0534,
        Code::E0535,
        Code::E0536,
        Code::E0537,
        Code::E0538,
        Code::E0539,
        Code::E0541,
        Code::E0542,
        Code::E0543,
        Code::E0544,
        Code::E0545,
        Code::E0546,
        Code::E0547,
        Code::E0549,
        Code::E0550,
        Code::E0551,
        Code::E0552,
        Code::E0554,
        Code::E0556,
        Code::E0557,
        Code::E0559,
        Code::E0560,
        Code::E0561,
        Code::E0562,
        Code::E0565,
        Code::E0566,
        Code::E0567,
        Code::E0568,
        Code::E0569,
        Code::E0570,
        Code::E0571,
        Code::E0572,
        Code::E0573,
        Code::E0574,
        Code::E0575,
        Code::E0576,
        Code::E0577,
        Code::E0578,
        Code::E0579,
        Code::E0580,
        Code::E0581,
        Code::E0582,
        Code::E0583,
        Code::E0584,
        Code::E0585,
        Code::E0586,
        Code::E0587,
        Code::E0588,
        Code::E0589,
        Code::E0590,
        Code::E0591,
        Code::E0592,
        Code::E0593,
        Code::E0594,
        Code::E0595,
        Code::E0596,
        Code::E0597,
        Code::E0599,
        Code::E0600,
        Code::E0601,
        Code::E0602,
        Code::E0603,
        Code::E0604,
        Code::E0605,
        Code::E0606,
        Code::E0607,
        Code::E0608,
        Code::E0609,
        Code::E0610,
        Code::E0614,
        Code::E0615,
        Code::E0616,
        Code::E0617,
        Code::E0618,
        Code::E0619,
        Code::E0620,
        Code::E0621,
        Code::E0622,
        Code::E0623,
        Code::E0624,
        Code::E0625,
        Code::E0626,
        Code::E0627,
        Code::E0628,
        Code::E0631,
        Code::E0632,
        Code::E0633,
        Code::E0634,
        Code::E0635,
        Code::E0636,
        Code::E0637,
        Code::E0638,
        Code::E0639,
        Code::E0640,
        Code::E0641,
        Code::E0642,
        Code::E0643,
        Code::E0644,
        Code::E0646,
        Code::E0647,
        Code::E0648,
        Code::E0657,
        Code::E0658,
        Code::E0659,
        Code::E0660,
        Code::E0661,
        Code::E0662,
        Code::E0663,
        Code::E0664,
        Code::E0665,
        Code::E0666,
        Code::E0667,
        Code::E0668,
        Code::E0669,
        Code::E0670,
        Code::E0671,
        Code::E0687,
        Code::E0688,
        Code::E0689,
        Code::E0690,
        Code::E0691,
        Code::E0692,
        Code::E0693,
        Code::E0695,
        Code::E0696,
        Code::E0697,
        Code::E0698,
        Code::E0699,
        Code::E0700,
        Code::E0701,
        Code::E0703,
        Code::E0704,
        Code::E0705,
        Code::E0706,
        Code::E0708,
        Code::E0710,
        Code::E0711,
        Code::E0712,
        Code::E0713,
        Code::E0714,
        Code::E0715,
        Code::E0716,
        Code::E0717,
        Code::E0718,
        Code::E0719,
        Code::E0720,
        Code::E0722,
        Code::E0724,
        Code::E0725,
        Code::E0726,
        Code::E0727,
        Code::E0728,
        Code::E0729,
        Code::E0730,
        Code::E0731,
        Code::E0732,
        Code::E0733,
        Code::E0734,
        Code::E0735,
        Code::E0736,
        Code::E0737,
        Code::E0739,
        Code::E0740,
        Code::E0741,
        Code::E0742,
        Code::E0743,
        Code::E0744,
        Code::E0745,
        Code::E0746,
        Code::E0747,
        Code::E0748,
        Code::E0749,
        Code::E0750,
        Code::E0751,
        Code::E0752,
        Code::E0753,
        Code::E0754,
        Code::E0755,
        Code::E0756,
        Code::E0757,
        Code::E0758,
        Code::E0759,
        Code::E0760,
        Code::E0761,
        Code::E0762,
        Code::E0763,
        Code::E0764,
        Code::E0765,
        Code::E0766,
        Code::E0767,
        Code::E0768,
        Code::E0769,
        Code::E0770,
        Code::E0771,
        Code::E0772,
        Code::E0773,
        Code::E0774,
        Code::E0775,
        Code::E0776,
        Code::E0777,
        Code::E0778,
        Code::E0779,
        Code::E0780,
        Code::E0781,
        Code::E0782,
        Code::E0783,
        Code::E0784,
        Code::E0785,
        Code::E0786,
        Code::E0787,
        Code::E0788,
        Code::E0789,
        Code::E0790,
        Code::E0791,
        Code::E0792,
        Code::E0793,
        Code::E0794,
        Code::E0795,
        Code::E0796,
        Code::E0797,
        Code::E0798,
        Code::E0799,
        Code::E0800,
        Code::E0801,
        Code::E0802,
        Code::E0803,
        Code::E0804,
        Code::E0805,
        Code::E0806,
    ];

    /// `"E0597"`.
    pub fn as_str(self) -> &'static str {
        match self {
            Code::E0001 => "E0001",
            Code::E0002 => "E0002",
            Code::E0004 => "E0004",
            Code::E0005 => "E0005",
            Code::E0007 => "E0007",
            Code::E0009 => "E0009",
            Code::E0010 => "E0010",
            Code::E0013 => "E0013",
            Code::E0014 => "E0014",
            Code::E0015 => "E0015",
            Code::E0023 => "E0023",
            Code::E0025 => "E0025",
            Code::E0026 => "E0026",
            Code::E0027 => "E0027",
            Code::E0029 => "E0029",
            Code::E0030 => "E0030",
            Code::E0033 => "E0033",
            Code::E0034 => "E0034",
            Code::E0038 => "E0038",
            Code::E0040 => "E0040",
            Code::E0044 => "E0044",
            Code::E0045 => "E0045",
            Code::E0046 => "E0046",
            Code::E0049 => "E0049",
            Code::E0050 => "E0050",
            Code::E0053 => "E0053",
            Code::E0054 => "E0054",
            Code::E0055 => "E0055",
            Code::E0057 => "E0057",
            Code::E0059 => "E0059",
            Code::E0060 => "E0060",
            Code::E0061 => "E0061",
            Code::E0062 => "E0062",
            Code::E0063 => "E0063",
            Code::E0067 => "E0067",
            Code::E0069 => "E0069",
            Code::E0070 => "E0070",
            Code::E0071 => "E0071",
            Code::E0072 => "E0072",
            Code::E0073 => "E0073",
            Code::E0074 => "E0074",
            Code::E0075 => "E0075",
            Code::E0076 => "E0076",
            Code::E0077 => "E0077",
            Code::E0080 => "E0080",
            Code::E0081 => "E0081",
            Code::E0084 => "E0084",
            Code::E0087 => "E0087",
            Code::E0088 => "E0088",
            Code::E0089 => "E0089",
            Code::E0090 => "E0090",
            Code::E0091 => "E0091",
            Code::E0092 => "E0092",
            Code::E0093 => "E0093",
            Code::E0094 => "E0094",
            Code::E0106 => "E0106",
            Code::E0107 => "E0107",
            Code::E0109 => "E0109",
            Code::E0110 => "E0110",
            Code::E0116 => "E0116",
            Code::E0117 => "E0117",
            Code::E0118 => "E0118",
            Code::E0119 => "E0119",
            Code::E0120 => "E0120",
            Code::E0121 => "E0121",
            Code::E0124 => "E0124",
            Code::E0128 => "E0128",
            Code::E0130 => "E0130",
            Code::E0131 => "E0131",
            Code::E0132 => "E0132",
            Code::E0133 => "E0133",
            Code::E0136 => "E0136",
            Code::E0137 => "E0137",
            Code::E0138 => "E0138",
            Code::E0139 => "E0139",
            Code::E0152 => "E0152",
            Code::E0154 => "E0154",
            Code::E0158 => "E0158",
            Code::E0161 => "E0161",
            Code::E0162 => "E0162",
            Code::E0164 => "E0164",
            Code::E0165 => "E0165",
            Code::E0170 => "E0170",
            Code::E0178 => "E0178",
            Code::E0183 => "E0183",
            Code::E0184 => "E0184",
            Code::E0185 => "E0185",
            Code::E0186 => "E0186",
            Code::E0191 => "E0191",
            Code::E0192 => "E0192",
            Code::E0193 => "E0193",
            Code::E0195 => "E0195",
            Code::E0197 => "E0197",
            Code::E0198 => "E0198",
            Code::E0199 => "E0199",
            Code::E0200 => "E0200",
            Code::E0201 => "E0201",
            Code::E0203 => "E0203",
            Code::E0204 => "E0204",
            Code::E0205 => "E0205",
            Code::E0206 => "E0206",
            Code::E0207 => "E0207",
            Code::E0208 => "E0208",
            Code::E0210 => "E0210",
            Code::E0211 => "E0211",
            Code::E0212 => "E0212",
            Code::E0214 => "E0214",
            Code::E0220 => "E0220",
            Code::E0221 => "E0221",
            Code::E0222 => "E0222",
            Code::E0223 => "E0223",
            Code::E0224 => "E0224",
            Code::E0225 => "E0225",
            Code::E0226 => "E0226",
            Code::E0227 => "E0227",
            Code::E0228 => "E0228",
            Code::E0229 => "E0229",
            Code::E0230 => "E0230",
            Code::E0231 => "E0231",
            Code::E0232 => "E0232",
            Code::E0243 => "E0243",
            Code::E0244 => "E0244",
            Code::E0251 => "E0251",
            Code::E0252 => "E0252",
            Code::E0253 => "E0253",
            Code::E0254 => "E0254",
            Code::E0255 => "E0255",
            Code::E0256 => "E0256",
            Code::E0259 => "E0259",
            Code::E0260 => "E0260",
            Code::E0261 => "E0261",
            Code::E0262 => "E0262",
            Code::E0263 => "E0263",
            Code::E0264 => "E0264",
            Code::E0267 => "E0267",
            Code::E0268 => "E0268",
            Code::E0271 => "E0271",
            Code::E0275 => "E0275",
            Code::E0276 => "E0276",
            Code::E0277 => "E0277",
            Code::E0281 => "E0281",
            Code::E0282 => "E0282",
            Code::E0283 => "E0283",
            Code::E0284 => "E0284",
            Code::E0297 => "E0297",
            Code::E0301 => "E0301",
            Code::E0302 => "E0302",
            Code::E0303 => "E0303",
            Code::E0307 => "E0307",
            Code::E0308 => "E0308",
            Code::E0309 => "E0309",
            Code::E0310 => "E0310",
            Code::E0311 => "E0311",
            Code::E0312 => "E0312",
            Code::E0316 => "E0316",
            Code::E0317 => "E0317",
            Code::E0320 => "E0320",
            Code::E0321 => "E0321",
            Code::E0322 => "E0322",
            Code::E0323 => "E0323",
            Code::E0324 => "E0324",
            Code::E0325 => "E0325",
            Code::E0326 => "E0326",
            Code::E0328 => "E0328",
            Code::E0329 => "E0329",
            Code::E0364 => "E0364",
            Code::E0365 => "E0365",
            Code::E0366 => "E0366",
            Code::E0367 => "E0367",
            Code::E0368 => "E0368",
            Code::E0369 => "E0369",
            Code::E0370 => "E0370",
            Code::E0371 => "E0371",
            Code::E0373 => "E0373",
            Code::E0374 => "E0374",
            Code::E0375 => "E0375",
            Code::E0376 => "E0376",
            Code::E0377 => "E0377",
            Code::E0378 => "E0378",
            Code::E0379 => "E0379",
            Code::E0380 => "E0380",
            Code::E0381 => "E0381",
            Code::E0382 => "E0382",
            Code::E0383 => "E0383",
            Code::E0384 => "E0384",
            Code::E0386 => "E0386",
            Code::E0387 => "E0387",
            Code::E0388 => "E0388",
            Code::E0389 => "E0389",
            Code::E0390 => "E0390",
            Code::E0391 => "E0391",
            Code::E0392 => "E0392",
            Code::E0393 => "E0393",
            Code::E0398 => "E0398",
            Code::E0399 => "E0399",
            Code::E0401 => "E0401",
            Code::E0403 => "E0403",
            Code::E0404 => "E0404",
            Code::E0405 => "E0405",
            Code::E0407 => "E0407",
            Code::E0408 => "E0408",
            Code::E0409 => "E0409",
            Code::E0411 => "E0411",
            Code::E0412 => "E0412",
            Code::E0415 => "E0415",
            Code::E0416 => "E0416",
            Code::E0422 => "E0422",
            Code::E0423 => "E0423",
            Code::E0424 => "E0424",
            Code::E0425 => "E0425",
            Code::E0426 => "E0426",
            Code::E0428 => "E0428",
            Code::E0429 => "E0429",
            Code::E0430 => "E0430",
            Code::E0431 => "E0431",
            Code::E0432 => "E0432",
            Code::E0433 => "E0433",
            Code::E0434 => "E0434",
            Code::E0435 => "E0435",
            Code::E0436 => "E0436",
            Code::E0437 => "E0437",
            Code::E0438 => "E0438",
            Code::E0439 => "E0439",
            Code::E0445 => "E0445",
            Code::E0446 => "E0446",
            Code::E0447 => "E0447",
            Code::E0448 => "E0448",
            Code::E0449 => "E0449",
            Code::E0451 => "E0451",
            Code::E0452 => "E0452",
            Code::E0453 => "E0453",
            Code::E0454 => "E0454",
            Code::E0455 => "E0455",
            Code::E0457 => "E0457",
            Code::E0458 => "E0458",
            Code::E0459 => "E0459",
            Code::E0460 => "E0460",
            Code::E0461 => "E0461",
            Code::E0462 => "E0462",
            Code::E0463 => "E0463",
            Code::E0464 => "E0464",
            Code::E0466 => "E0466",
            Code::E0468 => "E0468",
            Code::E0469 => "E0469",
            Code::E0472 => "E0472",
            Code::E0476 => "E0476",
            Code::E0477 => "E0477",
            Code::E0478 => "E0478",
            Code::E0482 => "E0482",
            Code::E0491 => "E0491",
            Code::E0492 => "E0492",
            Code::E0493 => "E0493",
            Code::E0495 => "E0495",
            Code::E0496 => "E0496",
            Code::E0497 => "E0497",
            Code::E0498 => "E0498",
            Code::E0499 => "E0499",
            Code::E0500 => "E0500",
            Code::E0501 => "E0501",
            Code::E0502 => "E0502",
            Code::E0503 => "E0503",
            Code::E0504 => "E0504",
            Code::E0505 => "E0505",
            Code::E0506 => "E0506",
            Code::E0507 => "E0507",
            Code::E0508 => "E0508",
            Code::E0509 => "E0509",
            Code::E0510 => "E0510",
            Code::E0511 => "E0511",
            Code::E0512 => "E0512",
            Code::E0514 => "E0514",
            Code::E0515 => "E0515",
            Code::E0516 => "E0516",
            Code::E0517 => "E0517",
            Code::E0518 => "E0518",
            Code::E0519 => "E0519",
            Code::E0520 => "E0520",
            Code::E0521 => "E0521",
            Code::E0522 => "E0522",
            Code::E0523 => "E0523",
            Code::E0524 => "E0524",
            Code::E0525 => "E0525",
            Code::E0527 => "E0527",
            Code::E0528 => "E0528",
            Code::E0529 => "E0529",
            Code::E0530 => "E0530",
            Code::E0531 => "E0531",
            Code::E0532 => "E0532",
            Code::E0533 => "E0533",
            Code::E0534 => "E0534",
            Code::E0535 => "E0535",
            Code::E0536 => "E0536",
            Code::E0537 => "E0537",
            Code::E0538 => "E0538",
            Code::E0539 => "E0539",
            Code::E0541 => "E0541",
            Code::E0542 => "E0542",
            Code::E0543 => "E0543",
            Code::E0544 => "E0544",
            Code::E0545 => "E0545",
            Code::E0546 => "E0546",
            Code::E0547 => "E0547",
            Code::E0549 => "E0549",
            Code::E0550 => "E0550",
            Code::E0551 => "E0551",
            Code::E0552 => "E0552",
            Code::E0554 => "E0554",
            Code::E0556 => "E0556",
            Code::E0557 => "E0557",
            Code::E0559 => "E0559",
            Code::E0560 => "E0560",
            Code::E0561 => "E0561",
            Code::E0562 => "E0562",
            Code::E0565 => "E0565",
            Code::E0566 => "E0566",
            Code::E0567 => "E0567",
            Code::E0568 => "E0568",
            Code::E0569 => "E0569",
            Code::E0570 => "E0570",
            Code::E0571 => "E0571",
            Code::E0572 => "E0572",
            Code::E0573 => "E0573",
            Code::E0574 => "E0574",
            Code::E0575 => "E0575",
            Code::E0576 => "E0576",
            Code::E0577 => "E0577",
            Code::E0578 => "E0578",
            Code::E0579 => "E0579",
            Code::E0580 => "E0580",
            Code::E0581 => "E0581",
            Code::E0582 => "E0582",
            Code::E0583 => "E0583",
            Code::E0584 => "E0584",
            Code::E0585 => "E0585",
            Code::E0586 => "E0586",
            Code::E0587 => "E0587",
            Code::E0588 => "E0588",
            Code::E0589 => "E0589",
            Code::E0590 => "E0590",
            Code::E0591 => "E0591",
            Code::E0592 => "E0592",
            Code::E0593 => "E0593",
            Code::E0594 => "E0594",
            Code::E0595 => "E0595",
            Code::E0596 => "E0596",
            Code::E0597 => "E0597",
            Code::E0599 => "E0599",
            Code::E0600 => "E0600",
            Code::E0601 => "E0601",
            Code::E0602 => "E0602",
            Code::E0603 => "E0603",
            Code::E0604 => "E0604",
            Code::E0605 => "E0605",
            Code::E0606 => "E0606",
            Code::E0607 => "E0607",
            Code::E0608 => "E0608",
            Code::E0609 => "E0609",
            Code::E0610 => "E0610",
            Code::E0614 => "E0614",
            Code::E0615 => "E0615",
            Code::E0616 => "E0616",
            Code::E0617 => "E0617",
            Code::E0618 => "E0618",
            Code::E0619 => "E0619",
            Code::E0620 => "E0620",
            Code::E0621 => "E0621",
            Code::E0622 => "E0622",
            Code::E0623 => "E0623",
            Code::E0624 => "E0624",
            Code::E0625 => "E0625",
            Code::E0626 => "E0626",
            Code::E0627 => "E0627",
            Code::E0628 => "E0628",
            Code::E0631 => "E0631",
            Code::E0632 => "E0632",
            Code::E0633 => "E0633",
            Code::E0634 => "E0634",
            Code::E0635 => "E0635",
            Code::E0636 => "E0636",
            Code::E0637 => "E0637",
            Code::E0638 => "E0638",
            Code::E0639 => "E0639",
            Code::E0640 => "E0640",
            Code::E0641 => "E0641",
            Code::E0642 => "E0642",
            Code::E0643 => "E0643",
            Code::E0644 => "E0644",
            Code::E0646 => "E0646",
            Code::E0647 => "E0647",
            Code::E0648 => "E0648",
            Code::E0657 => "E0657",
            Code::E0658 => "E0658",
            Code::E0659 => "E0659",
            Code::E0660 => "E0660",
            Code::E0661 => "E0661",
            Code::E0662 => "E0662",
            Code::E0663 => "E0663",
            Code::E0664 => "E0664",
            Code::E0665 => "E0665",
            Code::E0666 => "E0666",
            Code::E0667 => "E0667",
            Code::E0668 => "E0668",
            Code::E0669 => "E0669",
            Code::E0670 => "E0670",
            Code::E0671 => "E0671",
            Code::E0687 => "E0687",
            Code::E0688 => "E0688",
            Code::E0689 => "E0689",
            Code::E0690 => "E0690",
            Code::E0691 => "E0691",
            Code::E0692 => "E0692",
            Code::E0693 => "E0693",
            Code::E0695 => "E0695",
            Code::E0696 => "E0696",
            Code::E0697 => "E0697",
            Code::E0698 => "E0698",
            Code::E0699 => "E0699",
            Code::E0700 => "E0700",
            Code::E0701 => "E0701",
            Code::E0703 => "E0703",
            Code::E0704 => "E0704",
            Code::E0705 => "E0705",
            Code::E0706 => "E0706",
            Code::E0708 => "E0708",
            Code::E0710 => "E0710",
            Code::E0711 => "E0711",
            Code::E0712 => "E0712",
            Code::E0713 => "E0713",
            Code::E0714 => "E0714",
            Code::E0715 => "E0715",
            Code::E0716 => "E0716",
            Code::E0717 => "E0717",
            Code::E0718 => "E0718",
            Code::E0719 => "E0719",
            Code::E0720 => "E0720",
            Code::E0722 => "E0722",
            Code::E0724 => "E0724",
            Code::E0725 => "E0725",
            Code::E0726 => "E0726",
            Code::E0727 => "E0727",
            Code::E0728 => "E0728",
            Code::E0729 => "E0729",
            Code::E0730 => "E0730",
            Code::E0731 => "E0731",
            Code::E0732 => "E0732",
            Code::E0733 => "E0733",
            Code::E0734 => "E0734",
            Code::E0735 => "E0735",
            Code::E0736 => "E0736",
            Code::E0737 => "E0737",
            Code::E0739 => "E0739",
            Code::E0740 => "E0740",
            Code::E0741 => "E0741",
            Code::E0742 => "E0742",
            Code::E0743 => "E0743",
            Code::E0744 => "E0744",
            Code::E0745 => "E0745",
            Code::E0746 => "E0746",
            Code::E0747 => "E0747",
            Code::E0748 => "E0748",
            Code::E0749 => "E0749",
            Code::E0750 => "E0750",
            Code::E0751 => "E0751",
            Code::E0752 => "E0752",
            Code::E0753 => "E0753",
            Code::E0754 => "E0754",
            Code::E0755 => "E0755",
            Code::E0756 => "E0756",
            Code::E0757 => "E0757",
            Code::E0758 => "E0758",
            Code::E0759 => "E0759",
            Code::E0760 => "E0760",
            Code::E0761 => "E0761",
            Code::E0762 => "E0762",
            Code::E0763 => "E0763",
            Code::E0764 => "E0764",
            Code::E0765 => "E0765",
            Code::E0766 => "E0766",
            Code::E0767 => "E0767",
            Code::E0768 => "E0768",
            Code::E0769 => "E0769",
            Code::E0770 => "E0770",
            Code::E0771 => "E0771",
            Code::E0772 => "E0772",
            Code::E0773 => "E0773",
            Code::E0774 => "E0774",
            Code::E0775 => "E0775",
            Code::E0776 => "E0776",
            Code::E0777 => "E0777",
            Code::E0778 => "E0778",
            Code::E0779 => "E0779",
            Code::E0780 => "E0780",
            Code::E0781 => "E0781",
            Code::E0782 => "E0782",
            Code::E0783 => "E0783",
            Code::E0784 => "E0784",
            Code::E0785 => "E0785",
            Code::E0786 => "E0786",
            Code::E0787 => "E0787",
            Code::E0788 => "E0788",
            Code::E0789 => "E0789",
            Code::E0790 => "E0790",
            Code::E0791 => "E0791",
            Code::E0792 => "E0792",
            Code::E0793 => "E0793",
            Code::E0794 => "E0794",
            Code::E0795 => "E0795",
            Code::E0796 => "E0796",
            Code::E0797 => "E0797",
            Code::E0798 => "E0798",
            Code::E0799 => "E0799",
            Code::E0800 => "E0800",
            Code::E0801 => "E0801",
            Code::E0802 => "E0802",
            Code::E0803 => "E0803",
            Code::E0804 => "E0804",
            Code::E0805 => "E0805",
            Code::E0806 => "E0806",
        }
    }
}
