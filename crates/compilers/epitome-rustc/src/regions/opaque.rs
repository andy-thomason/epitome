//! Variance of opaque types (`impl Trait`), as
//! `#![rustc_dump_variances_of_opaques]` prints it.
//!
//! An opaque type's parameters are those of what it is in, then a copy of
//! each lifetime it captures. The lifetimes of the former are unused
//! (`*`), since the copies stand for them; everything else is invariant
//! (`o`). In a trait's own methods, the trait's lifetimes stay invariant.
//! So does a lifetime that `T::Assoc` in the bounds stands for without
//! writing it: that of `T: Trait<'a>`.

use super::sig::{is_late, lname};
use crate::ast::{Ast, Kind, NodeId};
use crate::lexer::Edition;

/// What is in scope where an `impl Trait` is written.
#[derive(Clone, Default)]
struct Scope {
    /// The parameters of the items around it, as printed.
    parents: Vec<String>,
    /// The lifetimes an opaque type could capture, outermost first.
    lifetimes: Vec<String>,
    /// Each type parameter with a lifetime in one of its trait bounds.
    implied: Vec<(String, String)>,
    /// In a trait or a trait impl, where all are captured.
    in_trait: bool,
    /// In the value of a type alias, where all are captured.
    in_alias: bool,
}

/// Each opaque type of a file: its `impl` node and `['a: *, 'a: o]`.
pub(super) fn dump(ast: &Ast, edition: Edition) -> Vec<(NodeId, String)> {
    let mut out = Vec::new();
    walk(ast, ast.root, edition, &Scope::default(), &mut out);
    out
}

fn walk(ast: &Ast, n: NodeId, edition: Edition, scope: &Scope, out: &mut Vec<(NodeId, String)>) {
    let mut s = scope.clone();
    match ast.kind(n) {
        Kind::Trait => {
            s.in_trait = true;
            s.parents.push("Self: o".into());
            // Not bivariant: see the module's comment.
            declare(ast, n, &mut s, |_| 'o');
        }
        Kind::Impl => {
            s.in_trait = ast.child(n, Kind::ImplTrait).is_some();
            declare(ast, n, &mut s, |_| '*');
        }
        Kind::Fn => {
            declare(ast, n, &mut s, |_| '*');
            if let Some(ps) = ast.child(n, Kind::Params) {
                elided(ast, ps, &mut s.lifetimes);
            }
        }
        Kind::TypeAlias => {
            s.in_alias = true;
            declare(ast, n, &mut s, |_| '*');
        }
        // `impl Trait` in an argument is a type parameter, not opaque.
        Kind::Params => return,
        Kind::ImplTraitType => {
            let captured = captures(ast, n, edition, &s);
            let mut v = s.parents.clone();
            let mut used = Vec::new();
            projected(ast, n, &s, &mut used);
            for p in &mut v {
                if used.iter().any(|l| p.strip_suffix(": *") == Some(l)) {
                    *p = p.replace(": *", ": o");
                }
            }
            v.extend(captured.iter().map(|l| format!("{l}: o")));
            out.push((n, format!("[{}]", v.join(", "))));
        }
        _ => {}
    }
    binder(ast, n, &mut s.lifetimes);
    for &c in ast.children(n) {
        walk(ast, c, edition, &s, out);
    }
}

/// The lifetimes behind each `T::Assoc` under `n`.
fn projected<'s>(ast: &Ast, n: NodeId, s: &'s Scope, out: &mut Vec<&'s str>) {
    if ast.kind(n) == Kind::Path && ast.child(n, Kind::QSelf).is_none() {
        let mut segments = ast.children(n).iter().filter(|&&c| ast.kind(c) == Kind::Segment);
        if let (Some(&first), Some(_)) = (segments.next(), segments.next())
            && let Some(name) = ast.child(first, Kind::Name)
        {
            let name = ast.token(name).ident_name();
            out.extend(s.implied.iter().filter(|(t, _)| t == name).map(|(_, l)| l.as_str()));
        }
    }
    for &c in ast.children(n) {
        projected(ast, c, s, out);
    }
}

/// Notes the lifetimes in the trait bounds of the type `name`.
fn implied(ast: &Ast, name: &str, bounds: NodeId, s: &mut Scope) {
    let mut lifetimes = Vec::new();
    for &b in ast.children(bounds) {
        if ast.kind(b) == Kind::TraitBound {
            lifetimes_in(ast, b, &mut lifetimes);
        }
    }
    s.implied.extend(lifetimes.into_iter().map(|l| (name.to_string(), l)));
}

/// Adds the generic parameters of an item.
fn declare(ast: &Ast, item: NodeId, s: &mut Scope, lifetime: impl Fn(&str) -> char) {
    // `where T: Trait<'a>`.
    for &p in ast.child(item, Kind::WhereClause).map_or(&[][..], |w| ast.children(w)) {
        if let (Some(&t), Some(b)) = (ast.children(p).iter().find(|&&c| ast.kind(c) == Kind::PathType), ast.child(p, Kind::Bounds)) {
            implied(ast, &ast.text(t), b, s);
        }
    }
    let Some(g) = ast.child(item, Kind::Generics) else { return };
    for &p in ast.children(g) {
        if ast.kind(p) == Kind::LifetimeParam {
            let Some(l) = ast.child(p, Kind::Lifetime) else { continue };
            let name = ast.token(l).0;
            s.lifetimes.push(name.to_string());
            // A late-bound lifetime is not a parameter of its function.
            if ast.kind(item) != Kind::Fn || !is_late(ast, item, name, p) {
                s.parents.push(format!("{name}: {}", lifetime(name)));
            }
        } else if let Some(name) = ast.child(p, Kind::Name) {
            let name = ast.token(name).ident_name();
            s.parents.push(format!("{name}: o"));
            if let Some(b) = ast.child(p, Kind::Bounds) {
                implied(ast, name, b, s);
            }
        }
    }
}

/// The lifetimes left out of a function's arguments, each `'_`.
fn elided(ast: &Ast, n: NodeId, out: &mut Vec<String>) {
    match ast.kind(n) {
        // These bind their own.
        Kind::FnPtrType | Kind::FnSugar => return,
        Kind::RefType if ast.child(n, Kind::Lifetime).is_none() => out.push("'_".into()),
        Kind::SelfParam if ast.child(n, Kind::Op).is_some() && ast.child(n, Kind::Lifetime).is_none() => out.push("'_".into()),
        Kind::Lifetime if ast.token(n).0 == "'_" => out.push("'_".into()),
        _ => {}
    }
    for &c in ast.children(n) {
        elided(ast, c, out);
    }
}

/// Adds the lifetimes of a `for<...>` on `n`.
fn binder(ast: &Ast, n: NodeId, out: &mut Vec<String>) {
    let Some(f) = ast.child(n, Kind::ForLifetimes) else { return };
    out.extend(ast.children(f).iter().filter_map(|&p| ast.child(p, Kind::Lifetime)).map(|l| ast.token(l).0.to_string()));
}

/// The lifetimes the `impl Trait` at `n` captures, in the order of
/// `s.lifetimes`: its own, and those of the `impl Trait`s in its bounds.
fn captures(ast: &Ast, n: NodeId, edition: Edition, s: &Scope) -> Vec<String> {
    let mut named = Vec::new();
    let bounds = ast.child(n, Kind::Bounds);
    let precise = bounds.and_then(|b| ast.child(b, Kind::UseBound));
    let all = precise.is_none() && (s.in_alias || s.in_trait || edition >= Edition::E2024);
    match precise {
        Some(u) => lifetimes_in(ast, u, &mut named),
        None if !all => lifetimes_in(ast, n, &mut named),
        None => {}
    }
    nested(ast, n, edition, s, &mut named);
    s.lifetimes.iter().filter(|l| all || named.iter().any(|m| lname(m) == lname(l))).cloned().collect()
}

fn nested(ast: &Ast, n: NodeId, edition: Edition, s: &Scope, out: &mut Vec<String>) {
    for &c in ast.children(n) {
        if ast.kind(c) == Kind::ImplTraitType {
            out.extend(captures(ast, c, edition, s));
        } else {
            nested(ast, c, edition, s, out);
        }
    }
}

fn lifetimes_in(ast: &Ast, n: NodeId, out: &mut Vec<String>) {
    if ast.kind(n) == Kind::Lifetime {
        out.push(ast.token(n).0.to_string());
    }
    for &c in ast.children(n) {
        lifetimes_in(ast, c, out);
    }
}
