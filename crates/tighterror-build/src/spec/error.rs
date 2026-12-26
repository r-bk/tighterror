use super::Deprecated;
use crate::common::casing;
use convert_case::Case;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OverridableErrorSpec {
    pub doc_from_display: Option<bool>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ErrorSpec {
    pub name: String,
    pub display: Option<String>,
    pub doc: Option<String>,
    pub oes: OverridableErrorSpec,
    pub fields: Vec<FieldSpec>,
    pub format: Option<String>,
    pub number: Option<usize>,
    pub deprecated: Option<Deprecated>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FieldSpec {
    pub name: String,
    pub ty: String,
    pub lifetimes: Vec<String>,
    pub doc: Option<String>,
}

impl ErrorSpec {
    pub fn variant_name(&self) -> String {
        casing::convert_case(&self.name, Case::UpperSnake, Case::UpperCamel)
    }
}
