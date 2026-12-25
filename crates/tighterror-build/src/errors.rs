//! Crate errors.

/**
 * Error category type.
 *
 * See the [category] module for category constants.
 */
#[derive(
    ::core::marker::Copy,
    ::core::clone::Clone,
    ::core::cmp::Eq,
    ::core::cmp::PartialEq,
    ::core::cmp::Ord,
    ::core::cmp::PartialOrd,
    ::core::hash::Hash,
)]
#[repr(transparent)]
pub struct TbErrorCategory(_p::R);

impl TbErrorCategory {
    #[inline]
    const fn new(v: _p::R) -> Self {
        Self(v)
    }

    /// Returns the name of the error category.
    #[inline]
    pub fn name(&self) -> &'static str {
        _cn::A_[self.0 as usize]
    }
}

impl tighterror::Category for TbErrorCategory {
    type R = _p::R;
    const BITS: usize = _p::CAT_BITS;

    #[inline]
    fn name(&self) -> &'static str {
        self.name()
    }
}

impl ::core::fmt::Display for TbErrorCategory {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.pad(self.name())
    }
}

impl ::core::fmt::Debug for TbErrorCategory {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.debug_tuple("TbErrorCategory")
            .field(&_p::Ident(self.name()))
            .finish()
    }
}

/**
 * Error kind type.
 *
 * See the [kind] module for error kind constants.
 */
#[derive(
    ::core::marker::Copy,
    ::core::clone::Clone,
    ::core::cmp::Eq,
    ::core::cmp::PartialEq,
    ::core::cmp::Ord,
    ::core::cmp::PartialOrd,
    ::core::hash::Hash,
)]
#[repr(transparent)]
pub struct TbErrorKind(::core::num::NonZero<_p::R>);

impl TbErrorKind {
    const fn new(cat: TbErrorCategory, variant: _p::R) -> Self {
        Self(::core::num::NonZero::new(cat.0 << _p::VAR_BITS | variant).unwrap())
    }

    #[inline]
    fn category_value(&self) -> _p::R {
        (self.value() & _p::CAT_MASK) >> _p::VAR_BITS
    }

    #[inline]
    fn variant_value(&self) -> _p::R {
        self.value() & _p::VAR_MASK
    }

    /// Returns the error category.
    #[inline]
    pub fn category(&self) -> TbErrorCategory {
        TbErrorCategory::new(self.category_value())
    }

    /// Returns the error kind name.
    #[inline]
    pub fn name(&self) -> &'static str {
        _n::A_[self.category_value() as usize][self.variant_value() as usize]
    }

    #[inline]
    fn display(&self) -> &'static str {
        _d::A_[self.category_value() as usize][self.variant_value() as usize]
    }

    /// Returns the error kind value as the underlying Rust type.
    #[inline]
    pub fn value(&self) -> _p::R {
        self.0.get()
    }

    /// Creates an error kind from a raw value of the underlying Rust type.
    #[inline]
    pub fn from_value(value: _p::R) -> ::core::option::Option<Self> {
        let cat = value >> _p::VAR_BITS;
        let variant = value & _p::VAR_MASK;
        if cat <= _p::CAT_MAX && variant != 0 && variant <= _p::VAR_MAXES[cat as usize] {
            ::core::num::NonZero::new(value).map(Self)
        } else {
            ::core::option::Option::None
        }
    }
}

impl tighterror::Kind for TbErrorKind {
    type R = _p::R;
    type Category = TbErrorCategory;
    const BITS: usize = _p::KIND_BITS;

    #[inline]
    fn category(&self) -> Self::Category {
        self.category()
    }

    #[inline]
    fn name(&self) -> &'static str {
        self.name()
    }

    #[inline]
    fn value(&self) -> Self::R {
        self.value()
    }

    #[inline]
    fn from_value(value: Self::R) -> ::core::option::Option<Self> {
        Self::from_value(value)
    }
}

impl ::core::fmt::Display for TbErrorKind {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.pad(self.name())
    }
}

impl ::core::fmt::Debug for TbErrorKind {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.debug_struct("TbErrorKind")
            .field("cat", &_p::Ident(self.category().name()))
            .field("var", &_p::Ident(self.name()))
            .field("val", &self.0)
            .finish()
    }
}

impl<T> ::core::convert::From<TbErrorKind> for ::core::result::Result<T, TbError> {
    #[inline]
    fn from(v: TbErrorKind) -> Self {
        ::core::result::Result::Err(::core::convert::Into::into(v))
    }
}

/**
 * Error type.
 *
 * See the [kind] module for error kind constants.
 */

#[derive(::core::fmt::Debug)]
#[repr(transparent)]
pub struct TbError(TbErrorKind);

impl TbError {
    /// Returns the error kind.
    #[inline]
    pub fn kind(&self) -> TbErrorKind {
        self.0
    }

    /// Returns the error category.
    #[inline]
    pub fn category(&self) -> TbErrorCategory {
        self.0.category()
    }

    /// Returns the error origin location.
    #[inline]
    pub fn location(&self) -> tighterror::Location {
        tighterror::Location::undefined()
    }
}

impl tighterror::Error for TbError {
    type R = _p::R;
    type Category = TbErrorCategory;
    type Kind = TbErrorKind;

    #[inline]
    fn kind(&self) -> Self::Kind {
        self.kind()
    }

    #[inline]
    fn location(&self) -> tighterror::Location {
        self.location()
    }
}

impl ::core::convert::From<TbErrorKind> for TbError {
    #[inline]
    fn from(kind: TbErrorKind) -> Self {
        Self(kind)
    }
}

impl ::core::fmt::Display for TbError {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.pad(self.kind().display())
    }
}

impl ::core::cmp::PartialEq for TbError {
    /// Checks equality based on the error kind only.
    #[inline]
    fn eq(&self, other: &TbError) -> bool {
        self.0 == other.0
    }
}

impl<T> ::core::convert::From<TbError> for ::core::result::Result<T, TbError> {
    #[inline]
    fn from(err: TbError) -> Self {
        ::core::result::Result::Err(err)
    }
}

impl ::core::error::Error for TbError {}

mod _cn {
    pub const PARSER: &str = "PARSER";
    pub const CODER: &str = "CODER";
    pub static A_: [&str; 2] = [PARSER, CODER];
}

mod _n {
    pub(crate) mod parser {
        pub(crate) const BAD_IDENTIFIER_CHARACTERS: &str = "BAD_IDENTIFIER_CHARACTERS";
        pub(crate) const BAD_IDENTIFIER_CASE: &str = "BAD_IDENTIFIER_CASE";
        pub(crate) const BAD_KDL: &str = "BAD_KDL";
        pub(crate) const BAD_MODULE_IDENTIFIER: &str = "BAD_MODULE_IDENTIFIER";
        pub(crate) const BAD_NAME: &str = "BAD_NAME";
        pub(crate) const BAD_OBJECT_ATTRIBUTE: &str = "BAD_OBJECT_ATTRIBUTE";
        pub(crate) const BAD_SPEC_FILE_EXTENSION: &str = "BAD_SPEC_FILE_EXTENSION";
        pub(crate) const BAD_ROOT_LEVEL_KEYWORD: &str = "BAD_ROOT_LEVEL_KEYWORD";
        pub(crate) const BAD_VALUE_TYPE: &str = "BAD_VALUE_TYPE";
        pub(crate) const EMPTY_IDENTIFIER: &str = "EMPTY_IDENTIFIER";
        pub(crate) const EMPTY_LIST: &str = "EMPTY_LIST";
        pub(crate) const FAILED_TO_OPEN_SPEC_FILE: &str = "FAILED_TO_OPEN_SPEC_FILE";
        pub(crate) const MISSING_ATTRIBUTE: &str = "MISSING_ATTRIBUTE";
        pub(crate) const NON_UNIQUE_NAME: &str = "NON_UNIQUE_NAME";
        pub(crate) const SPEC_FILE_NOT_FOUND: &str = "SPEC_FILE_NOT_FOUND";
        pub(crate) const NAME_COLLISION: &str = "NAME_COLLISION";
        pub(crate) const BAD_ENUM_VALUE: &str = "BAD_ENUM_VALUE";
        pub(crate) const NON_UNIQUE_NUMBER: &str = "NON_UNIQUE_NUMBER";
        pub(crate) const NUMBER_OUT_OF_RANGE: &str = "NUMBER_OUT_OF_RANGE";
        pub static A_: [&str; 20] = [
            "",
            BAD_IDENTIFIER_CHARACTERS,
            BAD_IDENTIFIER_CASE,
            BAD_KDL,
            BAD_MODULE_IDENTIFIER,
            BAD_NAME,
            BAD_OBJECT_ATTRIBUTE,
            BAD_SPEC_FILE_EXTENSION,
            BAD_ROOT_LEVEL_KEYWORD,
            BAD_VALUE_TYPE,
            EMPTY_IDENTIFIER,
            EMPTY_LIST,
            FAILED_TO_OPEN_SPEC_FILE,
            MISSING_ATTRIBUTE,
            NON_UNIQUE_NAME,
            SPEC_FILE_NOT_FOUND,
            NAME_COLLISION,
            BAD_ENUM_VALUE,
            NON_UNIQUE_NUMBER,
            NUMBER_OUT_OF_RANGE,
        ];
    }

    pub(crate) mod coder {
        pub(crate) const CATEGORY_REQUIRED: &str = "CATEGORY_REQUIRED";
        pub(crate) const ERROR_REQUIRED: &str = "ERROR_REQUIRED";
        pub(crate) const FAILED_TO_PARSE_TOKENS: &str = "FAILED_TO_PARSE_TOKENS";
        pub(crate) const FAILED_TO_READ_OUTPUT_FILE: &str = "FAILED_TO_READ_OUTPUT_FILE";
        pub(crate) const FAILED_TO_WRITE_OUTPUT_FILE: &str = "FAILED_TO_WRITE_OUTPUT_FILE";
        pub(crate) const RUSTFMT_FAILED: &str = "RUSTFMT_FAILED";
        pub(crate) const RUSTFMT_NOT_FOUND: &str = "RUSTFMT_NOT_FOUND";
        pub(crate) const TOO_MANY_BITS: &str = "TOO_MANY_BITS";
        pub(crate) const OUTPUT_PATH_NOT_DIRECTORY: &str = "OUTPUT_PATH_NOT_DIRECTORY";
        pub(crate) const OUT_DIR_NOT_SET: &str = "OUT_DIR_NOT_SET";
        pub(crate) const REPR_TOO_NARROW: &str = "REPR_TOO_NARROW";
        pub(crate) const VARIANT_BITS_TOO_NARROW: &str = "VARIANT_BITS_TOO_NARROW";
        pub static A_: [&str; 13] = [
            "",
            CATEGORY_REQUIRED,
            ERROR_REQUIRED,
            FAILED_TO_PARSE_TOKENS,
            FAILED_TO_READ_OUTPUT_FILE,
            FAILED_TO_WRITE_OUTPUT_FILE,
            RUSTFMT_FAILED,
            RUSTFMT_NOT_FOUND,
            TOO_MANY_BITS,
            OUTPUT_PATH_NOT_DIRECTORY,
            OUT_DIR_NOT_SET,
            REPR_TOO_NARROW,
            VARIANT_BITS_TOO_NARROW,
        ];
    }

    pub static A_: [&[&str]; 2] = [&parser::A_, &coder::A_];
}

mod _d {
    pub(crate) mod parser {
        pub(crate) const BAD_IDENTIFIER_CHARACTERS: &str =
            "Identifier contains unsupported characters.";
        pub(crate) const BAD_IDENTIFIER_CASE: &str =
            "Identifier is specified in an unsupported case.";
        pub(crate) const BAD_KDL: &str = "KDL deserialization has failed.";
        pub(crate) const BAD_MODULE_IDENTIFIER: &str = "Identifier is not valid on module-level.";
        pub(crate) const BAD_NAME: &str = "Invalid name.";
        pub(crate) const BAD_OBJECT_ATTRIBUTE: &str = "An object attribute is invalid.";
        pub(crate) const BAD_SPEC_FILE_EXTENSION: &str =
            "Specification filename extension is not supported or is missing.";
        pub(crate) const BAD_ROOT_LEVEL_KEYWORD: &str =
            "Specification contains an invalid root-level keyword.";
        pub(crate) const BAD_VALUE_TYPE: &str = "Specification value type is invalid.";
        pub(crate) const EMPTY_IDENTIFIER: &str = "An identifier cannot be an empty string.";
        pub(crate) const EMPTY_LIST: &str = "Empty list of objects is not allowed.";
        pub(crate) const FAILED_TO_OPEN_SPEC_FILE: &str = "Specification file couldn't be opened.";
        pub(crate) const MISSING_ATTRIBUTE: &str = "Specification lacks a mandatory attribute.";
        pub(crate) const NON_UNIQUE_NAME: &str = "A name is not unique.";
        pub(crate) const SPEC_FILE_NOT_FOUND: &str = "Specification file couldn't be found.";
        pub(crate) const NAME_COLLISION: &str = "Collision of names between different items.";
        pub(crate) const BAD_ENUM_VALUE: &str =
            "Specification value is not one of the allowed values.";
        pub(crate) const NON_UNIQUE_NUMBER: &str = "A number is not unique.";
        pub(crate) const NUMBER_OUT_OF_RANGE: &str = "A number is out of its range.";
        pub static A_: [&str; 20] = [
            "",
            BAD_IDENTIFIER_CHARACTERS,
            BAD_IDENTIFIER_CASE,
            BAD_KDL,
            BAD_MODULE_IDENTIFIER,
            BAD_NAME,
            BAD_OBJECT_ATTRIBUTE,
            BAD_SPEC_FILE_EXTENSION,
            BAD_ROOT_LEVEL_KEYWORD,
            BAD_VALUE_TYPE,
            EMPTY_IDENTIFIER,
            EMPTY_LIST,
            FAILED_TO_OPEN_SPEC_FILE,
            MISSING_ATTRIBUTE,
            NON_UNIQUE_NAME,
            SPEC_FILE_NOT_FOUND,
            NAME_COLLISION,
            BAD_ENUM_VALUE,
            NON_UNIQUE_NUMBER,
            NUMBER_OUT_OF_RANGE,
        ];
    }

    pub(crate) mod coder {
        pub(crate) const CATEGORY_REQUIRED: &str = "At least one category must be defined.";
        pub(crate) const ERROR_REQUIRED: &str = "At least one error must be defined.";
        pub(crate) const FAILED_TO_PARSE_TOKENS: &str = "Generated code tokens couldn't be parsed.";
        pub(crate) const FAILED_TO_READ_OUTPUT_FILE: &str = "Output file couldn't be read.";
        pub(crate) const FAILED_TO_WRITE_OUTPUT_FILE: &str = "Output file couldn't be written.";
        pub(crate) const RUSTFMT_FAILED: &str = "Rustfmt tool exited with an error.";
        pub(crate) const RUSTFMT_NOT_FOUND: &str = "Rustfmt tool isn't found.";
        pub(crate) const TOO_MANY_BITS: &str =
            "The number of required bits exceeds the largest supported type u64.";
        pub(crate) const OUTPUT_PATH_NOT_DIRECTORY: &str = "Output path is not a directory.";
        pub(crate) const OUT_DIR_NOT_SET: &str = "Environment variable OUT_DIR isn't set.";
        pub(crate) const REPR_TOO_NARROW: &str =
            "The underlying type has too few bits for the error kinds.";
        pub(crate) const VARIANT_BITS_TOO_NARROW: &str =
            "The variant bits are too few for the error numbers.";
        pub static A_: [&str; 13] = [
            "",
            CATEGORY_REQUIRED,
            ERROR_REQUIRED,
            FAILED_TO_PARSE_TOKENS,
            FAILED_TO_READ_OUTPUT_FILE,
            FAILED_TO_WRITE_OUTPUT_FILE,
            RUSTFMT_FAILED,
            RUSTFMT_NOT_FOUND,
            TOO_MANY_BITS,
            OUTPUT_PATH_NOT_DIRECTORY,
            OUT_DIR_NOT_SET,
            REPR_TOO_NARROW,
            VARIANT_BITS_TOO_NARROW,
        ];
    }

    pub static A_: [&[&str]; 2] = [&parser::A_, &coder::A_];
}

mod _p {
    pub const CAT_BITS: usize = 1;
    pub const VAR_BITS: usize = 5;
    pub const KIND_BITS: usize = CAT_BITS + VAR_BITS;
    pub type R = u8;
    pub const CAT_MAX: R = 1;
    pub const VAR_MASK: R = R::MAX >> (R::BITS as usize - VAR_BITS);
    pub static VAR_MAXES: [R; 2] = [19, 12];
    pub const CAT_MASK: R = (R::MAX >> (R::BITS as usize - CAT_BITS)) << VAR_BITS;
    const _: () = ::core::assert!(KIND_BITS <= R::BITS as usize);
    const _: () = ::core::assert!(CAT_BITS <= usize::BITS as usize);
    pub(super) struct Ident<'a>(pub(super) &'a str);

    impl ::core::fmt::Debug for Ident<'_> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            f.pad(self.0)
        }
    }
}

/// Error category constants.
pub mod category {
    use super::TbErrorCategory as _C;

    /// Parser errors category.
    pub const PARSER: _C = _C::new(0);

    /// Coder errors category.
    pub const CODER: _C = _C::new(1);
}

/// Error kind constants.
pub mod kind {
    use super::TbErrorKind as _EK;
    use super::category as _c;

    /// Identifier contains unsupported characters.
    pub const BAD_IDENTIFIER_CHARACTERS: _EK = _EK::new(_c::PARSER, 1);

    /// Identifier is specified in an unsupported case.
    pub const BAD_IDENTIFIER_CASE: _EK = _EK::new(_c::PARSER, 2);

    /// KDL deserialization has failed.
    pub const BAD_KDL: _EK = _EK::new(_c::PARSER, 3);

    /// Identifier is not valid on module-level.
    pub const BAD_MODULE_IDENTIFIER: _EK = _EK::new(_c::PARSER, 4);

    /// Invalid name.
    pub const BAD_NAME: _EK = _EK::new(_c::PARSER, 5);

    /// An object attribute is invalid.
    pub const BAD_OBJECT_ATTRIBUTE: _EK = _EK::new(_c::PARSER, 6);

    /// Specification filename extension is not supported or is missing.
    pub const BAD_SPEC_FILE_EXTENSION: _EK = _EK::new(_c::PARSER, 7);

    /// Specification contains an invalid root-level keyword.
    pub const BAD_ROOT_LEVEL_KEYWORD: _EK = _EK::new(_c::PARSER, 8);

    /// Specification value type is invalid.
    pub const BAD_VALUE_TYPE: _EK = _EK::new(_c::PARSER, 9);

    /// An identifier cannot be an empty string.
    pub const EMPTY_IDENTIFIER: _EK = _EK::new(_c::PARSER, 10);

    /// Empty list of objects is not allowed.
    pub const EMPTY_LIST: _EK = _EK::new(_c::PARSER, 11);

    /// Specification file couldn't be opened.
    pub const FAILED_TO_OPEN_SPEC_FILE: _EK = _EK::new(_c::PARSER, 12);

    /// Specification lacks a mandatory attribute.
    pub const MISSING_ATTRIBUTE: _EK = _EK::new(_c::PARSER, 13);

    /// A name is not unique.
    pub const NON_UNIQUE_NAME: _EK = _EK::new(_c::PARSER, 14);

    /// Specification file couldn't be found.
    pub const SPEC_FILE_NOT_FOUND: _EK = _EK::new(_c::PARSER, 15);

    /// Collision of names between different items.
    pub const NAME_COLLISION: _EK = _EK::new(_c::PARSER, 16);

    /// Specification value is not one of the allowed values.
    pub const BAD_ENUM_VALUE: _EK = _EK::new(_c::PARSER, 17);

    /// A number is not unique.
    pub const NON_UNIQUE_NUMBER: _EK = _EK::new(_c::PARSER, 18);

    /// A number is out of its range.
    pub const NUMBER_OUT_OF_RANGE: _EK = _EK::new(_c::PARSER, 19);

    /// At least one category must be defined.
    pub const CATEGORY_REQUIRED: _EK = _EK::new(_c::CODER, 1);

    /// At least one error must be defined.
    pub const ERROR_REQUIRED: _EK = _EK::new(_c::CODER, 2);

    /// Generated code tokens couldn't be parsed.
    pub const FAILED_TO_PARSE_TOKENS: _EK = _EK::new(_c::CODER, 3);

    /// Output file couldn't be read.
    pub const FAILED_TO_READ_OUTPUT_FILE: _EK = _EK::new(_c::CODER, 4);

    /// Output file couldn't be written.
    pub const FAILED_TO_WRITE_OUTPUT_FILE: _EK = _EK::new(_c::CODER, 5);

    /// Rustfmt tool exited with an error.
    pub const RUSTFMT_FAILED: _EK = _EK::new(_c::CODER, 6);

    /// Rustfmt tool isn't found.
    pub const RUSTFMT_NOT_FOUND: _EK = _EK::new(_c::CODER, 7);

    /// The number of required bits exceeds the largest supported type u64.
    pub const TOO_MANY_BITS: _EK = _EK::new(_c::CODER, 8);

    /// Output path is not a directory.
    pub const OUTPUT_PATH_NOT_DIRECTORY: _EK = _EK::new(_c::CODER, 9);

    /// Environment variable OUT_DIR isn't set.
    pub const OUT_DIR_NOT_SET: _EK = _EK::new(_c::CODER, 10);

    /// The underlying type has too few bits for the error kinds.
    pub const REPR_TOO_NARROW: _EK = _EK::new(_c::CODER, 11);

    /// The variant bits are too few for the error numbers.
    pub const VARIANT_BITS_TOO_NARROW: _EK = _EK::new(_c::CODER, 12);
}
