use crate::{
    coder::idents,
    common::{casing, format_args},
    errors::{TbError, kind::*},
    parser::kws,
    spec::{Deprecated, FieldSpec, MainSpec, ModuleSpec, definitions::MAX_NUMBER},
};
use convert_case::Case;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet, HashSet};

fn check_ident_chars(ident: &str, desc: &str, case: Case) -> Result<(), TbError> {
    let rgs = match case {
        Case::Pascal | Case::UpperCamel => r"^[A-Za-z0-9]+$",
        _ => r"^[A-Za-z0-9_]+$",
    };
    let rg = Regex::new(rgs).unwrap();
    if !rg.is_match(ident) {
        log::error!(
            "{desc} contains unsupported characters. \
            Only {rgs} is allowed with {case:?} case: {ident}",
        );
        BAD_IDENTIFIER_CHARACTERS.into()
    } else {
        Ok(())
    }
}

fn check_ident(ident: &str, desc: &str, case: Case) -> Result<(), TbError> {
    if ident.is_empty() {
        log::error!("{desc} cannot be an empty string");
        return EMPTY_IDENTIFIER.into();
    }

    check_ident_chars(ident, desc, case)?;

    if !casing::is_case(ident, case) {
        log::error!(
            "{desc} must be specified in {case:?} case: {ident} -> {}",
            casing::convert_case(ident, case, case)
        );
        return BAD_IDENTIFIER_CASE.into();
    }

    Ok(())
}

pub fn check_module_ident(ident: &str, kw: &str) -> Result<(), TbError> {
    check_ident(ident, &format!("`{kw}`"), Case::UpperCamel)?;
    if kw == kws::ERR_NAME && ident == idents::ERROR {
        return Ok(());
    }
    if kw == kws::ERR_KIND_NAME && ident == idents::ERROR_KIND {
        return Ok(());
    }
    if kw == kws::ERR_CAT_NAME && ident == idents::ERROR_CATEGORY {
        return Ok(());
    }
    if idents::is_root_level_ident(ident) {
        log::error!("`{}` cannot be a reserved identifier: {}", kw, ident);
        BAD_MODULE_IDENTIFIER.into()
    } else {
        Ok(())
    }
}

fn check_name(name: &str, desc: &str, case: Case) -> Result<(), TbError> {
    check_ident(name, desc, case)?;
    if kws::is_any_kw(name) {
        // double check, in case any logic above changes
        log::error!("{desc} cannot be a reserved keyword: `{name}`");
        BAD_NAME.into()
    } else {
        Ok(())
    }
}

pub fn check_error_name(name: &str) -> Result<(), TbError> {
    check_name(name, "error name", Case::UpperSnake)
}

pub fn check_category_name(name: &str) -> Result<(), TbError> {
    check_name(name, "category name", Case::UpperCamel)
}

pub fn check_field_name(name: &str) -> Result<(), TbError> {
    check_ident(name, "field name", Case::Snake)?;
    if name == "gen" {
        log::error!("field name is a keyword of Rust 2024: {name}");
        return BAD_NAME.into();
    }
    check_rust_ident(name, "field name")
}

pub fn field_type_lifetimes(ty: &syn::Type) -> Result<Vec<String>, String> {
    let unsized_type = match ty {
        syn::Type::Slice(_) | syn::Type::TraitObject(_) => true,
        syn::Type::Path(p) => p.qself.is_none() && p.path.is_ident("str"),
        _ => false,
    };
    if unsized_type {
        return Err("a field needs a sized type".to_owned());
    }
    let mut walk = TypeWalk::default();
    walk.ty(ty)?;
    Ok(walk.lifetimes.into_iter().collect())
}

#[derive(Default)]
struct TypeWalk {
    lifetimes: BTreeSet<String>,
    bound: Vec<String>,
    in_fn: usize,
}

impl TypeWalk {
    fn ty(&mut self, ty: &syn::Type) -> Result<(), String> {
        match ty {
            syn::Type::Infer(_) => Err("`_` names no type".to_owned()),
            syn::Type::ImplTrait(_) => Err("`impl` names no type".to_owned()),
            syn::Type::Reference(r) => {
                self.lifetime(r.lifetime.as_ref())?;
                self.ty(&r.elem)
            }
            syn::Type::Array(a) => self.ty(&a.elem),
            syn::Type::Group(g) => self.ty(&g.elem),
            syn::Type::Paren(p) => self.ty(&p.elem),
            syn::Type::Ptr(p) => self.ty(&p.elem),
            syn::Type::Slice(s) => self.ty(&s.elem),
            syn::Type::Tuple(t) => t.elems.iter().try_for_each(|t| self.ty(t)),
            syn::Type::Path(p) => {
                if let Some(q) = &p.qself {
                    self.ty(&q.ty)?;
                }
                self.path(&p.path)
            }
            syn::Type::TraitObject(t) => t.bounds.iter().try_for_each(|b| self.bound(b)),
            syn::Type::FnPtr(f) => {
                let n = self.bind(f.lifetimes.as_ref());
                self.in_fn += 1;
                for arg in &f.inputs {
                    self.ty(&arg.ty)?;
                }
                if let syn::ReturnType::Type(_, t) = &f.output {
                    self.ty(t.as_ref())?;
                }
                self.in_fn -= 1;
                self.bound.truncate(n);
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn bind(&mut self, lifetimes: Option<&syn::BoundLifetimes>) -> usize {
        let n = self.bound.len();
        for p in lifetimes.iter().flat_map(|l| &l.lifetimes) {
            if let syn::GenericParam::Lifetime(l) = p {
                self.bound.push(l.lifetime.ident.to_string());
            }
        }
        n
    }

    fn bound(&mut self, bound: &syn::TypeParamBound) -> Result<(), String> {
        match bound {
            syn::TypeParamBound::Trait(t) => {
                let n = self.bind(t.lifetimes.as_ref());
                self.path(&t.path)?;
                self.bound.truncate(n);
                Ok(())
            }
            syn::TypeParamBound::Lifetime(l) => self.lifetime(Some(l)),
            _ => Ok(()),
        }
    }

    fn path(&mut self, path: &syn::Path) -> Result<(), String> {
        if path.segments.first().is_some_and(|s| s.ident == "Self") {
            return Err("`Self` names the category type itself".to_owned());
        }
        for s in &path.segments {
            match &s.arguments {
                syn::PathArguments::AngleBracketed(a) => {
                    for arg in &a.args {
                        match arg {
                            syn::GenericArgument::Lifetime(l) => self.lifetime(Some(l))?,
                            syn::GenericArgument::Type(t) => self.ty(t)?,
                            syn::GenericArgument::AssocType(a) => self.ty(&a.ty)?,
                            _ => {}
                        }
                    }
                }
                syn::PathArguments::Parenthesized(p) => {
                    self.in_fn += 1;
                    for arg in &p.inputs {
                        self.ty(&arg.ty)?;
                    }
                    if let syn::ReturnType::Type(_, t) = &p.output {
                        self.ty(t.as_ref())?;
                    }
                    self.in_fn -= 1;
                }
                syn::PathArguments::None => {}
            }
        }
        Ok(())
    }

    fn lifetime(&mut self, lifetime: Option<&syn::Lifetime>) -> Result<(), String> {
        let Some(lifetime) = lifetime else {
            if self.in_fn > 0 {
                return Ok(());
            }
            return Err("a reference names its lifetime, e.g. `&'a str`".to_owned());
        };
        let name = lifetime.ident.to_string();
        if name == "static" || self.bound.contains(&name) || (name == "_" && self.in_fn > 0) {
            return Ok(());
        }
        if name.len() == 1 && name.as_bytes()[0].is_ascii_lowercase() {
            self.lifetimes.insert(name);
            return Ok(());
        }
        Err(format!(
            "a lifetime is `'static` or a single lowercase letter, e.g. `'a`, not `'{name}`"
        ))
    }
}

pub fn check_format(format: &str, fields: &[FieldSpec]) -> Result<(), TbError> {
    if fields.is_empty() {
        log::error!("`{}` needs a field: {format:?}", kws::FORMAT);
        return MISSING_ATTRIBUTE.into();
    }
    let names = match format_args::named_args(format) {
        Ok(names) => names,
        Err(e) => {
            log::error!("`{}` is not valid: {e}: {format:?}", kws::FORMAT);
            return BAD_OBJECT_ATTRIBUTE.into();
        }
    };
    for name in names {
        if !fields.iter().any(|f| f.name == name) {
            log::error!("`{}` names no field `{name}`: {format:?}", kws::FORMAT);
            return BAD_NAME.into();
        }
    }
    Ok(())
}

pub fn check_deprecated(d: &Deprecated) -> Result<(), TbError> {
    if d.note.trim().is_empty() {
        log::error!("`{}` needs a note, it can't be empty", kws::DEPRECATED);
        return BAD_OBJECT_ATTRIBUTE.into();
    }
    if let Some(since) = &d.since
        && !is_semantic_version(since)
    {
        log::error!(
            "`{}` must be a semantic version, e.g. `1.2.0`: {since}",
            kws::SINCE
        );
        return BAD_OBJECT_ATTRIBUTE.into();
    }
    Ok(())
}

fn is_semantic_version(s: &str) -> bool {
    let number = "(0|[1-9][0-9]*)";
    let pre = "(0|[1-9][0-9]*|[0-9]*[A-Za-z-][0-9A-Za-z-]*)";
    let build = "[0-9A-Za-z-]+";
    Regex::new(&format!(
        r"^{number}\.{number}\.{number}(-{pre}(\.{pre})*)?(\+{build}(\.{build})*)?$"
    ))
    .unwrap()
    .is_match(s)
}

pub fn check_module_name(name: &str) -> Result<(), TbError> {
    if name.is_empty() {
        log::error!("module name cannot be an empty string");
        BAD_NAME.into()
    } else if !casing::is_case(name, Case::Snake) {
        log::error!("module name must be specified in lower_snake_case: {name}");
        BAD_NAME.into()
    } else {
        Ok(())
    }
}

fn get_non_unique_names<'a, I>(iter: I) -> Vec<String>
where
    I: IntoIterator<Item = &'a str>,
{
    let mut ans = HashSet::new();
    let mut hs = HashSet::new();

    for n in iter {
        let lower = n.to_lowercase();
        if hs.contains(&lower) {
            ans.insert(n.to_owned());
        } else {
            hs.insert(lower);
        }
    }

    Vec::from_iter(ans)
}

fn check_name_uniqueness<'a, I>(item_name: &str, iter: I) -> Result<(), TbError>
where
    I: IntoIterator<Item = &'a str>,
{
    let non_unique_names = get_non_unique_names(iter);
    for name in &non_unique_names {
        log::error!("{} names must be unique: {}", item_name, name);
    }
    non_unique_names
        .is_empty()
        .then_some(())
        .ok_or_else(|| NON_UNIQUE_NAME.into())
}

pub fn check_error_name_uniqueness<'a, I>(iter: I) -> Result<(), TbError>
where
    I: IntoIterator<Item = &'a str>,
{
    check_name_uniqueness("error", iter)
}

pub fn check_field_name_uniqueness<'a, I>(iter: I) -> Result<(), TbError>
where
    I: IntoIterator<Item = &'a str>,
{
    check_name_uniqueness("field", iter)
}

pub fn check_category_name_uniqueness<'a, I>(iter: I) -> Result<(), TbError>
where
    I: IntoIterator<Item = &'a str>,
{
    check_name_uniqueness("category", iter)
}

pub fn check_numbers<'a, I>(item_name: &str, iter: I) -> Result<(), TbError>
where
    I: IntoIterator<Item = (usize, &'a str)>,
{
    let mut owners = BTreeMap::new();
    for (n, name) in iter {
        if n > MAX_NUMBER {
            log::error!("{item_name} `{name}` takes the number {n}, above {MAX_NUMBER}");
            return NUMBER_OUT_OF_RANGE.into();
        }
        if let Some(other) = owners.insert(n, name) {
            log::error!("{item_name} numbers must be unique: `{other}` and `{name}` take {n}");
            return NON_UNIQUE_NUMBER.into();
        }
    }
    Ok(())
}

pub fn check_explicit_layout(m: &ModuleSpec) -> Result<(), TbError> {
    if !m.explicit_layout() {
        return Ok(());
    }

    let mut missing = Vec::new();
    if m.repr.is_none() {
        missing.push(format!("`{}`", kws::REPR));
    }
    if m.variant_bits.is_none() {
        missing.push(format!("`{}`", kws::VARIANT_BITS));
    }
    for c in &m.categories {
        if c.number.is_none() {
            missing.push(format!("a `{}` on category `{}`", kws::NUM, c.name));
        }
        for e in c.errors.iter().filter(|e| e.number.is_none()) {
            missing.push(format!(
                "a `{}` on error `{}` of category `{}`",
                kws::NUM,
                e.name,
                c.name
            ));
        }
    }

    for what in &missing {
        log::error!(
            "module `{}`: `{}` needs {what}",
            m.name(),
            kws::EXPLICIT_LAYOUT
        );
    }
    missing
        .is_empty()
        .then_some(())
        .ok_or_else(|| MISSING_ATTRIBUTE.into())
}

pub fn check_io_error(main: &MainSpec, m: &ModuleSpec) -> Result<(), TbError> {
    let mut categories = m.categories.iter().filter(|c| c.io_error());
    let Some(c) = categories.next() else {
        return Ok(());
    };
    if main.no_std() {
        log::error!(
            "category `{}` sets `{}`, which needs `std`, while the root sets `{}`",
            c.name,
            kws::IO_ERROR,
            kws::NO_STD
        );
        return BAD_OBJECT_ATTRIBUTE.into();
    }
    if let Some(other) = categories.next() {
        log::error!(
            "categories `{}` and `{}` of module `{}` both set `{}`",
            c.name,
            other.name,
            m.name(),
            kws::IO_ERROR
        );
        return BAD_OBJECT_ATTRIBUTE.into();
    }
    Ok(())
}

fn check_flat_kinds(m: &ModuleSpec) -> Result<(), TbError> {
    let mut owners = BTreeMap::new();
    let mut unique = true;
    for c in &m.categories {
        for e in &c.errors {
            if let Some(other) = owners.insert(e.name.as_str(), c.name.as_str()) {
                log::error!(
                    "module `{}`: categories `{other}` and `{}` both hold an error `{}`, which needs `{} #false`",
                    m.name(),
                    c.name,
                    e.name,
                    kws::FLAT_KINDS
                );
                unique = false;
            }
        }
    }
    unique.then_some(()).ok_or_else(|| NON_UNIQUE_NAME.into())
}

pub fn check_module_name_uniqueness<'a, I>(iter: I) -> Result<(), TbError>
where
    I: IntoIterator<Item = &'a str>,
{
    check_name_uniqueness("module", iter)
}

pub fn check_wrapped_type_uniqueness<'a, I>(iter: I) -> Result<(), TbError>
where
    I: IntoIterator<Item = &'a str>,
{
    let mut paths = HashSet::new();
    for path in iter {
        if !paths.insert(path) {
            log::error!("a type is wrapped by more than one category: {path}");
            return NON_UNIQUE_NAME.into();
        }
    }
    Ok(())
}

pub fn check_module(m: &ModuleSpec) -> Result<(), TbError> {
    if m.flat_kinds() {
        check_flat_kinds(m)?;
    }
    check_struct_names_collision(m)?;
    check_category_types(m)
}

fn check_rust_ident(ident: &str, desc: &str) -> Result<(), TbError> {
    if syn::parse_str::<syn::Ident>(ident).is_err() {
        log::error!("{desc} is not a Rust identifier: {ident}");
        return BAD_NAME.into();
    }
    Ok(())
}

fn check_category_types(m: &ModuleSpec) -> Result<(), TbError> {
    for c in m.categories.iter().filter(|c| !m.cat_has_category_type(c)) {
        for e in &c.errors {
            if !e.fields.is_empty() || e.format.is_some() {
                log::error!(
                    "error `{}` of category `{}` sets `{}` or `{}`, which need a `{}`",
                    e.name,
                    c.name,
                    kws::FIELD,
                    kws::FORMAT,
                    kws::CATEGORY_TYPE
                );
                return BAD_OBJECT_ATTRIBUTE.into();
            }
        }
    }
    let names: Vec<String> = m
        .category_type_categories()
        .map(|c| c.category_type_name())
        .collect();
    check_name_uniqueness("category type", names.iter().map(|n| n.as_str()))?;
    for c in m.category_type_categories() {
        let name = c.category_type_name();
        check_rust_ident(&name, "category type name")?;
        for (kw, other) in [
            (kws::ERR_NAME, m.err_name()),
            (kws::ERR_KIND_NAME, m.err_kind_name()),
            (kws::ERR_CAT_NAME, m.err_cat_name()),
        ] {
            if name == other {
                log::error!(
                    "category type name of category `{}` equals the module's `{kw}`: {name}",
                    c.name
                );
                return NAME_COLLISION.into();
            }
        }
        let variants: Vec<String> = c.errors.iter().map(|e| e.variant_name()).collect();
        for v in &variants {
            check_rust_ident(v, "category type variant name")?;
        }
        check_name_uniqueness(
            &format!("`{name}` variant"),
            variants.iter().map(|v| v.as_str()),
        )?;
    }
    Ok(())
}

pub fn check_struct_names_collision(m: &ModuleSpec) -> Result<(), TbError> {
    let err_name = m.err_name();
    let err_cat_name = m.err_cat_name();
    let err_kind_name = m.err_kind_name();

    if err_name == err_cat_name {
        log::error!("error name equals error category name: {err_name}");
        return NAME_COLLISION.into();
    } else if err_name == err_kind_name {
        log::error!("error name equals error kind name: {err_name}");
        return NAME_COLLISION.into();
    } else if err_cat_name == err_kind_name {
        log::error!("error category name equals error kind name: {err_cat_name}");
        return NAME_COLLISION.into();
    }
    Ok(())
}
