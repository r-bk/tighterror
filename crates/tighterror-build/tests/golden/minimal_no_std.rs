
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
    ::core::hash::Hash
)]

#[repr(transparent)]
pub struct ErrorCategory(_p::R);

impl ErrorCategory {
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


impl tighterror::Category for ErrorCategory {
    type R = _p::R;
    const BITS: usize = _p::CAT_BITS;

    #[inline]
    fn name(&self) -> &'static str {
        self.name()
    }

}


impl ::core::fmt::Display for ErrorCategory {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.pad(self.name())
    }

}


impl ::core::fmt::Debug for ErrorCategory {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.debug_tuple("ErrorCategory").field(&_p::Ident(self.name())).finish()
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
    ::core::hash::Hash
)]

#[repr(transparent)]
pub struct ErrorKind(::core::num::NonZero<_p::R>);

impl ErrorKind {
    const fn new(cat: ErrorCategory, variant: _p::R) -> Self {
        ::core::assert!(cat.0 == _p::CAT_MAX);
        Self(::core::num::NonZero::new(variant).unwrap())
    }


    #[inline]
    fn category_value(&self) -> _p::R {
        _p::CAT_MAX
    }


    #[inline]
    fn variant_value(&self) -> _p::R {
        self.value() & _p::VAR_MASK
    }


    /// Returns the error category.
    #[inline]
    pub fn category(&self) -> ErrorCategory {
        ErrorCategory::new(self.category_value())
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
        if value <= _p::VAR_MAXES[0] {
            ::core::num::NonZero::new(value).map(Self)
        } else {
            ::core::option::Option::None
        }

    }

}


impl tighterror::Kind for ErrorKind {
    type R = _p::R;
    type Category = ErrorCategory;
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


impl ::core::fmt::Display for ErrorKind {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.pad(self.name())
    }

}


impl ::core::fmt::Debug for ErrorKind {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.debug_struct("ErrorKind")
            .field("cat", &_p::Ident(self.category().name()))
            .field("var", &_p::Ident(self.name()))
            .field("val", &self.0)
            .finish()
    }

}


impl<T> ::core::convert::From<ErrorKind> for ::core::result::Result<T, Error> {
    #[inline]
    fn from(v: ErrorKind) -> Self {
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
pub struct Error(ErrorKind);

impl Error {
    /// Returns the error kind.
    #[inline]
    pub fn kind(&self) -> ErrorKind {
        self.0
    }


    /// Returns the error category.
    #[inline]
    pub fn category(&self) -> ErrorCategory {
        self.0.category()
    }


    /// Returns the error origin location.
    #[inline]
    pub fn location(&self) -> tighterror::Location {
        tighterror::Location::undefined()
    }

}


impl tighterror::Error for Error {
    type R = _p::R;
    type Category = ErrorCategory;
    type Kind = ErrorKind;

    #[inline]
    fn kind(&self) -> Self::Kind {
        self.kind()
    }


    #[inline]
    fn location(&self) -> tighterror::Location {
        self.location()
    }

}


impl ::core::convert::From<ErrorKind> for Error {
    #[inline]
    fn from(kind: ErrorKind) -> Self {
        Self(kind)
    }

}


impl ::core::fmt::Display for Error {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.pad(self.kind().display())
    }

}


impl ::core::cmp::PartialEq for Error {
    /// Checks equality based on the error kind only.
    #[inline]
    fn eq(&self, other: &Error) -> bool {
        self.0 == other.0
    }

}


impl<T> ::core::convert::From<Error> for ::core::result::Result<T, Error> {
    #[inline]
    fn from(err: Error) -> Self {
        ::core::result::Result::Err(err)
    }

}


impl ::core::error::Error for Error {}

/// Error type of the General category.
#[derive(::core::fmt::Debug)]
#[non_exhaustive]
#[allow(clippy::enum_variant_names)]
pub enum GeneralError {
    BadFile,
    BadArg,
    IoError { code: i32 },
}


impl GeneralError {
    /// Returns the error kind.
    #[inline]
    pub fn kind(&self) -> ErrorKind {
        match self {
            Self::BadFile => kind::BAD_FILE,
            Self::BadArg => kind::BAD_ARG,
            Self::IoError { .. } => kind::IO_ERROR,
        }

    }


    /// Returns the error category.
    #[inline]
    pub fn category(&self) -> ErrorCategory {
        category::GENERAL
    }


    /// Returns the error kind name.
    #[inline]
    pub fn name(&self) -> &'static str {
        self.kind().name()
    }

}


impl tighterror::Error for GeneralError {
    type R = _p::R;
    type Category = ErrorCategory;
    type Kind = ErrorKind;

    #[inline]
    fn kind(&self) -> ErrorKind {
        self.kind()
    }

}


impl ::core::fmt::Display for GeneralError {
    #[inline]
    fn fmt(&self, f_: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        match self {
            Self::IoError { code } => ::core::write!(f_, "I/O error {code}"),
            _ => f_.pad(self.kind().display()),
        }

    }

}


impl ::core::convert::From<GeneralError> for ErrorKind {
    #[inline]
    fn from(e: GeneralError) -> Self {
        e.kind()
    }

}


impl ::core::convert::From<GeneralError> for Error {
    #[inline]
    fn from(e: GeneralError) -> Self {
        Self(e.kind())
    }

}


impl<T> ::core::convert::From<GeneralError> for ::core::result::Result<T, GeneralError> {
    #[inline]
    fn from(e: GeneralError) -> Self {
        ::core::result::Result::Err(e)
    }

}


impl<T> ::core::convert::From<GeneralError> for ::core::result::Result<T, Error> {
    #[inline]
    fn from(e: GeneralError) -> Self {
        ::core::result::Result::Err(::core::convert::Into::into(e))
    }

}


impl ::core::error::Error for GeneralError {}

mod _cn {
    pub const GENERAL: &str = "GENERAL";
    pub static A_: [&str; 1] = [GENERAL];
}

mod _n {
    pub(crate) mod general {
        pub(crate) const BAD_FILE: &str = "BAD_FILE";
        pub(crate) const BAD_ARG: &str = "BAD_ARG";
        pub(crate) const IO_ERROR: &str = "IO_ERROR";
        pub static A_: [&str; 4] = ["", BAD_FILE, BAD_ARG, IO_ERROR];
    }

    pub static A_: [&[&str]; 1] = [&general::A_];
}

mod _d {
    pub(crate) mod general {
        use super::super::_n;
        const BAD_FILE: &str = _n::general::BAD_FILE;
        const BAD_ARG: &str = _n::general::BAD_ARG;
        const IO_ERROR: &str = _n::general::IO_ERROR;
        pub static A_: [&str; 4] = ["", BAD_FILE, BAD_ARG, IO_ERROR];
    }

    pub static A_: [&[&str]; 1] = [&general::A_];
}

mod _p {
    pub const CAT_BITS: usize = 0;
    pub const VAR_BITS: usize = 2;
    pub const KIND_BITS: usize = CAT_BITS + VAR_BITS;
    pub type R = u8;
    pub const CAT_MAX: R = 0;
    pub const VAR_MASK: R = R::MAX >> (R::BITS as usize - VAR_BITS);
    pub static VAR_MAXES: [R; 1] = [3];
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
    use super::ErrorCategory as _C;
    pub const GENERAL: _C = _C::new(0);
}


/// Error kind constants.
pub mod kind {
    use super::ErrorKind as _EK;
    use super::category as _c;
    pub const BAD_FILE: _EK = _EK::new(_c::GENERAL, 1);
    pub const BAD_ARG: _EK = _EK::new(_c::GENERAL, 2);
    pub const IO_ERROR: _EK = _EK::new(_c::GENERAL, 3);
}


#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_category_name() {
        use category::*;
        assert_eq!(GENERAL.name(), "GENERAL");
        assert_eq!(tighterror::Category::name(& GENERAL), "GENERAL")
    }


    #[test]
    fn test_category_values() {
        use category::*;
        let cats: [ErrorCategory; 1] = [GENERAL];
        for c in cats {
            assert!(c.0 == 0);
        }

    }


    #[test]
    fn test_err_kind_name() {
        use kind::*;
        assert_eq!(BAD_FILE.name(), "BAD_FILE");
        assert_eq!(tighterror::Kind::name(& BAD_FILE), "BAD_FILE");
        assert_eq!(BAD_ARG.name(), "BAD_ARG");
        assert_eq!(tighterror::Kind::name(& BAD_ARG), "BAD_ARG");
        assert_eq!(IO_ERROR.name(), "IO_ERROR");
        assert_eq!(tighterror::Kind::name(& IO_ERROR), "IO_ERROR");
    }


    #[test]
    fn test_err_kind_category() {
        use kind::*;
        assert_eq!(BAD_FILE.category(), category::GENERAL);
        assert_eq!(BAD_ARG.category(), category::GENERAL);
        assert_eq!(IO_ERROR.category(), category::GENERAL);
    }


    #[test]
    fn test_err_kind_from_value() {
        use kind::*;
        assert_eq!(ErrorKind::from_value(BAD_FILE.value()).unwrap(), BAD_FILE);
        assert_eq!(ErrorKind::from_value(BAD_ARG.value()).unwrap(), BAD_ARG);
        assert_eq!(ErrorKind::from_value(IO_ERROR.value()).unwrap(), IO_ERROR);
    }


    #[test]
    fn test_category_types() {
        assert_eq!(GeneralError::BadFile.kind(), kind::BAD_FILE);
        assert_eq!(GeneralError::BadFile.category(), category::GENERAL);
        assert_eq!(GeneralError::BadFile.name(), "BAD_FILE");
        assert_eq!(ErrorKind::from(GeneralError::BadFile), kind::BAD_FILE);
        assert_eq!(Error::from(GeneralError::BadFile).kind(), kind::BAD_FILE);
        assert_eq!(GeneralError::BadArg.kind(), kind::BAD_ARG);
        assert_eq!(GeneralError::BadArg.category(), category::GENERAL);
        assert_eq!(GeneralError::BadArg.name(), "BAD_ARG");
        assert_eq!(ErrorKind::from(GeneralError::BadArg), kind::BAD_ARG);
        assert_eq!(Error::from(GeneralError::BadArg).kind(), kind::BAD_ARG);
    }

}

