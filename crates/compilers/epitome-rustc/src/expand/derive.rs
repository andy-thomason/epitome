//! The built-in derives: `Clone`, `Copy`, `Debug`, `Default`, `PartialEq`,
//! `Eq`, `PartialOrd`, `Ord` and `Hash`.
//!
//! Each reads the shape of the item (its name, generic parameters, `where`
//! clause, and fields or variants) and writes an `impl` as source text,
//! which expansion parses like any macro's output. The impl has the item's
//! generic parameters (without defaults), each type parameter bounded by
//! the trait, and the item's `where` clause. Paths are written from
//! `::core`, which every crate can name (`core` itself through `extern
//! crate self as core`).
//!
//! The code is ours: it does what each trait's documentation says a
//! derive does (fields in declaration order; variants compared by their
//! order, then their fields), not what rustc's derives print.

use crate::error::ErrorKind;
use crate::ast::{Ast, Kind, NodeId};
use crate::pretty::pretty_node;

/// The derives this module writes.
pub const BUILTIN_DERIVES: &[&str] =
    &["Reborrow", "CoerceShared", "Clone", "Copy", "Debug", "Default", "PartialEq", "Eq", "PartialOrd", "Ord", "Hash", "ConstParamTy"];

/// A struct's or variant's fields.
enum Fields {
    Named(Vec<String>),
    Tuple(usize),
    Unit,
}

enum Body {
    Struct(Fields),
    /// Variants: name, fields, and whether it is `#[default]`.
    Enum(Vec<(String, Fields, bool)>),
    Union,
}

/// What a derive needs to know about an item.
struct Shape {
    name: String,
    /// Generic parameters as the impl declares them, and the type
    /// parameters' names (to bound).
    params: Vec<String>,
    type_params: Vec<String>,
    /// The arguments `Name<...>` takes.
    args: Vec<String>,
    /// The item's own `where` predicates.
    preds: Vec<String>,
    /// The fields' types that are a parameter's associated type
    /// (`I::Item`): bounded by the trait too.
    projections: Vec<String>,
    /// `derive_const`: the impl is `const`, its bounds `[const]`.
    constant: bool,
    body: Body,
    /// `#[repr(packed)]`: a field is read by value (a reference to it may
    /// not be aligned).
    packed: bool,
}

fn fields(ast: &Ast, node: NodeId) -> Fields {
    if let Some(f) = ast.child(node, Kind::NamedFields) {
        let names = ast
            .children(f)
            .iter()
            .filter_map(|&d| ast.child(d, Kind::Name).map(|n| ast.token(n).0.to_string()))
            .collect();
        Fields::Named(names)
    } else if let Some(f) = ast.child(node, Kind::TupleFields) {
        Fields::Tuple(ast.children(f).len())
    } else {
        Fields::Unit
    }
}

/// Whether `item` derives `Copy` too.
fn also_copy(ast: &Ast, item: NodeId) -> bool {
    ast.children(item).iter().any(|&a| {
        ast.kind(a) == Kind::Attribute && {
            let t = ast.text(a);
            t.contains("derive") && t.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == "Copy")
        }
    })
}

/// Whether `item` has `#[repr(packed)]`.
pub fn is_packed(ast: &Ast, item: NodeId) -> bool {
    ast.children(item).iter().any(|&a| {
        ast.kind(a) == Kind::Attribute && {
            let t = ast.text(a);
            t.contains("repr") && t.contains("packed")
        }
    })
}

fn shape(ast: &Ast, item: NodeId) -> Option<Shape> {
    let name = ast.token(ast.child(item, Kind::Name)?).0.to_string();
    let (mut params, mut type_params, mut args) = (Vec::new(), Vec::new(), Vec::new());
    if let Some(g) = ast.child(item, Kind::Generics) {
        for &p in ast.children(g) {
            let kids: Vec<NodeId> = ast
                .children(p)
                .iter()
                .copied()
                .filter(|&k| !matches!(ast.kind(k), Kind::Attribute | Kind::DocComment))
                .collect();
            match ast.kind(p) {
                Kind::LifetimeParam => {
                    params.push(pretty_node(ast, p));
                    args.push(ast.text(kids[0]));
                }
                Kind::TypeParam => {
                    let n = ast.text(kids[0]);
                    let bounds = ast.child(p, Kind::Bounds).map(|b| pretty_node(ast, b));
                    params.push(match bounds {
                        Some(b) if !b.is_empty() => format!("{n}: {b}"),
                        _ => n.clone(),
                    });
                    type_params.push(n.clone());
                    args.push(n);
                }
                Kind::ConstParam => {
                    let n = ast.text(kids[0]);
                    params.push(format!("const {n}: {}", pretty_node(ast, kids[1])));
                    args.push(n);
                }
                _ => {}
            }
        }
    }
    let preds = ast
        .child(item, Kind::WhereClause)
        .map(|w| ast.children(w).iter().map(|&p| pretty_node(ast, p)).collect())
        .unwrap_or_default();
    let body = match ast.kind(item) {
        Kind::Struct => Body::Struct(fields(ast, item)),
        Kind::Union => Body::Union,
        Kind::Enum => Body::Enum(
            ast.children(item)
                .iter()
                .filter(|&&v| ast.kind(v) == Kind::Variant)
                .map(|&v| {
                    let vname = ast.token(ast.child(v, Kind::Name).unwrap()).0.to_string();
                    let is_default = ast.children(v).iter().any(|&a| {
                        ast.kind(a) == Kind::Attribute
                            && ast.child(a, Kind::Path).is_some_and(|p| ast.text(p) == "default")
                    });
                    (vname, fields(ast, v), is_default)
                })
                .collect(),
        ),
        _ => return None,
    };
    let packed = ast.children(item).iter().any(|&a| {
        ast.kind(a) == Kind::Attribute && {
            let t = ast.text(a);
            t.contains("repr") && t.contains("packed")
        }
    });
    let mut projections = Vec::new();
    let mut stack = vec![item];
    let mut in_fields = Vec::new();
    while let Some(n) = stack.pop() {
        match ast.kind(n) {
            Kind::NamedFields | Kind::TupleFields => in_fields.push(n),
            _ => stack.extend(ast.children(n).iter().copied()),
        }
    }
    while let Some(n) = in_fields.pop() {
        if ast.kind(n) == Kind::Path {
            let mut segments = ast.children(n).iter().filter(|&&s| ast.kind(s) == Kind::Segment);
            if let (Some(&first), Some(_)) = (segments.next(), segments.next())
                && type_params.iter().any(|p| p == ast.token(first).0)
            {
                let text = pretty_node(ast, n);
                if !projections.contains(&text) {
                    projections.push(text);
                }
            }
        }
        in_fields.extend(ast.children(n).iter().copied());
    }
    projections.sort();
    Some(Shape { name, params, type_params, args, preds, projections, constant: false, body, packed })
}

impl Shape {
    /// `impl<...> path for Name<...> where ... {` and the closing `}`
    /// around `items`.
    /// An impl of a trait with no items that asks nothing of the
    /// parameters.
    fn marker(&self, path: &str) -> String {
        let generics = if self.params.is_empty() { String::new() } else { format!("<{}>", self.params.join(", ")) };
        let args = if self.args.is_empty() { String::new() } else { format!("<{}>", self.args.join(", ")) };
        let wh = if self.preds.is_empty() { String::new() } else { format!(" where {}", self.preds.join(", ")) };
        format!("#[automatically_derived] impl{generics} {path} for {}{args}{wh} {{}}", self.name)
    }

    fn imp(&self, path: &str, items: &str) -> String {
        let generics = if self.params.is_empty() { String::new() } else { format!("<{}>", self.params.join(", ")) };
        let args = if self.args.is_empty() { String::new() } else { format!("<{}>", self.args.join(", ")) };
        let mut preds = self.preds.clone();
        let (keyword, maybe) = if self.constant { ("const ", "[const] ") } else { ("", "") };
        preds.extend(self.type_params.iter().chain(&self.projections).map(|t| format!("{t}: {maybe}{path}")));
        let wh = if preds.is_empty() { String::new() } else { format!(" where {}", preds.join(", ")) };
        format!("#[automatically_derived] {keyword}impl{generics} {path} for {}{args}{wh} {{ {items} }}", self.name)
    }
}

/// The pattern for a struct or variant `path`, binding its fields as
/// `prefix0`, `prefix1`, ...; and the binding names.
fn bind(path: &str, f: &Fields, prefix: &str) -> (String, Vec<String>) {
    match f {
        Fields::Named(names) => {
            let vars: Vec<String> = (0..names.len()).map(|i| format!("{prefix}{i}")).collect();
            let inner: Vec<String> = names.iter().zip(&vars).map(|(n, v)| format!("{n}: {v}")).collect();
            (format!("{path} {{ {} }}", inner.join(", ")), vars)
        }
        Fields::Tuple(n) => {
            let vars: Vec<String> = (0..*n).map(|i| format!("{prefix}{i}")).collect();
            (format!("{path}({})", vars.join(", ")), vars)
        }
        Fields::Unit => (path.to_string(), Vec::new()),
    }
}

/// A struct's or variant's value at `path`, built from field expressions.
fn build(path: &str, f: &Fields, values: &[String]) -> String {
    match f {
        Fields::Named(names) => {
            let inner: Vec<String> = names.iter().zip(values).map(|(n, v)| format!("{n}: {v}")).collect();
            format!("{path} {{ {} }}", inner.join(", "))
        }
        Fields::Tuple(_) => format!("{path}({})", values.join(", ")),
        Fields::Unit => path.to_string(),
    }
}

/// `&self.a` for each field of a struct.
fn self_fields(f: &Fields, of: &str, packed: bool) -> Vec<String> {
    let r = if packed { |x: String| format!("&{{ {x} }}") } else { |x: String| format!("&{x}") };
    match f {
        Fields::Named(names) => names.iter().map(|n| r(format!("{of}.{n}"))).collect(),
        Fields::Tuple(n) => (0..*n).map(|i| r(format!("{of}.{i}"))).collect(),
        Fields::Unit => Vec::new(),
    }
}

/// Field names for `Debug`.
fn field_names(f: &Fields) -> Vec<Option<String>> {
    match f {
        Fields::Named(names) => names.iter().map(|n| Some(n.clone())).collect(),
        Fields::Tuple(n) => vec![None; *n],
        Fields::Unit => Vec::new(),
    }
}

/// The body of `Debug::fmt` for values already references, as rustc
/// derives it: `write_str` for no fields; up to five fields through
/// `Formatter::debug_struct_fieldN_finish` / `debug_tuple_fieldN_finish`;
/// more through slices of names and `&dyn Debug` values and
/// `debug_struct_fields_finish` / `debug_tuple_fields_finish`. The last
/// value is borrowed once more (`&&self.b`), so that an unsized last field
/// is passed as a sized reference.
fn debug_expr(name: &str, f: &Fields, values: &[String]) -> String {
    let names = field_names(f);
    if values.is_empty() {
        return format!("::core::fmt::Formatter::write_str(f, \"{name}\")");
    }
    let mut vals: Vec<String> = values.to_vec();
    if let Some(last) = vals.last_mut() {
        *last = format!("&{last}");
    }
    let named = matches!(f, Fields::Named(_));
    if vals.len() <= 5 {
        let n = vals.len();
        let args: Vec<String> = if named {
            names.iter().zip(&vals).map(|(k, v)| format!("\"{}\", {v}", k.as_deref().unwrap_or(""))).collect()
        } else {
            vals.clone()
        };
        let which = if named { "struct" } else { "tuple" };
        return format!("::core::fmt::Formatter::debug_{which}_field{n}_finish(f, \"{name}\", {})", args.join(", "));
    }
    let values = format!("let values: &[&dyn ::core::fmt::Debug] = &[{}];", vals.join(", "));
    if named {
        let list: Vec<String> = names.iter().map(|k| format!("\"{}\"", k.as_deref().unwrap_or(""))).collect();
        format!(
            "{{ let names: &'static _ = &[{}]; {values} ::core::fmt::Formatter::debug_struct_fields_finish(f, \"{name}\", names, values) }}",
            list.join(", ")
        )
    } else {
        format!("{{ {values} ::core::fmt::Formatter::debug_tuple_fields_finish(f, \"{name}\", values) }}")
    }
}

/// Comparison of `a[i]` with `b[i]` in turn, stopping at the first that is
/// not equal: for `PartialOrd` (`partial`) or `Ord`.
fn compare_chain(a: &[String], b: &[String], partial: bool) -> String {
    let (call, equal, done) = if partial {
        (
            "::core::cmp::PartialOrd::partial_cmp",
            "::core::option::Option::Some(::core::cmp::Ordering::Equal)",
            "::core::option::Option::Some(::core::cmp::Ordering::Equal)",
        )
    } else {
        ("::core::cmp::Ord::cmp", "::core::cmp::Ordering::Equal", "::core::cmp::Ordering::Equal")
    };
    let mut out = done.to_string();
    for (x, y) in a.iter().zip(b).rev() {
        out = format!("match {call}({x}, {y}) {{ {equal} => {out}, cmp => cmp, }}");
    }
    out
}

/// `match self { Self::A(..) => 0isize, ... }`: the variant's position.
fn variant_index(variants: &[(String, Fields, bool)], of: &str) -> String {
    if variants.is_empty() {
        return format!("match *{of} {{}}");
    }
    let arms: Vec<String> = variants
        .iter()
        .enumerate()
        .map(|(i, (v, f, _))| {
            let pat = match f {
                Fields::Named(_) => format!("Self::{v} {{ .. }}"),
                Fields::Tuple(_) => format!("Self::{v}(..)"),
                Fields::Unit => format!("Self::{v}"),
            };
            format!("{pat} => {i}isize,")
        })
        .collect();
    format!("match {of} {{ {} }}", arms.join(" "))
}

/// The impl for derive `which` on `item`, as source text, or why there is
/// none.
pub fn derive(ast: &Ast, item: NodeId, which: &str, constant: bool) -> Result<String, ErrorKind> {
    let mut s = shape(ast, item).ok_or(ErrorKind::DeriveTarget)?;
    s.constant = constant;
    // (rustc's `PartialOrd` for one is not reported.)
    let pk = s.packed && which != "PartialOrd";
    let text = match which {
        "Copy" => s.imp("::core::marker::Copy", ""),
        "ConstParamTy" => s.imp("::core::marker::ConstParamTy_", ""),
        "Reborrow" => s.imp("::core::marker::Reborrow", ""),
        "CoerceShared" => {
            // The target is named by `#[coerce_shared(Target)]`.
            let mut target = None;
            for &a in ast.children(item) {
                if ast.kind(a) != Kind::Attribute {
                    continue;
                }
                let t = ast.text(a);
                if let Some(i) = t.find("coerce_shared(") {
                    let rest = &t[i + "coerce_shared(".len()..];
                    let (mut depth, mut end) = (0i32, None);
                    for (j, c) in rest.char_indices() {
                        match c {
                            '(' | '<' => depth += 1,
                            '>' => depth -= 1,
                            ')' if depth == 0 => {
                                end = Some(j);
                                break;
                            }
                            ')' => depth -= 1,
                            _ => {}
                        }
                    }
                    target = end.map(|e| rest[..e].trim().to_string());
                }
            }
            let Some(target) = target else { return Err(ErrorKind::DeriveTarget) };
            let generics = if s.params.is_empty() { String::new() } else { format!("<{}>", s.params.join(", ")) };
            let args = if s.args.is_empty() { String::new() } else { format!("<{}>", s.args.join(", ")) };
            let wh = if s.preds.is_empty() { String::new() } else { format!(" where {}", s.preds.join(", ")) };
            format!("#[automatically_derived] impl{generics} ::core::marker::CoerceShared<{target}> for {}{args}{wh} {{}}", s.name)
        }
        "Eq" => s.imp("::core::cmp::Eq", ""),
        // (In a `const` impl a `Copy` type is copied: a field's `clone`
        // need not be `const`.)
        "Clone" if constant && s.type_params.is_empty() && also_copy(ast, item) => {
            s.imp("::core::clone::Clone", "#[inline] fn clone(&self) -> Self { *self }")
        }
        "Clone" => {
            let body = match &s.body {
                Body::Struct(f) => {
                    let vals: Vec<String> =
                        self_fields(f, "self", pk).iter().map(|r| format!("::core::clone::Clone::clone({r})")).collect();
                    build("Self", f, &vals)
                }
                Body::Union => "*self".to_string(),
                Body::Enum(vs) if vs.is_empty() => "match *self {}".to_string(),
                Body::Enum(vs) => {
                    let arms: Vec<String> = vs
                        .iter()
                        .map(|(v, f, _)| {
                            let (pat, vars) = bind(&format!("Self::{v}"), f, "__self_");
                            let vals: Vec<String> =
                                vars.iter().map(|x| format!("::core::clone::Clone::clone({x})")).collect();
                            format!("{pat} => {},", build(&format!("Self::{v}"), f, &vals))
                        })
                        .collect();
                    format!("match self {{ {} }}", arms.join(" "))
                }
            };
            s.imp("::core::clone::Clone", &format!("#[inline] fn clone(&self) -> Self {{ {body} }}"))
        }
        "Debug" => {
            let body = match &s.body {
                Body::Struct(f) => debug_expr(&s.name, f, &self_fields(f, "self", pk)),
                Body::Union => return Err(ErrorKind::DeriveOnUnion("Debug".into())),
                Body::Enum(vs) if vs.is_empty() => "match *self {}".to_string(),
                Body::Enum(vs) => {
                    let arms: Vec<String> = vs
                        .iter()
                        .map(|(v, f, _)| {
                            let (pat, vars) = bind(&format!("Self::{v}"), f, "__self_");
                            format!("{pat} => {},", debug_expr(v, f, &vars))
                        })
                        .collect();
                    format!("match self {{ {} }}", arms.join(" "))
                }
            };
            s.imp(
                "::core::fmt::Debug",
                &format!("fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {{ {body} }}"),
            )
        }
        "Default" => {
            let default = "::core::default::Default::default()";
            let body = match &s.body {
                Body::Struct(f) => {
                    let n = match f {
                        Fields::Named(v) => v.len(),
                        Fields::Tuple(n) => *n,
                        Fields::Unit => 0,
                    };
                    build("Self", f, &vec![default.to_string(); n])
                }
                Body::Union => return Err(ErrorKind::DeriveOnUnion("Default".into())),
                Body::Enum(vs) => {
                    let Some((v, f, _)) = vs.iter().find(|v| v.2) else {
                        return Err(ErrorKind::DefaultNeedsVariant);
                    };
                    if !matches!(f, Fields::Unit) {
                        return Err(ErrorKind::DefaultVariantNotUnit);
                    }
                    format!("Self::{v}")
                }
            };
            s.imp("::core::default::Default", &format!("#[inline] fn default() -> Self {{ {body} }}"))
        }
        "PartialEq" => {
            let body = match &s.body {
                Body::Struct(f) => {
                    let a = self_fields(f, "self", pk);
                    let b = self_fields(f, "other", pk);
                    let parts: Vec<String> = a.iter().zip(&b).map(|(x, y)| format!("*{x} == *{y}")).collect();
                    if parts.is_empty() { "true".to_string() } else { parts.join(" && ") }
                }
                Body::Union => return Err(ErrorKind::DeriveOnUnion("PartialEq".into())),
                Body::Enum(vs) if vs.is_empty() => "match *self {}".to_string(),
                Body::Enum(vs) => {
                    let mut arms: Vec<String> = vs
                        .iter()
                        .map(|(v, f, _)| {
                            let (pa, va) = bind(&format!("Self::{v}"), f, "__self_");
                            let (pb, vb) = bind(&format!("Self::{v}"), f, "__arg1_");
                            let parts: Vec<String> = va.iter().zip(&vb).map(|(x, y)| format!("*{x} == *{y}")).collect();
                            let e = if parts.is_empty() { "true".to_string() } else { parts.join(" && ") };
                            format!("({pa}, {pb}) => {e},")
                        })
                        .collect();
                    if vs.len() > 1 {
                        arms.push("_ => false,".into());
                    }
                    format!("match (self, other) {{ {} }}", arms.join(" "))
                }
            };
            let eq = s.imp("::core::cmp::PartialEq", &format!("#[inline] fn eq(&self, other: &Self) -> bool {{ {body} }}"));
            // (A derived `==` is structural, as `ConstParamTy_` asks.)
            format!("{eq} {}", s.marker("::core::marker::StructuralPartialEq"))
        }
        "PartialOrd" | "Ord" => {
            let partial = which == "PartialOrd";
            let body = match &s.body {
                Body::Struct(f) => compare_chain(&self_fields(f, "self", pk), &self_fields(f, "other", pk), partial),
                Body::Union => return Err(ErrorKind::DeriveOnUnion(which.to_string())),
                Body::Enum(vs) if vs.is_empty() => "match *self {}".to_string(),
                Body::Enum(vs) => {
                    let mut arms: Vec<String> = vs
                        .iter()
                        .map(|(v, f, _)| {
                            let (pa, va) = bind(&format!("Self::{v}"), f, "__self_");
                            let (pb, vb) = bind(&format!("Self::{v}"), f, "__arg1_");
                            format!("({pa}, {pb}) => {},", compare_chain(&va, &vb, partial))
                        })
                        .collect();
                    let call = if partial { "::core::cmp::PartialOrd::partial_cmp" } else { "::core::cmp::Ord::cmp" };
                    if vs.len() > 1 {
                        arms.push(format!("_ => {call}(&__self_discr, &__arg1_discr),"));
                    }
                    format!(
                        "let __self_discr = {}; let __arg1_discr = {}; match (self, other) {{ {} }}",
                        variant_index(vs, "self"),
                        variant_index(vs, "other"),
                        arms.join(" ")
                    )
                }
            };
            if partial {
                s.imp(
                    "::core::cmp::PartialOrd",
                    &format!(
                        "#[inline] fn partial_cmp(&self, other: &Self) -> ::core::option::Option<::core::cmp::Ordering> {{ {body} }}"
                    ),
                )
            } else {
                s.imp(
                    "::core::cmp::Ord",
                    &format!("#[inline] fn cmp(&self, other: &Self) -> ::core::cmp::Ordering {{ {body} }}"),
                )
            }
        }
        "Hash" => {
            let hash = |x: &str| format!("::core::hash::Hash::hash({x}, state);");
            let body = match &s.body {
                Body::Struct(f) => self_fields(f, "self", pk).iter().map(|x| hash(x)).collect::<Vec<_>>().join(" "),
                Body::Union => return Err(ErrorKind::DeriveOnUnion("Hash".into())),
                Body::Enum(vs) if vs.is_empty() => "match *self {}".to_string(),
                Body::Enum(vs) => {
                    let arms: Vec<String> = vs
                        .iter()
                        .map(|(v, f, _)| {
                            let (pat, vars) = bind(&format!("Self::{v}"), f, "__self_");
                            let stmts: Vec<String> = vars.iter().map(|x| hash(x)).collect();
                            format!("{pat} => {{ {} }}", stmts.join(" "))
                        })
                        .collect();
                    format!(
                        "let __self_discr = {}; ::core::hash::Hash::hash(&__self_discr, state); match self {{ {} }}",
                        variant_index(vs, "self"),
                        arms.join(" ")
                    )
                }
            };
            s.imp(
                "::core::hash::Hash",
                &format!("fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) {{ {body} }}"),
            )
        }
        _ => return Err(ErrorKind::NotBuiltinDerive(which.to_string())),
    };
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Edition;
    use crate::parse::parse_str;

    fn derive_all(src: &str) -> Vec<String> {
        let ast = parse_str(src, Edition::E2024).unwrap();
        let item = ast.children(ast.root)[0];
        BUILTIN_DERIVES.iter().filter(|&&d| d != "Reborrow").filter_map(|d| derive(&ast, item, d, false).ok()).collect()
    }

    /// Every impl parses as an item.
    fn parses(text: &str) {
        if let Err(e) = parse_str(text, Edition::E2024) {
            panic!("{text}\ndoes not parse: {} at {:?}", e.message(), e.at);
        }
    }

    #[test]
    fn structs() {
        let impls = derive_all("struct P<'a, T: Copy = u8, const N: usize> where T: Send { x: &'a T, y: [u8; N] }");
        assert_eq!(impls.len(), 10);
        for i in &impls {
            parses(i);
        }
        assert!(impls[0].starts_with(
            "#[automatically_derived] impl<'a, T: Copy, const N: usize> ::core::clone::Clone for P<'a, T, N> where T: Send, T: ::core::clone::Clone {"
        ));
        assert!(
            impls[0]
                .contains("Self { x: ::core::clone::Clone::clone(&self.x), y: ::core::clone::Clone::clone(&self.y) }")
        );
        let t = derive_all("struct T(u8, u16);");
        assert!(t[2].contains("::core::fmt::Formatter::debug_tuple_field2_finish(f, \"T\", &self.0, &&self.1)"));
        let six = derive_all("struct Six { a: u8, b: u8, c: u8, d: u8, e: u8, f: u8 }");
        assert!(six[2].contains("let names: &'static _ = &[\"a\", \"b\", \"c\", \"d\", \"e\", \"f\"];"));
        assert!(six[2].contains("::core::fmt::Formatter::debug_struct_fields_finish(f, \"Six\", names, values)"));
        let u = derive_all("struct U;");
        assert!(u[4].contains("fn eq(&self, other: &Self) -> bool { true }"));
    }

    #[test]
    fn enums() {
        let src = "enum E { A, B(u8), #[default] C, D { x: u8 } }";
        let impls = derive_all(src);
        assert_eq!(impls.len(), 10);
        for i in &impls {
            parses(i);
        }
        assert!(impls[3].contains("fn default() -> Self { Self::C }"));
        assert!(impls[4].contains("(Self::B(__self_0), Self::B(__arg1_0)) => *__self_0 == *__arg1_0,"));
        assert!(impls[6].contains("let __self_discr = match self { Self::A => 0isize, Self::B(..) => 1isize,"));
        // `Debug`, as rustc derives it (checked against its
        // `-Zunpretty=expanded`).
        assert!(impls[2].contains("Self::A => ::core::fmt::Formatter::write_str(f, \"A\"),"));
        assert!(impls[2].contains("::core::fmt::Formatter::debug_tuple_field1_finish(f, \"B\", &__self_0)"));
        assert!(impls[2].contains("::core::fmt::Formatter::debug_struct_field1_finish(f, \"D\", \"x\", &__self_0)"));
        let wide = derive_all("enum W { A(u8, u8, u8, u8, u8, u8) }");
        assert!(wide[2].contains("let values: &[&dyn ::core::fmt::Debug] = &[__self_0, __self_1, __self_2, __self_3, __self_4, &__self_5];"));
        assert!(wide[2].contains("::core::fmt::Formatter::debug_tuple_fields_finish(f, \"A\", values)"));
        // An enum without `#[default]` has no `Default`.
        assert_eq!(derive_all("enum F { A }").len(), 9);
    }
}
