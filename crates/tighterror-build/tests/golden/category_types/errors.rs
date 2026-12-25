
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
        Self(::core::num::NonZero::new(cat.0 << _p::VAR_BITS | variant).unwrap())
    }

    const WRAPPED_BITS: [usize; 1] = [
        <test_wrap_text::errors::ErrorKind as tighterror::Kind>::BITS,
    ];


    #[inline]
    fn wrapped_kind<K>(variant: _p::R) -> ::core::option::Option<K>
    where
        K: tighterror::Kind,
        K::R: ::core::convert::TryFrom<_p::R>,
    {
        <K::R as ::core::convert::TryFrom<_p::R>>::try_from(variant)
            .ok()
            .and_then(K::from_value)
    }


    /// Returns the wrapped error kind of type `K`, or `None` for a kind of another category.
    #[inline]
    pub fn wrapped<K>(&self) -> ::core::option::Option<K>
    where
        Self: tighterror::Wraps<K>,
        K: tighterror::Kind,
        K::R: ::core::convert::TryFrom<_p::R>,
    {
        if self.category() == <Self as tighterror::Wraps<K>>::CATEGORY {
            Self::wrapped_kind(self.variant_value())
        } else {
            ::core::option::Option::None
        }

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
    pub fn category(&self) -> ErrorCategory {
        ErrorCategory::new(self.category_value())
    }


    /// Returns the error kind name.
    #[inline]
    pub fn name(&self) -> &'static str {
        match self.category() {
            category::TEXT => {
                tighterror::Kind::name(
                    &self.wrapped::<test_wrap_text::errors::ErrorKind>().unwrap(),
                )
            }

            _ => _n::A_[self.category_value() as usize][self.variant_value() as usize],
        }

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
        match ErrorCategory::new(cat) {
            category::TEXT => {
                Self::wrapped_kind::<test_wrap_text::errors::ErrorKind>(variant)?;
                ::core::num::NonZero::new(value).map(Self)
            }

            _ => {
                if cat <= _p::CAT_MAX && variant != 0
                    && variant <= _p::VAR_MAXES[cat as usize]
                {
                    ::core::num::NonZero::new(value).map(Self)
                } else {
                    ::core::option::Option::None
                }

            }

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


impl tighterror::Wraps<test_wrap_text::errors::ErrorKind> for ErrorKind {
    const CATEGORY: ErrorCategory = category::TEXT;
}


impl ::core::convert::From<test_wrap_text::errors::ErrorKind> for ErrorKind {
    #[inline]
    fn from(k: test_wrap_text::errors::ErrorKind) -> Self {
        Self::new(category::TEXT, tighterror::Kind::value(&k) as _p::R)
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
        match self.category() {
            category::TEXT => {
                let e = <test_wrap_text::errors::Error as ::core::convert::From<
                    test_wrap_text::errors::ErrorKind,
                >>::from(self.0.wrapped().unwrap());
                ::core::fmt::Display::fmt(&e, f)
            }

            _ => f.pad(self.kind().display()),
        }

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

const _: fn(&test_wrap_text::errors::Error) -> test_wrap_text::errors::ErrorKind = <test_wrap_text::errors::Error as tighterror::Error>::kind;

impl ::core::convert::From<test_wrap_text::errors::Error> for Error {
    #[inline]
    fn from(e: test_wrap_text::errors::Error) -> Self {
        Self(::core::convert::Into::into(tighterror::Error::kind(&e)))
    }

}


/// Error type of the Args category.
#[derive(::core::fmt::Debug)]
#[non_exhaustive]
#[allow(clippy::enum_variant_names)]
pub enum ArgsError {

    /// The command line has an unknown option.
    NoSuchOption {

        /// The unknown option.
        arg: ::std::ffi::OsString,
    },

    /// The options don't go together.
    ConflictingOptions,

    /// An option lacks its value.
    NoValue,

    /// An option takes a number.
    BadNumber {

        /// The option.
        option: &'static str,

        /// The value of the option.
        f: String,

        /// The position of the value.
        index: usize,
    },

    /// The command line has too many arguments.
    TooMany {

        /// The number of arguments.
        count: usize,
    },
}


impl ArgsError {
    /// Returns the error kind.
    #[inline]
    pub fn kind(&self) -> ErrorKind {
        match self {
            Self::NoSuchOption { .. } => kind::NO_SUCH_OPTION,
            Self::ConflictingOptions => kind::CONFLICTING_OPTIONS,
            Self::NoValue => kind::NO_VALUE,
            Self::BadNumber { .. } => kind::BAD_NUMBER,
            Self::TooMany { .. } => kind::TOO_MANY,
        }

    }


    /// Returns the error category.
    #[inline]
    pub fn category(&self) -> ErrorCategory {
        category::ARGS
    }


    /// Returns the error kind name.
    #[inline]
    pub fn name(&self) -> &'static str {
        self.kind().name()
    }

}


impl tighterror::Error for ArgsError {
    type R = _p::R;
    type Category = ErrorCategory;
    type Kind = ErrorKind;

    #[inline]
    fn kind(&self) -> ErrorKind {
        self.kind()
    }

}


impl ::core::fmt::Display for ArgsError {
    #[inline]
    fn fmt(&self, f_: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        match self {
            Self::NoSuchOption { arg } => ::core::write!(f_, "no such option: {arg:?}"),
            Self::BadNumber { option, f, .. } => {
                ::core::write!(f_, "{option} takes a number, not {f:?}")
            }

            _ => f_.pad(self.kind().display()),
        }

    }

}


impl ::core::convert::From<ArgsError> for ErrorKind {
    #[inline]
    fn from(e: ArgsError) -> Self {
        e.kind()
    }

}


impl ::core::convert::From<ArgsError> for Error {
    #[inline]
    fn from(e: ArgsError) -> Self {
        Self(e.kind())
    }

}


impl<T> ::core::convert::From<ArgsError> for ::core::result::Result<T, ArgsError> {
    #[inline]
    fn from(e: ArgsError) -> Self {
        ::core::result::Result::Err(e)
    }

}


impl<T> ::core::convert::From<ArgsError> for ::core::result::Result<T, Error> {
    #[inline]
    fn from(e: ArgsError) -> Self {
        ::core::result::Result::Err(::core::convert::Into::into(e))
    }

}


impl ::core::error::Error for ArgsError {}

/// Error type of the Io category.
#[derive(::core::fmt::Debug)]
#[non_exhaustive]
#[allow(clippy::enum_variant_names)]
pub enum FileError {

    /// The file doesn't exist.
    NoSuchFile,

    /// The kind of the file isn't supported.
    Kind,
}


impl FileError {
    /// Returns the error kind.
    #[inline]
    pub fn kind(&self) -> ErrorKind {
        match self {
            Self::NoSuchFile => kind::NO_SUCH_FILE,
            Self::Kind => kind::KIND,
        }

    }


    /// Returns the error category.
    #[inline]
    pub fn category(&self) -> ErrorCategory {
        category::IO
    }


    /// Returns the error kind name.
    #[inline]
    pub fn name(&self) -> &'static str {
        self.kind().name()
    }

}


impl tighterror::Error for FileError {
    type R = _p::R;
    type Category = ErrorCategory;
    type Kind = ErrorKind;

    #[inline]
    fn kind(&self) -> ErrorKind {
        self.kind()
    }

}


impl ::core::fmt::Display for FileError {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.pad(self.kind().display())
    }

}


impl ::core::convert::From<FileError> for ErrorKind {
    #[inline]
    fn from(e: FileError) -> Self {
        e.kind()
    }

}


impl ::core::convert::From<FileError> for Error {
    #[inline]
    fn from(e: FileError) -> Self {
        Self(e.kind())
    }

}


impl<T> ::core::convert::From<FileError> for ::core::result::Result<T, FileError> {
    #[inline]
    fn from(e: FileError) -> Self {
        ::core::result::Result::Err(e)
    }

}


impl<T> ::core::convert::From<FileError> for ::core::result::Result<T, Error> {
    #[inline]
    fn from(e: FileError) -> Self {
        ::core::result::Result::Err(::core::convert::Into::into(e))
    }

}


impl ::core::error::Error for FileError {}

mod _cn {
    pub const ARGS: &str = "ARGS";
    pub const IO: &str = "IO";
    pub const GENERAL: &str = "GENERAL";
    pub const TEXT: &str = "TEXT";
    pub static A_: [&str; 4] = [ARGS, IO, GENERAL, TEXT];
}

mod _n {
    pub(crate) mod args {
        pub(crate) const NO_SUCH_OPTION: &str = "NO_SUCH_OPTION";
        pub(crate) const CONFLICTING_OPTIONS: &str = "CONFLICTING_OPTIONS";
        pub(crate) const NO_VALUE: &str = "NO_VALUE";
        pub(crate) const BAD_NUMBER: &str = "BAD_NUMBER";
        pub(crate) const TOO_MANY: &str = "TOO_MANY";
        pub static A_: [&str; 6] = [
            "",
            NO_SUCH_OPTION,
            CONFLICTING_OPTIONS,
            NO_VALUE,
            BAD_NUMBER,
            TOO_MANY,
        ];

    }

    pub(crate) mod io {
        pub(crate) const NO_SUCH_FILE: &str = "NO_SUCH_FILE";
        pub(crate) const KIND: &str = "KIND";
        pub static A_: [&str; 3] = ["", NO_SUCH_FILE, KIND];
    }

    pub(crate) mod general {
        pub(crate) const TIMEOUT: &str = "TIMEOUT";
        pub static A_: [&str; 2] = ["", TIMEOUT];
    }

    pub static A_: [&[&str]; 4] = [&args::A_, &io::A_, &general::A_, &[]];
}

mod _d {
    pub(crate) mod args {
        use super::super::_n;
        pub(crate) const NO_SUCH_OPTION: &str = "The command line has an unknown option.";
        pub(crate) const CONFLICTING_OPTIONS: &str = "The options don't go together.";
        const NO_VALUE: &str = _n::args::NO_VALUE;
        pub(crate) const BAD_NUMBER: &str = "An option takes a number.";
        pub(crate) const TOO_MANY: &str = "The command line has too many arguments.";
        pub static A_: [&str; 6] = [
            "",
            NO_SUCH_OPTION,
            CONFLICTING_OPTIONS,
            NO_VALUE,
            BAD_NUMBER,
            TOO_MANY,
        ];

    }

    pub(crate) mod io {
        pub(crate) const NO_SUCH_FILE: &str = "The file doesn't exist.";
        pub(crate) const KIND: &str = "The kind of the file isn't supported.";
        pub static A_: [&str; 3] = ["", NO_SUCH_FILE, KIND];
    }

    pub(crate) mod general {
        pub(crate) const TIMEOUT: &str = "Operation timed out.";
        pub static A_: [&str; 2] = ["", TIMEOUT];
    }

    pub static A_: [&[&str]; 4] = [&args::A_, &io::A_, &general::A_, &[]];
}

mod _p {
    pub const CAT_BITS: usize = 2;
    pub const VAR_BITS: usize = var_bits(3, &super::ErrorKind::WRAPPED_BITS);
    pub const KIND_BITS: usize = CAT_BITS + VAR_BITS;
    pub type R = <::tighterror::Bits<KIND_BITS> as ::tighterror::Repr>::R;
    pub const CAT_MAX: R = 3;
    pub const VAR_MASK: R = R::MAX >> (R::BITS as usize - VAR_BITS);
    pub static VAR_MAXES: [R; 4] = [5, 2, 1, 0];
    pub const CAT_MASK: R = (R::MAX >> (R::BITS as usize - CAT_BITS)) << VAR_BITS;
    const _: () = ::core::assert!(KIND_BITS <= R::BITS as usize);
    const _: () = ::core::assert!(CAT_BITS <= usize::BITS as usize);

    const fn var_bits(own: usize, wrapped: &[usize]) -> usize {
        let mut bits = own;
        let mut i = 0;
        while i < wrapped.len() {
            if wrapped[i] > bits {
                bits = wrapped[i];
            }

            i += 1;
        }

        bits
    }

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

    /// Command line errors category.
    pub const ARGS: _C = _C::new(0);

    /// I/O errors category.
    pub const IO: _C = _C::new(1);

    /// General errors category.
    pub const GENERAL: _C = _C::new(2);

    /// Errors of the text crate.
    pub const TEXT: _C = _C::new(3);
}


/// Error kind constants.
pub mod kind {
    use super::ErrorKind as _EK;
    use super::category as _c;

    /// The command line has an unknown option.
    pub const NO_SUCH_OPTION: _EK = _EK::new(_c::ARGS, 1);

    /// The options don't go together.
    pub const CONFLICTING_OPTIONS: _EK = _EK::new(_c::ARGS, 2);

    /// An option lacks its value.
    pub const NO_VALUE: _EK = _EK::new(_c::ARGS, 3);

    /// An option takes a number.
    pub const BAD_NUMBER: _EK = _EK::new(_c::ARGS, 4);

    /// The command line has too many arguments.
    pub const TOO_MANY: _EK = _EK::new(_c::ARGS, 5);

    /// The file doesn't exist.
    pub const NO_SUCH_FILE: _EK = _EK::new(_c::IO, 1);

    /// The kind of the file isn't supported.
    pub const KIND: _EK = _EK::new(_c::IO, 2);

    /// Operation timed out.
    pub const TIMEOUT: _EK = _EK::new(_c::GENERAL, 1);
}


#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_category_name() {
        use category::*;
        assert_eq!(ARGS.name(), "ARGS");
        assert_eq!(tighterror::Category::name(& ARGS), "ARGS");
        assert_eq!(IO.name(), "IO");
        assert_eq!(tighterror::Category::name(& IO), "IO");
        assert_eq!(GENERAL.name(), "GENERAL");
        assert_eq!(tighterror::Category::name(& GENERAL), "GENERAL");
        assert_eq!(TEXT.name(), "TEXT");
        assert_eq!(tighterror::Category::name(& TEXT), "TEXT")
    }


    #[test]
    fn test_category_display() {
        use category::*;
        assert_eq!(format!("{}", ARGS), "ARGS");
        assert_eq!(format!("{}", IO), "IO");
        assert_eq!(format!("{}", GENERAL), "GENERAL");
        assert_eq!(format!("{}", TEXT), "TEXT");
    }


    #[test]
    fn test_category_uniqueness() {
        use category::*;
        use ::std::collections::HashSet;
        let cats: [ErrorCategory; 4] = [ARGS, IO, GENERAL, TEXT];
        let set: HashSet<ErrorCategory> = cats.iter().copied().collect();
        assert_eq!(set.len(), 4);
    }


    #[test]
    fn test_category_values() {
        use category::*;
        let cats: [ErrorCategory; 4] = [ARGS, IO, GENERAL, TEXT];
        for c in cats {
            assert!(c.0 <= 3);
        }

    }


    #[test]
    fn test_err_kind_name() {
        use kind::*;
        assert_eq!(NO_SUCH_OPTION.name(), "NO_SUCH_OPTION");
        assert_eq!(tighterror::Kind::name(& NO_SUCH_OPTION), "NO_SUCH_OPTION");
        assert_eq!(CONFLICTING_OPTIONS.name(), "CONFLICTING_OPTIONS");
        assert_eq!(tighterror::Kind::name(& CONFLICTING_OPTIONS), "CONFLICTING_OPTIONS");
        assert_eq!(NO_VALUE.name(), "NO_VALUE");
        assert_eq!(tighterror::Kind::name(& NO_VALUE), "NO_VALUE");
        assert_eq!(BAD_NUMBER.name(), "BAD_NUMBER");
        assert_eq!(tighterror::Kind::name(& BAD_NUMBER), "BAD_NUMBER");
        assert_eq!(TOO_MANY.name(), "TOO_MANY");
        assert_eq!(tighterror::Kind::name(& TOO_MANY), "TOO_MANY");
        assert_eq!(NO_SUCH_FILE.name(), "NO_SUCH_FILE");
        assert_eq!(tighterror::Kind::name(& NO_SUCH_FILE), "NO_SUCH_FILE");
        assert_eq!(KIND.name(), "KIND");
        assert_eq!(tighterror::Kind::name(& KIND), "KIND");
        assert_eq!(TIMEOUT.name(), "TIMEOUT");
        assert_eq!(tighterror::Kind::name(& TIMEOUT), "TIMEOUT");
    }


    #[test]
    fn test_err_kind_display() {
        use kind::*;
        assert_eq!(format!("{}", NO_SUCH_OPTION), "NO_SUCH_OPTION");
        assert_eq!(format!("{}", CONFLICTING_OPTIONS), "CONFLICTING_OPTIONS");
        assert_eq!(format!("{}", NO_VALUE), "NO_VALUE");
        assert_eq!(format!("{}", BAD_NUMBER), "BAD_NUMBER");
        assert_eq!(format!("{}", TOO_MANY), "TOO_MANY");
        assert_eq!(format!("{}", NO_SUCH_FILE), "NO_SUCH_FILE");
        assert_eq!(format!("{}", KIND), "KIND");
        assert_eq!(format!("{}", TIMEOUT), "TIMEOUT");
    }


    #[test]
    fn test_err_kind_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [ErrorKind; 8] = [
            NO_SUCH_OPTION,
            CONFLICTING_OPTIONS,
            NO_VALUE,
            BAD_NUMBER,
            TOO_MANY,
            NO_SUCH_FILE,
            KIND,
            TIMEOUT,
        ];

        let set: HashSet<ErrorKind> = errs.iter().copied().collect();
        assert_eq!(set.len(), 8);
    }


    #[test]
    fn test_err_kind_value_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [ErrorKind; 8] = [
            NO_SUCH_OPTION,
            CONFLICTING_OPTIONS,
            NO_VALUE,
            BAD_NUMBER,
            TOO_MANY,
            NO_SUCH_FILE,
            KIND,
            TIMEOUT,
        ];

        let set: HashSet<_p::R> = errs.iter().map(|ec| ec.value()).collect();
        assert_eq!(set.len(), 8);
    }


    #[test]
    fn test_err_kind_category() {
        use kind::*;
        assert_eq!(NO_SUCH_OPTION.category(), category::ARGS);
        assert_eq!(CONFLICTING_OPTIONS.category(), category::ARGS);
        assert_eq!(NO_VALUE.category(), category::ARGS);
        assert_eq!(BAD_NUMBER.category(), category::ARGS);
        assert_eq!(TOO_MANY.category(), category::ARGS);
        assert_eq!(NO_SUCH_FILE.category(), category::IO);
        assert_eq!(KIND.category(), category::IO);
        assert_eq!(TIMEOUT.category(), category::GENERAL);
    }


    #[test]
    fn test_err_kind_from_value() {
        use kind::*;
        assert_eq!(
            ErrorKind::from_value(NO_SUCH_OPTION.value()).unwrap(), NO_SUCH_OPTION
        );
        assert_eq!(
            ErrorKind::from_value(CONFLICTING_OPTIONS.value()).unwrap(),
            CONFLICTING_OPTIONS
        );
        assert_eq!(ErrorKind::from_value(NO_VALUE.value()).unwrap(), NO_VALUE);
        assert_eq!(ErrorKind::from_value(BAD_NUMBER.value()).unwrap(), BAD_NUMBER);
        assert_eq!(ErrorKind::from_value(TOO_MANY.value()).unwrap(), TOO_MANY);
        assert_eq!(ErrorKind::from_value(NO_SUCH_FILE.value()).unwrap(), NO_SUCH_FILE);
        assert_eq!(ErrorKind::from_value(KIND.value()).unwrap(), KIND);
        assert_eq!(ErrorKind::from_value(TIMEOUT.value()).unwrap(), TIMEOUT);
    }


    #[test]
    fn test_err_display() {
        use kind::*;
        assert_eq!(
            format!("{}", Error::from(NO_SUCH_OPTION)),
            "The command line has an unknown option."
        );
        assert_eq!(
            format!("{}", Error::from(CONFLICTING_OPTIONS)),
            "The options don't go together."
        );
        assert_eq!(format!("{}", Error::from(NO_VALUE)), "NO_VALUE");
        assert_eq!(format!("{}", Error::from(BAD_NUMBER)), "An option takes a number.");
        assert_eq!(
            format!("{}", Error::from(TOO_MANY)),
            "The command line has too many arguments."
        );
        assert_eq!(format!("{}", Error::from(NO_SUCH_FILE)), "The file doesn't exist.");
        assert_eq!(
            format!("{}", Error::from(KIND)), "The kind of the file isn't supported."
        );
        assert_eq!(format!("{}", Error::from(TIMEOUT)), "Operation timed out.");
    }


    #[test]
    fn test_category_types() {
        assert_eq!(ArgsError::ConflictingOptions.kind(), kind::CONFLICTING_OPTIONS);
        assert_eq!(ArgsError::ConflictingOptions.category(), category::ARGS);
        assert_eq!(ArgsError::ConflictingOptions.name(), "CONFLICTING_OPTIONS");
        assert_eq!(
            ErrorKind::from(ArgsError::ConflictingOptions), kind::CONFLICTING_OPTIONS
        );
        assert_eq!(
            Error::from(ArgsError::ConflictingOptions).kind(), kind::CONFLICTING_OPTIONS
        );
        assert_eq!(ArgsError::NoValue.kind(), kind::NO_VALUE);
        assert_eq!(ArgsError::NoValue.category(), category::ARGS);
        assert_eq!(ArgsError::NoValue.name(), "NO_VALUE");
        assert_eq!(ErrorKind::from(ArgsError::NoValue), kind::NO_VALUE);
        assert_eq!(Error::from(ArgsError::NoValue).kind(), kind::NO_VALUE);
        assert_eq!(FileError::NoSuchFile.kind(), kind::NO_SUCH_FILE);
        assert_eq!(FileError::NoSuchFile.category(), category::IO);
        assert_eq!(FileError::NoSuchFile.name(), "NO_SUCH_FILE");
        assert_eq!(ErrorKind::from(FileError::NoSuchFile), kind::NO_SUCH_FILE);
        assert_eq!(Error::from(FileError::NoSuchFile).kind(), kind::NO_SUCH_FILE);
        assert_eq!(FileError::Kind.kind(), kind::KIND);
        assert_eq!(FileError::Kind.category(), category::IO);
        assert_eq!(FileError::Kind.name(), "KIND");
        assert_eq!(ErrorKind::from(FileError::Kind), kind::KIND);
        assert_eq!(Error::from(FileError::Kind).kind(), kind::KIND);
    }


    #[test]
    fn test_category_types_display() {
        assert_eq!(
            format!("{}", ArgsError::ConflictingOptions),
            "The options don't go together."
        );
        assert_eq!(format!("{}", ArgsError::NoValue), "NO_VALUE");
        assert_eq!(format!("{}", FileError::NoSuchFile), "The file doesn't exist.");
        assert_eq!(
            format!("{}", FileError::Kind), "The kind of the file isn't supported."
        );
    }

}

