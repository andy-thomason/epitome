//! Unstable things used without their `#![feature]` (E0658): library items
//! marked `#[unstable]`, attributes, and syntax.

use super::TypeckResults;
use crate::ast::{Ast, Kind, NodeId};
use crate::borrowck::Diagnostic;
use crate::error::ErrorKind;
use crate::hash::{FastMap, FastSet};
use crate::resolve::{DefId, DefKind, Ns, Res, Resolver};
use crate::session::{ParsedCrate, Session, attributes};
use crate::ty::{TyCtxt, TyKind};

/// Attributes only a feature allows.
const ATTRIBUTES: &[(&str, &str)] = &[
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
    ("apxf", "apx_target_feature"),
    ("avx10.1", "avx10_target_feature"),
    ("avx10.2", "avx10_target_feature"),
    ("clflushopt", "clflushopt_target_feature"),
    ("fma4", "fma4_target_feature"),
    ("movrs", "movrs_target_feature"),
    ("x87", "x87_target_feature"),
    ("xop", "xop_target_feature"),
];

const DOC: &[(&str, &str)] = &[("cfg", "doc_cfg"), ("auto_cfg", "doc_cfg"), ("masked", "doc_masked"), ("notable_trait", "doc_notable_trait")];

fn words<'s>(ast: &Ast<'s>, n: NodeId) -> impl Iterator<Item = &'s str> {
    ast.tokens_of(n).iter().map(|t| t.0)
}

fn keyword(ast: &Ast, n: NodeId, word: &str) -> bool {
    ast.children(n).iter().any(|&c| ast.kind(c) == Kind::Keyword && ast.token(c).0 == word)
}

struct Walk<'a, 's> {
    session: &'a Session,
    tcx: &'a TyCtxt<'s>,
    r: &'a Resolver<'s>,
    crates: &'a [ParsedCrate<'s>],
    res: &'a TypeckResults,
    enabled: &'a FastSet<&'s str>,
    unstable: &'a mut FastMap<DefId, Option<String>>,
    k: u32,
    f: u32,
    out: Vec<Diagnostic>,
}

impl Walk<'_, '_> {
    /// The feature library item `d`, of another crate, waits for.
    fn waits(&mut self, d: DefId) -> Option<String> {
        let (r, crates, k) = (self.r, self.crates, self.k);
        self.unstable
            .entry(d)
            .or_insert_with(|| {
                let def = &r.defs[d.0 as usize];
                if def.krate == k {
                    return None;
                }
                let ast = &crates[def.krate as usize].files[def.file as usize].ast;
                // On the item, or inside the file a module is.
                let (ast, a) = match attributes(ast, def.node).find(|(n, _)| n == "unstable") {
                    Some((_, a)) => (ast, a),
                    None => {
                        let m = def.module.filter(|_| def.kind == DefKind::Mod)?;
                        let file = r.file_modules[def.krate as usize].iter().position(|&x| x == m)?;
                        let inside = &crates[def.krate as usize].files[file].ast;
                        let a = inside.children(inside.root).iter().copied().find(|&a| {
                            inside.kind(a) == Kind::InnerAttribute && inside.child(a, Kind::Path).is_some_and(|p| inside.text(p) == "unstable")
                        })?;
                        (inside, a)
                    }
                };
                let mut it = words(ast, a).skip_while(|&w| w != "feature");
                it.nth(2).map(|w| w.trim_matches('"').to_string())
            })
            .clone()
    }

    fn walk(&mut self, n: NodeId, parent: Kind) {
        let (k, f) = (self.k as usize, self.f as usize);
        let ast = &self.crates[k].files[f].ast;
        let kind = ast.kind(n);
        if matches!(kind, Kind::MacroRules | Kind::TokenTree) {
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
                    if name.starts_with("rustc_") && name != "rustc_on_unimplemented" || name == "rustc_on_unimplemented" {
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
                    if name == "repr" && words(ast, n).any(|w| w == "simd") {
                        want("repr_simd");
                    }
                }
            }
            Kind::Block if keyword(ast, n, "try") => want("try_blocks"),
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
            Kind::TypeAlias if parent == Kind::Impl => {}
            Kind::Const if has(Kind::Generics) => want("generic_const_items"),
            Kind::AssocConstraint if !self.enabled.contains("min_generic_const_args") && kids.iter().any(|&c| matches!(ast.kind(c), Kind::Literal | Kind::Block)) => want("associated_const_equality"),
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
        if !ast.is_original(leaf) {
            need.clear();
        }
        // Library items.
        if ast.is_original(n) {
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
        }
        if need.iter().any(|f| !self.enabled.contains(f.as_str())) {
            self.out.push(self.session.diagnostic_at(ast, n, self.k, ErrorKind::Unstable));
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
            // (The library's own crates play by other rules.)
            if enabled.contains("staged_api") {
                continue;
            }
            for (f, file) in crates[k as usize].files.iter().enumerate() {
                let mut w = Walk { session: self, tcx, r, crates, res: types, enabled: &enabled, unstable: &mut unstable, k, f: f as u32, out: Vec::new() };
                w.walk(file.ast.root, Kind::Mod);
                out.append(&mut w.out);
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
                                        out.push(Diagnostic { krate: k, file: at.name, line: at.line, col: at.col, code: kind.code().expect("a diagnostic has a code"), kind });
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
                let Some((mut at, used)) = r.path_start(&names, imp.rooted, imp.module, k, imp.edition) else { continue };
                for &name in &names[used..] {
                    let Some(res) = [Ns::Type, Ns::Value, Ns::Macro].iter().find_map(|&ns| r.lookup(at, name, ns, imp.module)) else { break };
                    if let Res::Def(d) = res {
                        let mut w = Walk { session: self, tcx, r, crates, res: types, enabled: &enabled, unstable: &mut unstable, k, f: imp.file, out: Vec::new() };
                        if w.waits(d).is_some_and(|f| !enabled.contains(f.as_str())) && paths.insert((imp.file, imp.node)) {
                            out.push(self.diagnostic_at(ast, imp.node, k, ErrorKind::Unstable));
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
