use crate::{
    coder::idents,
    common::casing,
    errors::{TbError, kind::*},
    parser::kws,
    spec::ModuleSpec,
};
use convert_case::Case;
use regex::Regex;
use std::collections::HashSet;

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

pub fn check_category_name_uniqueness<'a, I>(iter: I) -> Result<(), TbError>
where
    I: IntoIterator<Item = &'a str>,
{
    check_name_uniqueness("category", iter)
}

pub fn check_module_error_name_uniqueness<'a, I>(iter: I) -> Result<(), TbError>
where
    I: IntoIterator<Item = &'a str>,
{
    check_name_uniqueness("flat-kinds module error", iter)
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
        check_module_error_name_uniqueness(m.errors_iter().map(|e| e.name.as_str()))?;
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
