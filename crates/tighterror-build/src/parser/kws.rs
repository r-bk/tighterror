pub const SPEC: &str = "spec";
pub const MODULE: &str = "module";
pub const CATEGORY: &str = "category";
pub const ERROR: &str = "error";

pub const OUTPUT: &str = "output";
pub const NO_STD: &str = "no-std";
pub const DOC: &str = "doc";
pub const DISPLAY: &str = "display";
pub const DOC_FROM_DISPLAY: &str = "doc-from-display";
pub const CATEGORY_TYPE: &str = "category-type";
pub const FIELD: &str = "field";
pub const TYPE: &str = "type";
pub const FORMAT: &str = "format";
pub const FLAT_KINDS: &str = "flat-kinds";
pub const ERR_DOC: &str = "err-doc";
pub const ERR_KIND_DOC: &str = "err-kind-doc";
pub const ERR_CAT_DOC: &str = "err-cat-doc";
pub const ERR_NAME: &str = "err-name";
pub const ERR_KIND_NAME: &str = "err-kind-name";
pub const ERR_CAT_NAME: &str = "err-cat-name";
pub const RESULT_FROM_ERR: &str = "result-from-err";
pub const RESULT_FROM_ERR_KIND: &str = "result-from-err-kind";
pub const ERROR_TRAIT: &str = "error-trait";
pub const REPR: &str = "repr";
pub const WRAP_ERROR_TYPE: &str = "wrap-error-type";
pub const WRAP_KIND_TYPE: &str = "wrap-kind-type";
pub const NUM: &str = "num";
pub const VARIANT_BITS: &str = "variant-bits";
pub const EXPLICIT_LAYOUT: &str = "explicit-layout";
pub const IO_ERROR: &str = "io-error";
pub const DEPRECATED: &str = "deprecated";
pub const SINCE: &str = "since";

pub const ALL_KWS: [&str; 32] = [
    SPEC,
    MODULE,
    CATEGORY,
    ERROR,
    OUTPUT,
    NO_STD,
    DOC,
    DISPLAY,
    DOC_FROM_DISPLAY,
    CATEGORY_TYPE,
    FIELD,
    TYPE,
    FORMAT,
    FLAT_KINDS,
    ERR_DOC,
    ERR_KIND_DOC,
    ERR_CAT_DOC,
    ERR_NAME,
    ERR_KIND_NAME,
    ERR_CAT_NAME,
    RESULT_FROM_ERR,
    RESULT_FROM_ERR_KIND,
    ERROR_TRAIT,
    REPR,
    WRAP_ERROR_TYPE,
    WRAP_KIND_TYPE,
    NUM,
    VARIANT_BITS,
    EXPLICIT_LAYOUT,
    IO_ERROR,
    DEPRECATED,
    SINCE,
];

#[inline]
fn contains(arr: &[&str], s: &str) -> bool {
    arr.contains(&s)
}

#[inline]
pub fn is_any_kw(s: &str) -> bool {
    contains(&ALL_KWS, s)
}
