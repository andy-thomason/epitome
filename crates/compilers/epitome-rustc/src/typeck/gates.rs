//! Unstable things used without their `#![feature]` (E0658): library items
//! marked `#[unstable]`, attributes, and syntax.

use super::TypeckResults;
use crate::ast::{Ast, Kind, NodeId};
use crate::lexer::Token;
use crate::parse::{Fragment, parse_fragment};
use crate::borrowck::Diagnostic;
use crate::error::ErrorKind;
use crate::hash::{FastMap, FastSet};
use crate::resolve::{DefId, DefKind, Ns, Res, Resolver};
use crate::session::{ParsedCrate, Session, attributes};
use crate::ty::{Mutbl, TyCtxt, TyKind};

/// Attributes only a feature allows.
const ATTRIBUTES: &[(&str, &str)] = &[
    ("register_lint_tool", "register_tool"),
    ("custom_mir", "custom_mir"),
    ("instrument_fn", "instrument_fn"),
    ("needs_allocator", "allocator_internals"),
    ("patchable_function_entry", "patchable_function_entry"),
    ("must_not_suspend", "must_not_suspend"),
    ("reexport_test_harness_main", "custom_test_frameworks"),
    ("move_size_limit", "large_assignments"),
    ("pattern_complexity_limit", "rustc_attrs"),
    ("register_attribute_tool", "register_tool"),
    ("may_dangle", "dropck_eyepatch"),
    ("stable", "staged_api"),
    ("unstable", "staged_api"),
    ("lang", "lang_items"),
    ("linkage", "linkage"),
    ("thread_local", "thread_local"),
    ("fundamental", "fundamental"),
    ("no_core", "no_core"),
    ("optimize", "optimize_attribute"),
    ("ffi_const", "ffi_const"),
    ("ffi_pure", "ffi_pure"),
    ("register_tool", "register_tool"),
    ("marker", "marker_trait_attr"),
    ("coroutine", "coroutines"),
    ("sanitize", "sanitize"),
    ("cfi_encoding", "cfi_encoding"),
    ("allow_internal_unstable", "allow_internal_unstable"),
    ("allow_internal_unsafe", "allow_internal_unsafe"),
    ("prelude_import", "prelude_import"),
    ("compiler_builtins", "compiler_builtins"),
    ("panic_runtime", "panic_runtime"),
    ("needs_panic_runtime", "needs_panic_runtime"),
    ("profiler_runtime", "profiler_runtime"),
    ("test_runner", "custom_test_frameworks"),
    ("test_case", "custom_test_frameworks"),
    ("loop_match", "loop_match"),
    ("const_continue", "loop_match"),
    ("pin_v2", "pin_ergonomics"),
    ("default_lib_allocator", "allocator_internals"),
    ("export_stable", "export_stable"),
    ("bench", "test"),
    ("alloc_error_handler", "alloc_error_handler"),
    ("eii", "extern_item_impls"),
    ("cfg_accessible", "cfg_accessible"),
];

const ABIS: &[(&str, &str)] = &[
    ("llvm-intrinsic", "link_llvm_intrinsics"),
    ("avr-non-blocking-interrupt", "abi_avr_interrupt"),
    ("riscv-interrupt-m", "abi_riscv_interrupt"),
    ("riscv-interrupt-s", "abi_riscv_interrupt"),
    ("Swift", "abi_swift"),
    ("rust-preserve-none", "rust_preserve_none_cc"),
    ("tail", "rust_tail_cc"),
    ("rust-cold", "rust_cold_cc"),
    ("vectorcall", "abi_vectorcall"),
    ("rust-call", "unboxed_closures"),
    ("gpu-kernel", "abi_gpu_kernel"),
    ("x86-interrupt", "abi_x86_interrupt"),
    ("ptx-kernel", "abi_ptx"),
    ("msp430-interrupt", "abi_msp430_interrupt"),
    ("avr-interrupt", "abi_avr_interrupt"),
    ("unadjusted", "abi_unadjusted"),
    ("custom", "abi_custom"),
];

/// `cfg` names only a feature allows.
const CFGS: &[(&str, &str)] = &[
    ("overflow_checks", "cfg_overflow_checks"),
    ("target_object_format", "cfg_target_object_format"),
    ("ub_checks", "cfg_ub_checks"),
    ("fmt_debug", "fmt_debug"),
    ("contract_checks", "cfg_contract_checks"),
    ("relocation_model", "cfg_relocation_model"),
    ("sanitize", "cfg_sanitize"),
    ("sanitizer_cfi_generalize_pointers", "cfg_sanitizer_cfi"),
    ("sanitizer_cfi_normalize_integers", "cfg_sanitizer_cfi"),
    ("target", "cfg_target_compact"),
    ("target_has_atomic_load_store", "cfg_target_has_atomic"),
    ("target_has_reliable_f16", "cfg_target_has_reliable_f16_f128"),
    ("target_has_reliable_f16_math", "cfg_target_has_reliable_f16_f128"),
    ("target_has_reliable_f128", "cfg_target_has_reliable_f16_f128"),
    ("target_has_reliable_f128_math", "cfg_target_has_reliable_f16_f128"),
    ("target_has_threads", "cfg_target_has_threads"),
    ("target_thread_local", "cfg_target_thread_local"),
    ("version", "cfg_version"),
];

const TARGET_FEATURES: &[(&str, &str)] = &[
    ("amx-tile", "x86_amx_intrinsics"),
    ("bool", "xtensa_target_feature"),
    ("apxf", "apx_target_feature"),
    ("avx10.1", "avx10_target_feature"),
    ("avx10.2", "avx10_target_feature"),
    ("clflushopt", "clflushopt_target_feature"),
    ("fma4", "fma4_target_feature"),
    ("movrs", "movrs_target_feature"),
    ("x87", "x87_target_feature"),
    ("xop", "xop_target_feature"),
];

const DOC: &[(&str, &str)] = &[("keyword", "rustdoc_internals"), ("attribute", "rustdoc_internals"), ("search_unbox", "rustdoc_internals"), ("fake_variadic", "rustdoc_internals"), ("cfg", "doc_cfg"), ("auto_cfg", "doc_cfg"), ("masked", "doc_masked"), ("notable_trait", "doc_notable_trait")];

fn words<'s>(ast: &Ast<'s>, n: NodeId) -> impl Iterator<Item = &'s str> {
    ast.tokens_of(n).iter().map(|t| t.0)
}

fn keyword(ast: &Ast, n: NodeId, word: &str) -> bool {
    ast.children(n).iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == word)
}

/// The features node `n` needs by its form alone. These are asked of the
/// tree as written, so that what `cfg` takes away is checked too, as rustc
/// does. `constant`: inside the value of a `const` or `static`.
fn syntax(ast: &Ast, n: NodeId, parent: Kind, constant: bool, need: &mut Vec<&'static str>) {
    let kind = ast.kind(n);
    let kids = ast.children(n);
    let has = |k: Kind| ast.child(n, k).is_some();
    let attribute = |name: &str| kids.iter().any(|&c| ast.kind(c) == Kind::Attribute && ast.text(c).contains(name));
    let mut want = |f: &'static str| need.push(f);
    match kind {
        Kind::Attribute | Kind::InnerAttribute => {
            let Some(path) = ast.child(n, Kind::Path) else { return };
            let name = ast.text(path);
            let any = |w: &str| words(ast, n).any(|x| x == w);
            match name.as_str() {
                "track_caller" if parent != Kind::Fn => want("closure_track_caller"),
                "used" if any("linker") || any("compiler") => want("used_with_arg"),
                "allow_internal_unstable" => want("allow_internal_unstable"),
                "allow_internal_unsafe" => want("allow_internal_unsafe"),
                "doc" => {
                    let inside = words(ast, n).skip_while(|&w| w != "(").nth(1);
                    // (An outer `rust_logo` is only warned of.)
                    if inside == Some("rust_logo") && kind == Kind::InnerAttribute {
                        want("rustdoc_internals");
                    }
                    if let Some(&(_, f)) = inside.and_then(|w| DOC.iter().find(|x| x.0 == w && x.0 != "cfg")) {
                        want(f);
                    }
                }
                "derive" => {
                    if any("CoercePointee") {
                        want("derive_coerce_pointee");
                    }
                    if any("From") {
                        want("derive_from");
                    }
                    if any("Reborrow") || any("CoerceShared") {
                        want("reborrow");
                    }
                }
                "rustc_align" => want("fn_align"),
                "rustc_align_static" => want("static_align"),
                n if n.starts_with("rustc_") && !matches!(n, "rustc_on_unimplemented" | "rustc_splat") && parent != Kind::Mod => want("rustc_attrs"),
                _ if name.contains("contracts::") => want("contracts"),
                _ => {}
            }
        }
        Kind::MacroCall if matches!(ast.child(n, Kind::Path).map(|p| ast.text(p)).as_deref(), Some("asm" | "global_asm" | "naked_asm" | "std::arch::asm" | "core::arch::asm")) => {
            let all: Vec<&str> = words(ast, n).collect();
            if all.contains(&"may_unwind") {
                want("asm_unwind");
            }
            // `label` with an output: `out(reg) x, label { .. }`.
            if all.windows(2).any(|w| w[0] == "label" && w[1] == "{") && all.iter().any(|&w| matches!(w, "out" | "lateout" | "inout" | "inlateout")) {
                want("asm_goto_with_outputs");
            }
            // `const &0`: a pointer.
            if all.windows(2).any(|w| w[0] == "const" && w[1] == "&") {
                want("asm_const_ptr");
            }
        }
        Kind::MacroCall => match ast.child(n, Kind::Path).map(|p| ast.text(p)).as_deref() {
            Some("format_args_nl") => want("format_args_nl"),
            Some("log_syntax") => want("log_syntax"),
            Some("type_ascribe") => want("type_ascription"),
            _ => {}
        },
        Kind::Block if keyword(ast, n, "bikeshed") => want("try_blocks_heterogeneous"),
        Kind::Block if keyword(ast, n, "try") => want("try_blocks"),
        Kind::IdentPat if keyword(ast, n, "ref") && words(ast, n).next() == Some("mut") => want("mut_ref"),
        Kind::LetStmt if keyword(ast, n, "super") => want("super_let"),
        Kind::Closure if keyword(ast, n, "static") => want("coroutines"),
        Kind::MoveExpr => want("move_expr"),
        Kind::UseExpr => want("ergonomic_clones"),
        Kind::Match if words(ast, n).next() != Some("match") => want("postfix_match"),
        Kind::Const if !has(Kind::Name) && has(Kind::ConstBlock) => want("const_block_items"),
        // `Inner<const { 1 }>`, `const N: usize = const { 1 }` on a parameter: an unbraced const block as an argument.
        Kind::ConstBlock if matches!(parent, Kind::GenericArgs | Kind::ConstParam) => want("min_generic_const_args"),
        Kind::Fn if keyword(ast, n, "contract_requires") || keyword(ast, n, "contract_ensures") => want("contracts_internals"),
        Kind::Fn if keyword(ast, n, "final") => want("final_associated_functions"),
        Kind::Const if keyword(ast, n, "type") => want("min_generic_const_args"),
        Kind::ImplRestriction => want("impl_restriction"),
        Kind::FnSugar if kids.iter().any(|&c| ast.kind(c) == Kind::Op && ast.text(c) == ":") => want("named_fn_trait_parameters"),
        Kind::FieldDef => {
                if keyword(ast, n, "unsafe") {
                    want("unsafe_fields");
                }
                let all: Vec<&str> = words(ast, n).take_while(|&w| w != ":").collect();
                if all.windows(2).any(|w| w == ["mut", "("]) {
                    want("mut_restriction");
                }
            }
        Kind::TraitBound if keyword(ast, n, "async") => want("async_trait_bounds"),
        Kind::RefType | Kind::RefPat if keyword(ast, n, "pin") => want("pin_ergonomics"),
        Kind::For if keyword(ast, n, "await") => want("async_for_loop"),
        Kind::AssocConstraint if kids.iter().any(|&c| ast.kind(c) == Kind::FnSugar && ast.children(c).iter().any(|&o| ast.kind(o) == Kind::Op && ast.text(o) == "..")) => {
                want("return_type_notation")
            }
        Kind::Path if matches!(parent, Kind::StructPat | Kind::TupleStructPat | Kind::StructExpr) && has(Kind::QSelf) => want("more_qualified_paths"),
            // `[a @ 3.., ..]`
        Kind::RangePat
                if matches!(parent, Kind::SlicePat | Kind::IdentPat)
                    && kids.last().is_some_and(|&c| ast.kind(c) == Kind::Op)
                    && kids.len() == 2 =>
            {
                want("half_open_range_patterns_in_slices")
            }
        Kind::Builtin if words(ast, n).next() == Some("builtin") => want("builtin_syntax"),
        Kind::Union if attribute("transparent") => want("transparent_unions"),
        Kind::Block | Kind::Fn | Kind::Closure if keyword(ast, n, "gen") => want("gen_blocks"),
        Kind::Block if constant && keyword(ast, n, "async") => want("const_async_blocks"),
        Kind::Closure if keyword(ast, n, "use") => want("ergonomic_clones"),
        Kind::Yeet => want("yeet_expr"),
        Kind::UnsafeBinderType => want("unsafe_binders"),
        Kind::WherePredicate if has(Kind::Attribute) => want("where_clause_attrs"),
        Kind::Const if has(Kind::Generics) || has(Kind::WhereClause) => want("generic_const_items"),
        Kind::Trait | Kind::Impl if keyword(ast, n, "const") => want("const_trait_impl"),
        Kind::TraitBound if keyword(ast, n, "const") || words(ast, n).take(2).eq(["[", "const"]) => want("const_trait_impl"),
        Kind::MacroDef if !has(Kind::Attribute) => want("decl_macro"),
        Kind::TupleField => {
            // (Before the type: `*mut ()` is not one.)
            if words(ast, n).skip_while(|&w| w == "pub").take(2).eq(["mut", "("]) {
                want("mut_restriction");
            }
        }
        // A raw pointer for `self`.
        Kind::SelfParam | Kind::Param
            if words(ast, n).take(3).collect::<Vec<_>>().starts_with(&["self", ":", "*"]) =>
        {
            want("arbitrary_self_types_pointers")
        }
        // `self: Ptr<Self>`: a receiver that is not `Self` behind `&`, `Box`, `Rc`, `Arc` or `Pin`.
        Kind::SelfParam | Kind::Param if words(ast, n).take(2).eq(["self", ":"]) => {
            let all: Vec<&str> = words(ast, n).skip(2).collect();
            let mut i = 0;
            let mut ours = true;
            while i < all.len() {
                match all[i] {
                    "&" | "mut" | "(" | ")" => i += 1,
                    w if w.starts_with('\'') => i += 1,
                    w if all.get(i + 1) == Some(&"::") && !w.is_empty() => i += 2,
                    "Box" | "Rc" | "Arc" | "Pin" if all.get(i + 1) == Some(&"<") => i += 2,
                    "Self" => break,
                    _ => {
                        ours = !all[i..].iter().any(|&w| w == "Self") || all.get(i + 1) != Some(&"<");
                        break;
                    }
                }
            }
            if !ours {
                want("arbitrary_self_types")
            }
        }
        Kind::Fn if attribute("naked") => {
            let abi = ast.child(n, Kind::Abi).map(|a| ast.text(a));
            if abi.as_deref().is_none_or(|a| a.contains("\"Rust\"") || a.contains("rust-cold")) && !words(ast, n).take_while(|&w| w != "fn").any(|w| w == "extern" && abi.is_none()) {
                want("naked_functions_rustic_abi");
            }
        }
        Kind::Fn if kids.iter().any(|&c| ast.kind(c) == Kind::Attribute && ast.text(c).contains("\"llvm.")) => want("link_llvm_intrinsics"),
        Kind::Impl if ast.child(n, Kind::ImplTrait).is_some_and(|t| words(ast, t).filter(|&w| w != "for").last() == Some("Freeze")) => want("freeze_impls"),
        _ => {}
    }
}

/// Whether `n` has a `#[cfg(..)]` on it.
fn kids_cfg(ast: &Ast, n: NodeId) -> bool {
    ast.children(n).iter().any(|&c| ast.kind(c) == Kind::Attribute && ast.child(c, Kind::Path).is_some_and(|p| ast.text(p) == "cfg"))
}

/// Reports what `syntax` finds under `n`.
fn forms(session: &Session, ast: &Ast, k: u32, n: NodeId, parent: Kind, constant: bool, enabled: &FastSet<&str>, edition: crate::lexer::Edition, depth: u32, out: &mut Vec<Diagnostic>) {
    let kind = ast.kind(n);
    if matches!(kind, Kind::MacroRules | Kind::TokenTree) {
        return;
    }
    let mut need = Vec::new();
    syntax(ast, n, parent, constant, &mut need);
    // A C-variadic definition on a target where that is experimental.
    if kind == Kind::Fn
        && !enabled.contains("c_variadic_experimental_arch")
        && ast.child(n, Kind::Block).is_some()
        && let Some(v) = ast.child(n, Kind::Params).and_then(|p| ast.child(p, Kind::Variadic))
        && let Some(cfg) = session.cfg_of(k as usize)
        && (["avr", "m68k", "msp430", "sparc"].iter().any(|a| cfg.has_value("target_arch", a)) || cfg.has_value("target_abi", "ilp32e"))
    {
        out.push(session.diagnostic_at(ast, v, k, ErrorKind::Unstable));
    }
    // Inline assembly on an architecture it is not stable for, and a register
    // class that is only a clobber there.
    if kind == Kind::MacroCall
        && matches!(ast.child(n, Kind::Path).map(|p| ast.text(p)).as_deref(), Some("asm" | "global_asm" | "naked_asm" | "std::arch::asm" | "core::arch::asm"))
        && let Some(cfg) = session.cfg_of(k as usize)
    {
        const EXPERIMENTAL: &[&str] = &["mips", "mips32r6", "mips64", "mips64r6", "sparc", "sparc64", "powerpc", "powerpc64", "hexagon", "m68k", "csky", "avr", "msp430", "nvptx64", "bpf", "xtensa"];
        if EXPERIMENTAL.iter().any(|a| cfg.has_value("target_arch", a)) {
            need.push("asm_experimental_arch");
        }
        if cfg.has_value("target_arch", "loongarch64") || cfg.has_value("target_arch", "loongarch32") {
            let all: Vec<&str> = words(ast, n).collect();
            if all.windows(5).any(|w| w[0] == "vreg" && w[1] == ")" && w[2] != "_") || all.windows(4).any(|w| w[0] == "vreg" && w[1] == ")" && w[2] != "_") {
                need.push("asm_experimental_reg");
            }
        }
    }
    // `Item = 42`: an associated const bound (as written, so also under `cfg(false)`).
    if kind == Kind::AssocConstraint && !enabled.contains("min_generic_const_args") && ast.children(n).iter().any(|&c| matches!(ast.kind(c), Kind::Literal | Kind::Block)) {
        need.push("associated_const_equality");
    }
    // (`arbitrary_self_types` allows pointers too; `unsized` ones aside.)
    if need.iter().any(|&f| !enabled.contains(f)) {
        // At the item, not an attribute on it; a generic constant, at what
        // makes it one.
        let at = match kind {
            Kind::Fn | Kind::Union if ast.child(n, Kind::Attribute).is_some() => ast.child(n, Kind::Name),
            Kind::Const => ast.child(n, Kind::Generics).or_else(|| ast.child(n, Kind::WhereClause)),
            // At the word that is gated.
            Kind::RefType | Kind::RefPat => ast.children(n).iter().copied().find(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "pin"),
            Kind::For => ast.children(n).iter().copied().find(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == "await"),
            _ => None,
        };
        out.push(session.diagnostic_at(ast, at.unwrap_or(n), k, ErrorKind::Unstable));
        // `derive(Reborrow, CoerceShared)`: one error for each.
        if kind == Kind::Attribute && !enabled.contains("reborrow") && words(ast, n).any(|w| w == "Reborrow") && words(ast, n).any(|w| w == "CoerceShared") {
            out.push(session.diagnostic_at(ast, n, k, ErrorKind::UnstableAgain));
        }
        // `type const` is two errors: its syntax, and where it is (top-level, associated).
        if kind == Kind::Const && keyword(ast, n, "type") && !enabled.contains("min_generic_const_args") {
            out.push(session.diagnostic_at(ast, at.unwrap_or(n), k, ErrorKind::UnstableAgain));
        }
    }
    let constant = matches!(kind, Kind::Const | Kind::Static) || constant && kind != Kind::Fn;
    for &c in ast.children(n) {
        forms(session, ast, k, c, kind, constant, enabled, edition, depth, out);
    }
    // The arguments of a macro are parsed (as items, a type or an expression)
    // whatever the macro does with them, so what they use is gated too:
    // `discard! { const C<T>: () = (); }`.
    if matches!(kind, Kind::MacroCall) && depth < 4 && !kids_cfg(ast, n) && let Some(tt) = ast.child(n, Kind::TokenTree) {
        let all = ast.tokens_of(tt);
        // (Not text that is no syntax of Rust: `#(#items)*`, a repetition of
        // a quoting macro.)
        let quoting = all.windows(2).any(|w| w[0].0 == "#" && !matches!(w[1].0, "[" | "!"));
        if all.len() > 2 && !quoting {
            let toks = &all[1..all.len() - 1];
            let eof = Token(&all[all.len() - 1].0[..0]);
            let mut parsed = false;
            for what in [Fragment::Items, Fragment::Type, Fragment::Expr] {
                if let Ok(frag) = parse_fragment(toks.to_vec(), eof, edition, what) {
                    forms(session, &frag, k, frag.root, Kind::Mod, false, enabled, edition, depth + 1, out);
                    parsed = true;
                    break;
                }
            }
            // `println!("{}", a, b)`: each argument by itself.
            if !parsed {
                let mut level = 0i32;
                let mut start = 0;
                for i in 0..=toks.len() {
                    let end = i == toks.len();
                    if !end {
                        match toks[i].0 {
                            "(" | "[" | "{" => level += 1,
                            ")" | "]" | "}" => level -= 1,
                            _ => {}
                        }
                    }
                    if end || toks[i].0 == "," && level == 0 {
                        // (An argument that is no expression may be a type: `type_ascribe!(p, a<p:p<e=6>>)`.)
                        if i > start
                            && let Some(frag) = [Fragment::Expr, Fragment::Type].into_iter().find_map(|what| parse_fragment(toks[start..i].to_vec(), eof, edition, what).ok())
                        {
                            forms(session, &frag, k, frag.root, Kind::Mod, false, enabled, edition, depth + 1, out);
                        }
                        start = i + 1;
                    }
                }
            }
        }
    }
}

struct Walk<'a, 's> {
    session: &'a Session,
    tcx: &'a TyCtxt<'s>,
    r: &'a Resolver<'s>,
    crates: &'a [ParsedCrate<'s>],
    res: &'a TypeckResults,
    enabled: &'a FastSet<&'s str>,
    unstable: &'a mut FastMap<DefId, Option<String>>,
    /// The features of the `#[unstable]` items the walk is inside: they may use their own.
    local: Vec<String>,
    k: u32,
    f: u32,
    out: Vec<Diagnostic>,
}

/// `-Zexperimental-default-bounds`: the name of the crate's default trait (`Leak`).
pub(super) fn default_trait_name<'s>(tcx: &TyCtxt<'s>, r: &Resolver<'s>) -> Option<String> {
    tcx.lang.get("default_trait1").map(|d| r.defs[d.0 as usize].name.to_string())
}

/// Whether trait `d` writes `?Default` in its supertrait bounds.
pub(super) fn trait_relaxes_default<'s>(crates: &[ParsedCrate<'s>], r: &Resolver<'s>, d: DefId, name: &str) -> bool {
    let def = &r.defs[d.0 as usize];
    let ast = &crates[def.krate as usize].files[def.file as usize].ast;
    let relaxed = format!("?{name}");
    ast.child(def.node, Kind::Bounds).is_some_and(|b| ast.text(b).replace(' ', "").contains(&relaxed))
}

/// Whether the impl of lang trait `lang` for `&mut T` lacks the `?Default`
/// the trait's `&T` impl has: a `&mut Self` receiver then needs `Self` to have it.
pub(super) fn mut_impl_strict<'s>(tcx: &TyCtxt<'s>, r: &Resolver<'s>, crates: &[ParsedCrate<'s>], lang: &str) -> bool {
    let (Some(name), Some(&tr)) = (default_trait_name(tcx, r), tcx.lang.get(lang)) else { return false };
    let relaxed = format!("?{name}");
    tcx.impls.iter().any(|i| {
        i.trait_ref.as_ref().is_some_and(|t| t.def == tr) && matches!(tcx.kind(i.self_ty), TyKind::Ref(Mutbl::Mut, _)) && {
            let def = &r.defs[i.def.0 as usize];
            !crates[def.krate as usize].files[def.file as usize].ast.text(def.node).replace(' ', "").contains(&relaxed)
        }
    })
}

/// The features an impl of another crate is bound to
/// (`#[unstable_feature_bound(a, b)]`).
pub(super) fn impl_features(crates: &[ParsedCrate<'_>], r: &Resolver<'_>, d: DefId, k: u32) -> Vec<String> {
    let def = &r.defs[d.0 as usize];
    if def.krate == k {
        return Vec::new();
    }
    let ast = &crates[def.krate as usize].files[def.file as usize].ast;
    attributes(ast, def.node)
        .filter(|(nm, _)| nm == "unstable_feature_bound")
        .flat_map(|(_, a)| words(ast, a).skip_while(|&w| w != "(").skip(1).take_while(|&w| w != ")").filter(|w| *w != ",").map(|w| w.to_string()).collect::<Vec<_>>())
        .collect()
}

/// The feature of an `#[unstable(feature = "X")]` on item `n`.
fn own_unstable(ast: &Ast, n: NodeId) -> Option<String> {
    let (_, a) = attributes(ast, n).find(|(nm, _)| nm == "unstable")?;
    words(ast, a).skip_while(|&w| w != "feature").nth(2).map(|w| w.trim_matches('"').to_string())
}

impl Walk<'_, '_> {
    /// The feature library item `d`, of another crate, waits for.
    fn waits(&mut self, d: DefId) -> Option<String> {
        if let Some(w) = self.unstable.get(&d) {
            return w.clone();
        }
        let w = self.waits_of(d, 0);
        self.unstable.insert(d, w.clone());
        w
    }

    /// As `waits`; an item with no word of its own on its stability takes
    /// its module's.
    fn waits_of(&mut self, d: DefId, depth: u32) -> Option<String> {
        let (r, crates, k) = (self.r, self.crates, self.k);
        {
            {
                let def = &r.defs[d.0 as usize];
                if def.krate == k {
                    return None;
                }
                let ast = &crates[def.krate as usize].files[def.file as usize].ast;
                // On the item, or inside the file a module is.
                let (ast, a) = match attributes(ast, def.node).find(|(n, _)| n == "unstable") {
                    Some((_, a)) => (ast, a),
                    None => {
                        let said = attributes(ast, def.node).any(|(n, _)| n == "stable" || n == "rustc_const_stable" || n == "rustc_const_unstable");
                        let inner = def.module.filter(|_| def.kind == DefKind::Mod).and_then(|m| {
                            let file = r.file_modules[def.krate as usize].iter().position(|&x| x == m)?;
                            let inside = &crates[def.krate as usize].files[file].ast;
                            let a = inside.children(inside.root).iter().copied().find(|&a| {
                                inside.kind(a) == Kind::InnerAttribute && inside.child(a, Kind::Path).is_some_and(|p| inside.text(p) == "unstable")
                            })?;
                            Some((inside, a))
                        });
                        match inner {
                            Some(x) => x,
                            None => {
                                if said || depth >= 6 {
                                    return None;
                                }
                                let up = def.parent.and_then(|m| r.modules[m.0 as usize].def);
                                return up.and_then(|u| self.waits_of(u, depth + 1));
                            }
                        }
                    }
                };
                let mut it = words(ast, a).skip_while(|&w| w != "feature");
                it.nth(2).map(|w| w.trim_matches('"').to_string())
            }
        }
    }

    /// Whether the type `t` (through the aliases written in this crate) is a
    /// reference, a slice or `str`.
    fn unsized_param_type(&self, ast: &Ast, t: NodeId, depth: u32) -> bool {
        match ast.kind(t) {
            Kind::RefType | Kind::SliceType => true,
            Kind::PathType if depth < 6 => {
                let Some(p) = ast.child(t, Kind::Path) else { return false };
                if ast.text(p) == "str" {
                    return true;
                }
                match self.r.res_of(self.k as usize, self.f as usize, p) {
                    Some(&Res::Def(d)) if self.r.defs[d.0 as usize].kind == DefKind::TypeAlias && self.r.defs[d.0 as usize].krate == self.k => {
                        let def = &self.r.defs[d.0 as usize];
                        if def.file != self.f {
                            return false;
                        }
                        ast.children(def.node).iter().copied().find(|&c| crate::lower::is_type(ast.kind(c))).is_some_and(|a| self.unsized_param_type(ast, a, depth + 1))
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }

    fn walk(&mut self, n: NodeId, parent: Kind) {
        let own = own_unstable(&self.crates[self.k as usize].files[self.f as usize].ast, n);
        let pushed = own.is_some();
        if let Some(f) = own {
            self.local.push(f);
        }
        self.walk_in(n, parent);
        if pushed {
            self.local.pop();
        }
    }

    fn walk_in(&mut self, n: NodeId, parent: Kind) {
        let (k, f) = (self.k as usize, self.f as usize);
        let ast = &self.crates[k].files[f].ast;
        let kind = ast.kind(n);
        // An attribute on a constant's value, outer or (of a block) inner,
        // is on an expression. (As expanded: not where `cfg` took it away.)
        if matches!(parent, Kind::Const | Kind::Static) && !self.enabled.contains("stmt_expr_attributes") {
            if kind == Kind::AttrExpr && ast.is_original(n) {
                let d = self.session.diagnostic_at(ast, n, self.k, ErrorKind::Unstable);
                self.out.push(d);
            }
            for &c in ast.children(n).iter().filter(|_| kind == Kind::Block) {
                let inner = ast.kind(c) == Kind::InnerAttribute || ast.kind(c) == Kind::DocComment && ast.tokens_of(c).first().is_some_and(|t| t.is_inner_doc_comment());
                if inner && ast.is_original(c) {
                    let d = self.session.diagnostic_at(ast, c, self.k, ErrorKind::Unstable);
                    self.out.push(d);
                }
            }
        }
        // `deref!(p)`: a placeholder syntax of `deref_patterns`.
        if kind == Kind::BuiltinPat
            && !self.enabled.contains("deref_patterns")
            && ast.children(n).first().is_some_and(|&c| ast.token(c).0 == "deref")
        {
            let d = self.session.diagnostic_at(ast, n, self.k, ErrorKind::Unstable);
            self.out.push(d);
        }
        // A tool attribute (`#[rustfmt::skip]`) on a block statement.
        if kind == Kind::AttrExpr
            && parent == Kind::Block
            && ast.is_original(n)
            && !self.enabled.contains("stmt_expr_attributes")
            && ast.children(n).last().is_some_and(|&c| ast.kind(c) == Kind::Block)
            && ast.children(n).iter().any(|&c| ast.kind(c) == Kind::Attribute && ast.child(c, Kind::Path).is_some_and(|p| ast.children(p).len() > 1))
        {
            let d = self.session.diagnostic_at(ast, n, self.k, ErrorKind::Unstable);
            self.out.push(d);
        }
        // An attribute on the tail expression of a block (a call): not a statement.
        if kind == Kind::Block
            && !self.enabled.contains("stmt_expr_attributes")
            && let Some(&t) = ast.children(n).last()
            && ast.kind(t) == Kind::AttrExpr
            && ast.is_original(t)
            && ast.children(t).last().is_some_and(|&c| matches!(ast.kind(c), Kind::Call | Kind::MethodCall | Kind::MacroCall))
            // Only a macro's attribute is gated so: the built-in ones (lints, `cfg`, ...) and a tool's are not.
            && ast.children(t).iter().any(|&a| {
                ast.kind(a) == Kind::Attribute
                    && ast.child(a, Kind::Path).is_some_and(|p| {
                        let text = ast.text(p);
                        !text.contains("::")
                            && !matches!(
                                text.as_str(),
                                "allow" | "warn" | "deny" | "forbid" | "expect" | "cfg" | "cfg_attr" | "inline" | "cold" | "must_use" | "track_caller" | "deprecated" | "doc" | "rustfmt" | "clippy" | "rustc_dummy" | "automatically_derived" | "repr" | "test" | "ignore" | "should_panic" | "no_mangle" | "target_feature" | "coverage" | "debugger_visualizer" | "diagnostic" | "unstable" | "stable"
                            )
                    })
            })
        {
            let d = self.session.diagnostic_at(ast, t, self.k, ErrorKind::Unstable);
            self.out.push(d);
        }
        // An attribute on an expression in an array length, a match arm's
        // body or a `let`'s value.
        if kind == Kind::AttrExpr && matches!(parent, Kind::ArrayType | Kind::MatchArm | Kind::LetStmt) && ast.is_original(n) && !self.enabled.contains("stmt_expr_attributes") {
            let d = self.session.diagnostic_at(ast, n, self.k, ErrorKind::Unstable);
            self.out.push(d);
        }
        // A const parameter of a type that is a reference, slice or `str`
        // (as `adt_const_params` allows) needs `unsized_const_params`.
        if kind == Kind::ConstParam
            && ast.is_original(n)
            && self.enabled.contains("adt_const_params")
            && !self.enabled.contains("unsized_const_params")
            && let Some(t) = ast.children(n).iter().copied().find(|&c| crate::lower::is_type(ast.kind(c)))
            && self.unsized_param_type(ast, t, 0)
        {
            self.out.push(self.session.diagnostic_at(ast, t, self.k, ErrorKind::Unstable));
        }
        // `macro_rules!` with `attr` or `derive` rules.
        if kind == Kind::MacroRules && ast.is_original(n) {
            let all: Vec<&str> = words(ast, n).collect();
            let mut depth = 0;
            for w in all.windows(3) {
                depth += match w[0] {
                    "{" | "(" | "[" => 1,
                    "}" | ")" | "]" => -1,
                    _ => 0,
                };
                let feature = match w[1] {
                    "attr" => "macro_attr",
                    "derive" => "macro_derive",
                    _ => continue,
                };
                if depth == 1 && matches!(w[0], "{" | ";") && w[2] == "(" && !self.enabled.contains(feature) {
                    self.out.push(self.session.diagnostic_at(ast, n, self.k, ErrorKind::Unstable));
                    break;
                }
            }
        }
        if matches!(kind, Kind::MacroRules | Kind::TokenTree) {
            // (The attributes of a macro are written where it is.)
            if kind == Kind::MacroRules {
                for &c in ast.children(n) {
                    if ast.kind(c) == Kind::Attribute {
                        self.walk_in(c, kind);
                    }
                }
            }
            return;
        }
        let kids = ast.children(n);
        let mut need: Vec<String> = Vec::new();
        let mut want = |f: &str| need.push(f.to_string());
        let has = |kind: Kind| ast.child(n, kind).is_some();
        match kind {
            Kind::Attribute | Kind::InnerAttribute => {
                if let Some(path) = ast.child(n, Kind::Path) {
                    let name = ast.text(path);
                    if name == "rustc_splat" {
                        want("splat");
                    } else if name == "rustc_align" || name == "rustc_align_static" {
                        want(if name == "rustc_align" { "fn_align" } else { "static_align" });
                    } else if (name.starts_with("rustc_") && name != "rustc_on_unimplemented" || name == "rustc_on_unimplemented") && !(self.enabled.contains("staged_api") && matches!(name.as_str(), "rustc_const_stable" | "rustc_const_unstable" | "rustc_allowed_through_unstable_modules" | "rustc_default_body_unstable" | "rustc_promotable")) {
                        want("rustc_attrs");
                    }
                    if let Some(&(_, f)) = ATTRIBUTES.iter().find(|a| a.0 == name) {
                        want(f);
                    }
                    if name == "target_feature" {
                        for w in words(ast, n) {
                            if let Some(&(_, f)) = TARGET_FEATURES.iter().find(|x| x.0 == w.trim_matches('"')) {
                                want(f);
                            }
                        }
                    }
                    if name == "doc" {
                        let inside: Vec<&str> = words(ast, n).skip_while(|&w| w != "(").skip(1).take(1).collect();
                        if let Some(&(_, f)) = inside.first().and_then(|w| DOC.iter().find(|x| x.0 == *w)) {
                            want(f);
                        }
                    }
                    if name == "track_caller" && matches!(parent, Kind::Closure | Kind::Block) {
                        want("closure_track_caller");
                    }
                    if name == "used" && words(ast, n).any(|w| w == "linker") {
                        want("used_with_arg");
                    }
                    if name == "link" {
                        for w in words(ast, n) {
                            match w {
                                "cfg" => want("link_cfg"),
                                "\"link-arg\"" => want("link_arg_attribute"),
                                "\"+as-needed\"" | "\"-as-needed\"" => want("native_link_modifiers_as_needed"),
                                _ => {}
                            }
                        }
                    }
                    if name == "repr" && words(ast, n).any(|w| w == "simd") {
                        want("repr_simd");
                    }
                }
            }
            Kind::Block if keyword(ast, n, "try") && !keyword(ast, n, "bikeshed") => want("try_blocks"),
            Kind::Block | Kind::Fn | Kind::Closure if keyword(ast, n, "gen") => want("gen_blocks"),
            Kind::Become => want("explicit_tail_calls"),
            Kind::Yeet => want("yeet_expr"),
            Kind::BoxPat => want("box_patterns"),
            Kind::MacroDef if !has(Kind::Attribute) => want("decl_macro"),
            Kind::Delegation => want("fn_delegation"),
            Kind::Closure if has(Kind::ForLifetimes) => want("closure_lifetime_binder"),
            Kind::TraitAlias => want("trait_alias"),
            Kind::UnsafeBinderType => want("unsafe_binders"),
            Kind::NeverPat => want("never_patterns"),
            Kind::Trait if keyword(ast, n, "auto") => want("auto_traits"),
            Kind::Trait | Kind::Impl if keyword(ast, n, "const") => want("const_trait_impl"),
            Kind::ImplTrait if kids.iter().any(|&c| ast.kind(c) == Kind::Op) => want("negative_impls"),
            Kind::ForLifetimes if kids.iter().any(|&c| ast.kind(c) != Kind::LifetimeParam) => want("non_lifetime_binders"),
            Kind::TypeAlias if parent == Kind::ExternBlock => want("extern_types"),
            Kind::TypeAlias if parent == Kind::Trait && kids.iter().any(|&c| crate::lower::is_type(ast.kind(c))) => want("associated_type_defaults"),
            // `type const N: usize = 10;` in a trait: a default, as a type has.
            Kind::Const if parent == Kind::Trait && keyword(ast, n, "type") && kids.iter().any(|&c| !crate::lower::is_type(ast.kind(c)) && !matches!(ast.kind(c), Kind::Name | Kind::Keyword | Kind::Attribute | Kind::Visibility | Kind::Generics | Kind::WhereClause)) => want("associated_type_defaults"),
            Kind::TypeAlias if parent == Kind::Impl => {}
            Kind::Literal => {
                if let Some(w) = words(ast, n).next()
                    && w.starts_with(|c: char| c.is_ascii_digit())
                    && !w.starts_with("0x")
                {
                    if w.ends_with("f16") {
                        want("f16");
                    } else if w.ends_with("f128") {
                        want("f128");
                    }
                }
            }
            Kind::Abi => {
                if let Some(w) = words(ast, n).last()
                    && let Some(&(_, f)) = ABIS.iter().find(|a| a.0 == w.trim_matches('"'))
                {
                    want(f);
                }
            }
            Kind::Segment => {
                if ast.child(n, Kind::GenericArgs).is_some()
                    && kids.first().is_some_and(|&c| matches!(ast.token(c).0, "Fn" | "FnMut" | "FnOnce"))
                    && parent == Kind::Path
                {
                    want("unboxed_closures");
                }
            }
            // `extern crate test;`: a crate of the compiler's.
            Kind::ExternCrate => {
                if let Some(x) = ast.child(n, Kind::Name) {
                    let c = ast.token(x).ident_name();
                    if c == "test" {
                        want("test");
                    } else if c.starts_with("rustc_") || c == "cfg_if" {
                        want("rustc_private");
                    }
                }
            }
            // `Foo(isize)` for a trait that is not of the `Fn` family.
            Kind::Path
                if ast.is_original(n)
                    && ast.children(n).iter().rev().find(|&&c| ast.kind(c) == Kind::Segment).is_some_and(|&sg| ast.child(sg, Kind::FnSugar).is_some())
                    && matches!(self.r.res_of(k, f, n), Some(&Res::Def(d)) if self.r.defs[d.0 as usize].kind == DefKind::Trait && !matches!(self.r.defs[d.0 as usize].name, "Fn" | "FnMut" | "FnOnce" | "AsyncFn" | "AsyncFnMut" | "AsyncFnOnce")) =>
            {
                want("unboxed_closures")
            }
            // `dyn Fn`: the trait's parameters, left out.
            Kind::Path
                if !matches!(parent, Kind::PathExpr | Kind::PathPat | Kind::StructExpr | Kind::StructPat | Kind::TupleStructPat | Kind::UseTree | Kind::Use | Kind::MacroCall)
                    && (ast.is_original(n) || crate::borrowck::passed_in_token(ast, ast.node(n).first as usize))
                    && ast.children(n).iter().rev().find(|&&c| ast.kind(c) == Kind::Segment).is_some_and(|&sg| ast.child(sg, Kind::GenericArgs).is_none() && ast.child(sg, Kind::FnSugar).is_none())
                    && matches!(self.r.res_of(k, f, n), Some(&Res::Def(d)) if self.r.defs[d.0 as usize].kind == DefKind::Trait && matches!(self.r.defs[d.0 as usize].name, "Fn" | "FnMut" | "FnOnce")) =>
            {
                want("unboxed_closures")
            }
            Kind::Path if matches!(self.r.res_of(k, f, n), None | Some(Res::PrimTy(_))) => match ast.text(n).as_str() {
                "f16" => want("f16"),
                "f128" => want("f128"),
                _ => {}
            },
            _ => {}
        }
        if matches!(kind, Kind::Fn | Kind::Const | Kind::TypeAlias | Kind::Impl) && keyword(ast, n, "default") && !self.enabled.contains("min_specialization") {
            want("specialization");
        }
        // (What a library's macro wrote is allowed what its caller is not.)
        let mut leaf = n;
        while let Some(&c) = ast.children(leaf).first() {
            leaf = c;
        }
        if !ast.is_original(leaf) && !crate::borrowck::passed_in_token(ast, ast.node(leaf).first as usize) && !self.r.proc_output(ast.token(leaf).0) {
            need.clear();
        }
        // Library items. (What a macro was passed is the caller's; its own
        // names are the macro's.)
        let written = ast.is_original(n)
            || match kind {
                Kind::MethodCall => ast.child(n, Kind::Segment).is_some_and(|sg| crate::borrowck::passed_in_token(ast, ast.node(sg).first as usize)),
                Kind::PathExpr | Kind::Path => crate::borrowck::passed_in_token(ast, ast.node(n).first as usize) || self.r.proc_output(ast.token(n).0),
                _ => false,
            };
        if written {
            if let Some(fs) = self.res.tables[k][f].impl_uses.get(&n) {
                need.extend(fs.iter().cloned());
            }
            let used = match kind {
                Kind::Path => match self.r.res_of(k, f, n) {
                    Some(Res::Def(d)) => Some(*d),
                    Some(Res::Partial(base, _)) => match **base {
                        Res::Def(d) => Some(d),
                        _ => None,
                    },
                    _ => None,
                },
                Kind::MethodCall => self.res.tables[k][f].methods.get(&n).map(|x| x.0),
                // (`Type::method`, and `Type::CONST`.)
                Kind::PathExpr => self.res.tables[k][f].consts.get(&n).map(|x| x.0).or_else(|| match self.res.types[k][f][n.0 as usize].map(|t| self.tcx.kind(t)) {
                    Some(TyKind::FnDef(d, _)) => Some(d),
                    _ => None,
                }),
                _ => None,
            };
            if let Some(d) = used
                && let Some(feature) = self.waits(d)
            {
                need.push(feature);
            }
            // `Owner::Data`: a type of an inherent impl the library marks `#[unstable]`.
            if kind == Kind::Path
                && let Some(Res::Partial(base, 1)) = self.r.res_of(k, f, n)
                && let Res::Def(adt) = &**base
                && matches!(self.r.defs[adt.0 as usize].kind, DefKind::Struct | DefKind::Enum | DefKind::Union)
                && self.r.defs[adt.0 as usize].krate != self.k
                && let Some(last) = ast.children(n).iter().copied().rfind(|&s| ast.kind(s) == Kind::Segment)
            {
                let name = ast.token(last).0;
                let tcx = self.tcx;
                let found = tcx.impls.iter().filter(|i| i.trait_ref.is_none() && matches!(tcx.kind(i.self_ty), TyKind::Adt(e, _) if e == *adt)).find_map(|i| {
                    let idef = &self.r.defs[i.def.0 as usize];
                    let m = idef.module.or_else(|| self.r.module_of.get(&(idef.krate, idef.file, idef.node)).copied())?;
                    match self.r.lookup(m, name, Ns::Type, m) {
                        Some(Res::Def(a)) if self.r.defs[a.0 as usize].kind == DefKind::AssocType => Some(a),
                        _ => None,
                    }
                });
                if let Some(a) = found
                    && let Some(feature) = self.waits(a)
                {
                    need.push(feature);
                }
            }
            // `Vec<u8, A>`: an argument for a parameter the library marks `#[unstable]`.
            if kind == Kind::Path
                && let Some(d) = used
                && self.r.defs[d.0 as usize].krate != self.k
                && matches!(self.r.defs[d.0 as usize].kind, DefKind::Struct | DefKind::Enum | DefKind::Union | DefKind::TypeAlias | DefKind::Trait)
            {
                let rest = match self.r.res_of(k, f, n) {
                    Some(Res::Partial(_, m)) => *m as usize,
                    _ => 0,
                };
                let segments: Vec<NodeId> = ast.children(n).iter().copied().filter(|&c| ast.kind(c) == Kind::Segment).collect();
                if let Some(&seg) = segments.len().checked_sub(rest + 1).and_then(|i| segments.get(i))
                    && let Some(g) = ast.child(seg, Kind::GenericArgs)
                {
                    let def = &self.r.defs[d.0 as usize];
                    let dast = &self.crates[def.krate as usize].files[def.file as usize].ast;
                    let params: Vec<NodeId> = dast.child(def.node, Kind::Generics).map(|g| dast.children(g).iter().copied().filter(|&p| dast.kind(p) != Kind::LifetimeParam).collect()).unwrap_or_default();
                    let written = ast.children(g).iter().filter(|&&a| !matches!(ast.kind(a), Kind::Lifetime | Kind::AssocConstraint));
                    for (a, &p) in written.zip(&params) {
                        if let Some(feature) = own_unstable(dast, p)
                            && !self.enabled.contains(feature.as_str())
                            && !self.local.contains(&feature)
                        {
                            self.out.push(self.session.diagnostic_at(ast, *a, self.k, ErrorKind::Unstable));
                        }
                    }
                }
            }
        }
        if need.iter().any(|f| !self.enabled.contains(f.as_str()) && !self.local.contains(f)) {
            self.out.push(self.session.diagnostic_at(ast, n, self.k, ErrorKind::Unstable));
        }
        // `#[target_feature]` on a `#[naked]` function: said where it is.
        if kind == Kind::Fn && !self.enabled.contains("naked_functions_target_feature") {
            let attr = |name: &str| kids.iter().copied().find(|&c| ast.kind(c) == Kind::Attribute && ast.text(c).contains(name));
            if attr("naked").is_some()
                && let Some(t) = attr("target_feature")
            {
                self.out.push(self.session.diagnostic_at(ast, t, self.k, ErrorKind::Unstable));
            }
        }
        // A `&mut self` method of a trait that relaxes the default trait: `&mut Self` is no receiver.
        if kind == Kind::Trait
            && !self.enabled.contains("arbitrary_self_types")
            && let Some(name) = default_trait_name(self.tcx, self.r)
            && let Some(&td) = self.tcx.def_at.get(&(self.k, self.f, n))
            && trait_relaxes_default(self.crates, self.r, td, &name)
            && mut_impl_strict(self.tcx, self.r, self.crates, "legacy_receiver")
        {
            for &m in kids {
                if ast.kind(m) != Kind::Fn {
                    continue;
                }
                if let Some(sp) = ast.child(m, Kind::Params).and_then(|p| ast.child(p, Kind::SelfParam))
                    && words(ast, sp).take(3).eq(["&", "mut", "self"])
                {
                    self.out.push(self.session.diagnostic_at(ast, sp, self.k, ErrorKind::Unstable));
                }
            }
        }
        // `[const] Tr`, `const impl Tr for T`: the trait's const stability, `#[rustc_const_unstable]`.
        {
            let mut named: Vec<NodeId> = Vec::new();
            if kind == Kind::Bounds {
                for &b in kids {
                    if keyword(ast, b, "[const]") || keyword(ast, b, "~const") || keyword(ast, b, "const") {
                        named.extend(ast.child(b, Kind::Path));
                    }
                }
            } else if kind == Kind::Impl
                && keyword(ast, n, "const")
                && let Some(it) = ast.child(n, Kind::ImplTrait)
            {
                named.extend(ast.child(it, Kind::Path).or_else(|| ast.children(it).first().and_then(|&c| ast.child(c, Kind::Path))));
            }
            for p in named {
                if let Some(Res::Def(d)) = self.r.res_of(k, f, p)
                    && self.r.defs[d.0 as usize].krate != self.k
                    && self.r.defs[d.0 as usize].kind == DefKind::Trait
                    && !self.r.failed_imports.iter().any(|&i| self.r.imports[i].krate == self.k && matches!(self.r.imports[i].kind, crate::resolve::ImportKind::Single(nm) if nm == self.r.defs[d.0 as usize].name))
                {
                    let def = &self.r.defs[d.0 as usize];
                    let dast = &self.crates[def.krate as usize].files[def.file as usize].ast;
                    if let Some((_, a)) = attributes(dast, def.node).find(|(nm, _)| nm == "rustc_const_unstable")
                        && let Some(feature) = words(dast, a).skip_while(|&w| w != "feature").nth(2).map(|w| w.trim_matches('"').to_string())
                        && !self.enabled.contains(feature.as_str())
                        && !self.local.contains(&feature)
                    {
                        self.out.push(self.session.diagnostic_at(ast, p, self.k, ErrorKind::Unstable));
                    }
                }
            }
        }
        let inherent = kind == Kind::Impl && ast.child(n, Kind::ImplTrait).is_none();
        for &c in kids {
            if inherent && ast.kind(c) == Kind::TypeAlias && !self.enabled.contains("inherent_associated_types") {
                self.out.push(self.session.diagnostic_at(ast, c, self.k, ErrorKind::Unstable));
            }
            self.walk(c, kind);
        }
    }
}

impl Session {
    /// The unstable things the crates `only` use without their features.
    pub fn gate_diagnostics(&self, crates: &[ParsedCrate<'_>], r: &Resolver<'_>, tcx: &TyCtxt<'_>, types: &TypeckResults, only: &[u32]) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        let mut unstable = FastMap::default();
        for &k in only {
            let mut enabled = FastSet::default();
            if let Some(file) = crates[k as usize].files.first() {
                let ast = &file.ast;
                for &a in ast.children(ast.root) {
                    if ast.kind(a) == Kind::InnerAttribute && ast.child(a, Kind::Path).is_some_and(|p| ast.text(p) == "feature") {
                        enabled.extend(words(ast, a));
                    }
                }
            }
            // (A feature the library says another one implies: `implied_by`.)
            for (feature, implied) in [("unsized_const_params", "const_param_ty_trait"), ("adt_const_params", "min_adt_const_params")] {
                if enabled.contains(feature) {
                    enabled.insert(implied);
                }
            }
            // (The library's own crates play by other rules.)
            if enabled.contains("staged_api") && matches!(crates[k as usize].name.as_str(), "core" | "alloc" | "std" | "proc_macro" | "test" | "panic_unwind" | "panic_abort" | "unwind") {
                continue;
            }
            for (f, file) in crates[k as usize].files.iter().enumerate() {
                let mut w = Walk { session: self, tcx, r, crates, res: types, enabled: &enabled, unstable: &mut unstable, local: Vec::new(), k, f: f as u32, out: Vec::new() };
                w.walk(file.ast.root, Kind::Mod);
                out.append(&mut w.out);
            }
            for file in crates[k as usize].files.iter().filter(|_| !enabled.contains("staged_api")) {
                if let Ok(written) = crate::parse::parse_str(&file.source.text, crates[k as usize].edition) {
                    forms(self, &written, k, written.root, Kind::Mod, false, &enabled, crates[k as usize].edition, 0, &mut out);
                }
            }
            // Conditions on names only a feature allows: `cfg!(x)`, `#[cfg(x)]`
            // and the condition of `cfg_attr`, as written.
            for file in &crates[k as usize].files {
                let ast = &file.ast;
                let all = ast.tokens_of(ast.root);
                for (i, t) in all.iter().enumerate() {
                    if !matches!(t.0, "cfg" | "cfg_attr") {
                        continue;
                    }
                    let attribute = i > 0 && all[i - 1].0 == "[";
                    let open = if all.get(i + 1).is_some_and(|x| x.0 == "!") { i + 2 } else if attribute { i + 1 } else { continue };
                    if all.get(open).is_none_or(|x| x.0 != "(") {
                        continue;
                    }
                    let mut depth = 0;
                    for (j, w) in all.iter().enumerate().skip(open) {
                        match w.0 {
                            "(" => depth += 1,
                            ")" => depth -= 1,
                            "," if depth == 1 && t.0 == "cfg_attr" => break,
                            name => {
                                if matches!(all[j - 1].0, "(" | ",")
                                    && let Some(&(_, f)) = CFGS.iter().find(|x| x.0 == name)
                                    && (name != "target" || all.get(j + 1).is_some_and(|x| x.0 == "("))
                                    && !enabled.contains(f)
                                {
                                    let tok = ast.token_origin(ast.node(ast.root).first as usize + j).0;
                                    if let Some(at) = self.sources.find(tok).map(|s| s.locate(tok)) {
                                        let kind = ErrorKind::Unstable;
                                        out.push(Diagnostic { krate: k, file: at.name, line: at.line, col: at.col, code: kind.code().expect("a diagnostic has a code"), kind, subject: None });
                                    }
                                }
                            }
                        }
                        if depth == 0 {
                            break;
                        }
                    }
                }
            }
            // What only a feature allows in a macro's rules: metavariable
            // expressions (`$$`, `${..}`) and `guard` fragments.
            for file in &crates[k as usize].files {
                if enabled.contains("staged_api") {
                    break;
                }
                let Ok(toks) = crate::lexer::lex(&file.source.text) else { continue };
                for (i, t) in toks.iter().enumerate() {
                    let next = |j: usize| toks.get(i + j).map_or("", |x| x.0);
                    // (`$$` is one of its own: its second `$` starts nothing.)
                    let paired = i > 0 && toks[i - 1].0 == "$" && toks[..i].iter().rev().take_while(|x| x.0 == "$").count() % 2 == 1;
                    if t.0 != "$" || paired {
                        continue;
                    }
                    let (at, feature) = if next(1) == "$" {
                        (t.0, "macro_metavar_expr")
                    } else if next(1) == "{" {
                        (t.0, if next(2) == "concat" { "macro_metavar_expr_concat" } else { "macro_metavar_expr" })
                    } else if next(2) == ":" && next(3) == "guard" {
                        (toks[i].0, "macro_guard_matcher")
                    } else {
                        continue;
                    };
                    if !enabled.contains(feature)
                        && let Some(at) = self.sources.find(at).map(|s| s.locate(at))
                    {
                        let kind = ErrorKind::Unstable;
                        out.push(Diagnostic { krate: k, file: at.name, line: at.line, col: at.col, code: kind.code().expect("a diagnostic has a code"), kind, subject: None });
                    }
                }
            }
            // `#[allow_internal_unsafe]` and `#[allow_internal_unstable]` written
            // inside the rules of a macro.
            for file in &crates[k as usize].files {
                if enabled.contains("staged_api") {
                    break;
                }
                let ast = &file.ast;
                let mut stack = vec![ast.root];
                while let Some(n) = stack.pop() {
                    if ast.kind(n) != Kind::MacroRules {
                        stack.extend_from_slice(ast.children(n));
                        continue;
                    }
                    if !ast.is_original(n) {
                        continue;
                    }
                    let all = ast.tokens_of(n);
                    for (i, t) in all.iter().enumerate() {
                        let feature = match (t.0, all.get(i + 1).map(|x| x.0), all.get(i + 2).map(|x| x.0)) {
                            ("#", Some("["), Some("allow_internal_unsafe")) => "allow_internal_unsafe",
                            ("#", Some("["), Some("allow_internal_unstable")) => "allow_internal_unstable",
                            _ => continue,
                        };
                        if !enabled.contains(feature)
                            && let Some(at) = self.sources.find(t.0).map(|s| s.locate(t.0))
                        {
                            let kind = ErrorKind::Unstable;
                            out.push(Diagnostic { krate: k, file: at.name, line: at.line, col: at.col, code: kind.code().expect("a diagnostic has a code"), kind, subject: None });
                        }
                    }
                }
            }
            // Frontmatter (`---cargo`) is skipped by the lexer; it is a gate.
            if !enabled.contains("frontmatter") && !enabled.contains("staged_api") {
                for file in &crates[k as usize].files {
                    if let Some((a, b)) = crate::lexer::file_frontmatter(&file.source.text)
                        && let Some(at) = self.sources.find(&file.source.text[a..b]).map(|s| s.locate(&file.source.text[a..b]))
                    {
                        let kind = ErrorKind::Unstable;
                        out.push(Diagnostic { krate: k, file: at.name, line: at.line, col: at.col, code: kind.code().expect("a diagnostic has a code"), kind, subject: None });
                    }
                }
            }
            // (`waits` is asked from each crate.)
            // The names imports go through.
            let mut paths = FastSet::default();
            for imp in r.imports.iter().filter(|i| i.krate == k) {
                let ast = &crates[k as usize].files[imp.file as usize].ast;
                if !ast.is_original(imp.node) {
                    continue;
                }
                let mut names = imp.path.clone();
                if let crate::resolve::ImportKind::Single(n) = imp.kind
                    && names.is_empty()
                {
                    names.push(n);
                }
                let Some((mut at, mut used)) = r.path_start(&names, imp.rooted, imp.module, k, imp.edition).or_else(|| (!imp.rooted && imp.edition >= crate::lexer::Edition::E2018).then_some((imp.module, 0))) else { continue };
                // A trait is a module to the resolver; its path starts here.
                if used == 1
                    && !matches!(names[0], "crate" | "self" | "super")
                    && let Some(Res::Def(d)) = r.lookup(imp.module, names[0], Ns::Type, imp.module)
                    && r.defs[d.0 as usize].kind == DefKind::Trait
                {
                    (at, used) = (imp.module, 0);
                }
                for (at_name, &name) in names.iter().enumerate().skip(used) {
                    let Some(res) = [Ns::Type, Ns::Value, Ns::Macro].iter().find_map(|&ns| r.lookup(at, name, ns, imp.module)) else {
                        // A built-in attribute only a feature allows: `use bench as _;`.
                        if names.len() == 1
                            && let Some(&(_, f)) = ATTRIBUTES.iter().find(|a| a.0 == name && matches!(a.0, "bench" | "test_case"))
                            && !enabled.contains(f)
                            && paths.insert((imp.file, imp.node))
                        {
                            out.push(self.diagnostic_at(ast, imp.node, k, ErrorKind::Unstable));
                        }
                        break;
                    };
                    // (A module that is unstable is passed through to a stable item that says so.)
                    let allowed_through = at_name + 2 == names.len()
                        && r.module_of_res(&res).and_then(|m| r.lookup(m, names[at_name + 1], Ns::Value, m).or_else(|| r.lookup(m, names[at_name + 1], Ns::Type, m))).is_some_and(|x| {
                            matches!(x, Res::Def(t) if {
                                let td = &r.defs[t.0 as usize];
                                let tast = &crates[td.krate as usize].files[td.file as usize].ast;
                                attributes(tast, td.node).any(|(n, _)| n == "rustc_allowed_through_unstable_modules")
                            })
                        });
                    if let Res::Def(d) = res
                        && !allowed_through
                    {
                        let mut w = Walk { session: self, tcx, r, crates, res: types, enabled: &enabled, unstable: &mut unstable, local: Vec::new(), k, f: imp.file, out: Vec::new() };
                        if w.waits(d).is_some_and(|f| !enabled.contains(f.as_str()) && own_unstable(ast, imp.node).as_deref() != Some(f.as_str())) && paths.insert((imp.file, imp.node)) {
                            out.push(self.diagnostic_at(ast, imp.node, k, ErrorKind::Unstable));
                        }
                    }
                    // The same name in another namespace that is unstable too (a
                    // trait and its derive macro): an error of its own.
                    if at_name + 1 == names.len()
                        && !matches!(imp.kind, crate::resolve::ImportKind::Glob)
                        && let Res::Def(first) = res
                    {
                        for ns in [Ns::Type, Ns::Value, Ns::Macro] {
                            if let Some(Res::Def(d2)) = r.lookup(at, name, ns, imp.module)
                                && d2 != first
                                && r.defs[d2.0 as usize].krate != k
                            {
                                let mut w = Walk { session: self, tcx, r, crates, res: types, enabled: &enabled, unstable: &mut unstable, local: Vec::new(), k, f: imp.file, out: Vec::new() };
                                let on = |d: DefId, w: &mut Walk| w.waits(d).is_some_and(|f| !enabled.contains(f.as_str()));
                                if on(d2, &mut w) && on(first, &mut w) {
                                    out.push(self.diagnostic_at(ast, imp.node, k, ErrorKind::UnstableAgain));
                                    break;
                                }
                            }
                        }
                    }
                    // (Or the library re-exports it as unstable.)
                    let reexport = r.imports.iter().find(|x| x.module == at && x.krate != k && matches!(x.kind, crate::resolve::ImportKind::Single(n) if n == name));
                    if let Some(x) = reexport {
                        let other = &crates[x.krate as usize].files[x.file as usize].ast;
                        let all = other.tokens_of(other.root);
                        let first = (other.node(x.node).first as usize).saturating_sub(other.node(other.root).first as usize);
                        let before: Vec<&str> = all[..first.min(all.len())].iter().rev().take_while(|t| !matches!(t.0, ";" | "}")).take(60).map(|t| t.0).collect();
                        // (Read backwards: `"name" = feature ... unstable`.)
                        if let Some(i) = before.iter().position(|&w| w == "feature")
                            && before.contains(&"unstable")
                            && i >= 2
                            && !enabled.contains(before[i - 2].trim_matches('"'))
                            && paths.insert((imp.file, imp.node))
                        {
                            out.push(self.diagnostic_at(ast, imp.node, k, ErrorKind::Unstable));
                        }
                    }
                    let through = at_name + 1 < names.len() || matches!(imp.kind, crate::resolve::ImportKind::Glob);
                    // (Where the trait has what is asked of it.)
                    let has_next = |d: DefId| {
                        names.len() <= at_name + 2 && names.get(at_name + 1).is_none_or(|&next| r.defs.iter().enumerate().any(|(i, x)| x.name == next && tcx.generics[i].parent == Some(d)))
                    };
                    if through
                        && matches!(res, Res::Def(d) if r.defs[d.0 as usize].kind == DefKind::Trait && has_next(d))
                        && !enabled.contains("import_trait_associated_functions")
                        && paths.insert((imp.file, imp.node))
                    {
                        out.push(self.diagnostic_at(ast, imp.node, k, ErrorKind::Unstable));
                    }
                    let Some(next) = r.module_of_res(&res) else { break };
                    at = next;
                }
            }
            unstable.clear();
        }
        out.sort_by(|a, b| (a.krate, &a.file, a.line, a.col).cmp(&(b.krate, &b.file, b.line, b.col)));
        out.dedup();
        out
    }
}
