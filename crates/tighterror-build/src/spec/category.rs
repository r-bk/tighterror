use crate::{
    common::casing,
    spec::{
        Deprecated, ErrorSpec, OverridableErrorSpec,
        definitions::{CATEGORY_TYPE_SUFFIX, DEFAULT_IO_ERROR, FIRST_ERROR_NUMBER},
    },
};
use convert_case::Case::{Snake, UpperCamel, UpperSnake};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CategorySpec {
    pub name: String,
    pub oes: OverridableErrorSpec,
    /// Category constant's documentation
    pub doc: Option<String>,
    pub errors: Vec<ErrorSpec>,
    /// The error of another crate that the category wraps
    pub wrapped: Option<WrappedSpec>,
    /// Generate a category type
    pub category_type: Option<bool>,
    /// A custom name for the category type
    pub category_type_name: Option<String>,
    pub number: Option<usize>,
    pub io_error: Option<bool>,
    pub deprecated: Option<Deprecated>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WrappedSpec {
    /// The path of the wrapped Error type
    pub error_type: String,
    /// The path of the wrapped ErrorKind type
    pub kind_type: String,
}

impl CategorySpec {
    pub fn ident_name(&self) -> String {
        casing::convert_case(&self.name, UpperCamel, UpperSnake)
    }

    pub fn module_name(&self) -> String {
        casing::convert_case(&self.name, UpperCamel, Snake)
    }

    pub fn numbered_errors(&self) -> impl Iterator<Item = (usize, &ErrorSpec)> {
        let mut next = FIRST_ERROR_NUMBER;
        self.errors.iter().map(move |e| {
            let n = e.number.unwrap_or(next);
            next = n + 1;
            (n, e)
        })
    }

    pub fn error_number_max(&self) -> usize {
        self.numbered_errors().map(|(n, _)| n).max().unwrap_or(0)
    }

    pub fn has_error_holes(&self) -> bool {
        self.error_number_max() != self.errors.len()
    }

    pub fn io_error(&self) -> bool {
        self.io_error.unwrap_or(DEFAULT_IO_ERROR)
    }

    pub fn is_deprecated(&self) -> bool {
        self.deprecated.is_some()
    }

    pub fn error_deprecated<'a>(&'a self, e: &'a ErrorSpec) -> Option<&'a Deprecated> {
        e.deprecated.as_ref().or(self.deprecated.as_ref())
    }

    pub fn has_deprecations(&self) -> bool {
        self.is_deprecated() || self.errors.iter().any(|e| e.deprecated.is_some())
    }

    pub fn lifetimes(&self) -> Vec<String> {
        let mut lifetimes: Vec<String> = self
            .errors
            .iter()
            .flat_map(|e| &e.fields)
            .flat_map(|f| f.lifetimes.iter().cloned())
            .collect();
        lifetimes.sort();
        lifetimes.dedup();
        lifetimes
    }

    pub fn category_type_name(&self) -> String {
        match self.category_type_name {
            Some(ref n) => n.clone(),
            None => format!("{}{CATEGORY_TYPE_SUFFIX}", self.name),
        }
    }
}
