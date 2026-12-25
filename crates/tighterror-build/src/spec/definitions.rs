pub const STDOUT_PATH: &str = "-";
pub const IMPLICIT_FILENAME: &str = "tighterror.rs";
pub const DEFAULT_MODULE_DOC: &str = "";
pub const DEFAULT_ERROR_STRUCT_DOC: &str =
    "Error type.\n\nSee the [kind] module for error kind constants.";
pub const DEFAULT_ERROR_KIND_STRUCT_DOC: &str =
    "Error kind type.\n\nSee the [kind] module for error kind constants.";
pub const DEFAULT_ERROR_KIND_CONST_DOC: &str = "";
pub const DEFAULT_CATEGORY_STRUCT_DOC: &str =
    "Error category type.\n\nSee the [category] module for category constants.";
pub const DEFAULT_CATEGORY_CONST_DOC: &str = "";
pub const DEFAULT_DOC_FROM_DISPLAY: bool = false;
pub const DEFAULT_TEST: bool = false;
pub const DEFAULT_ERR_INTO_RESULT: bool = true;
pub const DEFAULT_ERR_KIND_INTO_RESULT: bool = true;
pub const DEFAULT_ERROR_TRAIT: bool = true;
pub const DEFAULT_UPDATE_MODE: bool = false;
pub const DEFAULT_NO_STD: bool = false;
pub const DEFAULT_FLAT_KINDS: bool = true;
pub const DEFAULT_SEPARATE_FILES: bool = false;
pub const DEFAULT_CATEGORY_TYPE: bool = false;
pub const DEFAULT_EXPLICIT_LAYOUT: bool = false;
pub const DEFAULT_IO_ERROR: bool = false;
pub const CATEGORY_TYPE_SUFFIX: &str = "Error";
pub const FIRST_ERROR_NUMBER: usize = 1;
pub const FIRST_CATEGORY_NUMBER: usize = 0;
pub const MAX_NUMBER: usize = u16::MAX as usize;
pub const MAX_VARIANT_BITS: usize = u64::BITS as usize;
