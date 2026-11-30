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
}

impl ErrorSpec {
    pub fn variant_name(&self) -> String {
        casing::convert_case(&self.name, Case::UpperSnake, Case::UpperCamel)
    }
}
