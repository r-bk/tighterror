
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

/// Error type of the Parser category.
#[derive(::core::fmt::Debug)]
#[non_exhaustive]
#[allow(clippy::enum_variant_names)]
pub enum ParserError<'a> {

    #[deprecated(note = "use INVALID_TOKEN instead")]
    /**
 * The parser decoded a bad token.
 * The input is not valid.
 */
    BadToken { token: &'a str },
    InvalidToken,

    #[deprecated(
        since = "1.2.0",
        note = "the queue has no limit anymore, so none of the functions return it"
    )]
    /// The queue is full.
    QueueFull,
}


#[allow(deprecated)]
impl<'a> ParserError<'a> {
    /// Returns the error kind.
    #[inline]
    pub fn kind(&self) -> ErrorKind {
        match self {
            Self::BadToken { .. } => kind::BAD_TOKEN,
            Self::InvalidToken => kind::INVALID_TOKEN,
            Self::QueueFull => kind::QUEUE_FULL,
        }

    }


    /// Returns the error category.
    #[inline]
    pub fn category(&self) -> ErrorCategory {
        category::PARSER
    }


    /// Returns the error kind name.
    #[inline]
    pub fn name(&self) -> &'static str {
        self.kind().name()
    }

}


impl<'a> tighterror::Error for ParserError<'a> {
    type R = _p::R;
    type Category = ErrorCategory;
    type Kind = ErrorKind;

    #[inline]
    fn kind(&self) -> ErrorKind {
        self.kind()
    }

}


#[allow(deprecated)]
impl<'a> ::core::fmt::Display for ParserError<'a> {
    #[inline]
    fn fmt(&self, f_: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        match self {
            Self::BadToken { token } => ::core::write!(f_, "invalid token {token:?}"),
            _ => f_.pad(self.kind().display()),
        }

    }

}


impl<'a> ::core::convert::From<ParserError<'a>> for ErrorKind {
    #[inline]
    fn from(e: ParserError<'a>) -> Self {
        e.kind()
    }

}


impl<'a> ::core::convert::From<ParserError<'a>> for Error {
    #[inline]
    fn from(e: ParserError<'a>) -> Self {
        Self(e.kind())
    }

}


impl<'a, T> ::core::convert::From<ParserError<'a>>
for ::core::result::Result<T, ParserError<'a>> {

    #[inline]
    fn from(e: ParserError<'a>) -> Self {
        ::core::result::Result::Err(e)
    }

}


impl<'a, T> ::core::convert::From<ParserError<'a>> for ::core::result::Result<T, Error> {
    #[inline]
    fn from(e: ParserError<'a>) -> Self {
        ::core::result::Result::Err(::core::convert::Into::into(e))
    }

}


impl<'a> ::core::error::Error for ParserError<'a> {}

/// Error type of the Net category.
#[derive(::core::fmt::Debug)]
#[non_exhaustive]
#[allow(clippy::enum_variant_names)]
#[deprecated(since = "1.3.0", note = "use the errors of Io instead")]
pub enum NetError {
    NoRoute,

    #[deprecated(note = "use TIMEOUT instead")]
    SlowHost,
}


#[allow(deprecated)]
impl NetError {
    /// Returns the error kind.
    #[inline]
    pub fn kind(&self) -> ErrorKind {
        match self {
            Self::NoRoute => kind::NO_ROUTE,
            Self::SlowHost => kind::SLOW_HOST,
        }

    }


    /// Returns the error category.
    #[inline]
    pub fn category(&self) -> ErrorCategory {
        category::NET
    }


    /// Returns the error kind name.
    #[inline]
    pub fn name(&self) -> &'static str {
        self.kind().name()
    }

}


#[allow(deprecated)]
impl tighterror::Error for NetError {
    type R = _p::R;
    type Category = ErrorCategory;
    type Kind = ErrorKind;

    #[inline]
    fn kind(&self) -> ErrorKind {
        self.kind()
    }

}


#[allow(deprecated)]
impl ::core::fmt::Display for NetError {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.pad(self.kind().display())
    }

}


#[allow(deprecated)]
impl ::core::convert::From<NetError> for ErrorKind {
    #[inline]
    fn from(e: NetError) -> Self {
        e.kind()
    }

}


#[allow(deprecated)]
impl ::core::convert::From<NetError> for Error {
    #[inline]
    fn from(e: NetError) -> Self {
        Self(e.kind())
    }

}


#[allow(deprecated)]
impl<T> ::core::convert::From<NetError> for ::core::result::Result<T, NetError> {
    #[inline]
    fn from(e: NetError) -> Self {
        ::core::result::Result::Err(e)
    }

}


#[allow(deprecated)]
impl<T> ::core::convert::From<NetError> for ::core::result::Result<T, Error> {
    #[inline]
    fn from(e: NetError) -> Self {
        ::core::result::Result::Err(::core::convert::Into::into(e))
    }

}


#[allow(deprecated)]
impl ::core::error::Error for NetError {}

mod _cn {
    pub const PARSER: &str = "PARSER";
    pub const NET: &str = "NET";
    pub const IO: &str = "IO";
    pub static A_: [&str; 3] = [PARSER, NET, IO];
}

mod _n {
    pub(crate) mod parser {
        pub(crate) const BAD_TOKEN: &str = "BAD_TOKEN";
        pub(crate) const INVALID_TOKEN: &str = "INVALID_TOKEN";
        pub(crate) const QUEUE_FULL: &str = "QUEUE_FULL";
        pub static A_: [&str; 4] = ["", BAD_TOKEN, INVALID_TOKEN, QUEUE_FULL];
    }

    pub(crate) mod net {
        pub(crate) const NO_ROUTE: &str = "NO_ROUTE";
        pub(crate) const SLOW_HOST: &str = "SLOW_HOST";
        pub static A_: [&str; 3] = ["", NO_ROUTE, SLOW_HOST];
    }

    pub(crate) mod io {
        pub(crate) const NOT_FOUND: &str = "NOT_FOUND";
        pub(crate) const TIMEOUT: &str = "TIMEOUT";
        pub static A_: [&str; 3] = ["", NOT_FOUND, TIMEOUT];
    }

    pub static A_: [&[&str]; 3] = [&parser::A_, &net::A_, &io::A_];
}

mod _d {
    pub(crate) mod parser {
        use super::super::_n;
        pub(crate) const BAD_TOKEN: &str = "Decoded an invalid token.";
        const INVALID_TOKEN: &str = _n::parser::INVALID_TOKEN;
        const QUEUE_FULL: &str = _n::parser::QUEUE_FULL;
        pub static A_: [&str; 4] = ["", BAD_TOKEN, INVALID_TOKEN, QUEUE_FULL];
    }

    pub(crate) mod net {
        use super::super::_n;
        pub(crate) const NO_ROUTE: &str = "There is no route to the host.";
        const SLOW_HOST: &str = _n::net::SLOW_HOST;
        pub static A_: [&str; 3] = ["", NO_ROUTE, SLOW_HOST];
    }

    pub(crate) mod io {
        use super::super::_n;
        const NOT_FOUND: &str = _n::io::NOT_FOUND;
        const TIMEOUT: &str = _n::io::TIMEOUT;
        pub static A_: [&str; 3] = ["", NOT_FOUND, TIMEOUT];
    }

    pub static A_: [&[&str]; 3] = [&parser::A_, &net::A_, &io::A_];
}

mod _p {
    pub const CAT_BITS: usize = 2;
    pub const VAR_BITS: usize = 2;
    pub const KIND_BITS: usize = CAT_BITS + VAR_BITS;
    pub type R = u8;
    pub const CAT_MAX: R = 2;
    pub const VAR_MASK: R = R::MAX >> (R::BITS as usize - VAR_BITS);
    pub static VAR_MAXES: [R; 3] = [3, 2, 2];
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
#[allow(deprecated)]
pub mod category {
    use super::ErrorCategory as _C;
    pub const PARSER: _C = _C::new(0);

    #[deprecated(since = "1.3.0", note = "use the errors of Io instead")]
    /**
 * Network errors.
 * The I/O errors replace them.
 */
    pub const NET: _C = _C::new(1);
    pub const IO: _C = _C::new(2);
}


/// Error kind constants.
#[allow(deprecated)]
pub mod kind {
    use super::ErrorKind as _EK;
    use super::category as _c;

    #[deprecated(note = "use INVALID_TOKEN instead")]
    /**
 * The parser decoded a bad token.
 * The input is not valid.
 */
    pub const BAD_TOKEN: _EK = _EK::new(_c::PARSER, 1);
    pub const INVALID_TOKEN: _EK = _EK::new(_c::PARSER, 2);

    #[deprecated(
        since = "1.2.0",
        note = "the queue has no limit anymore, so none of the functions return it"
    )]
    /// The queue is full.
    pub const QUEUE_FULL: _EK = _EK::new(_c::PARSER, 3);

    #[deprecated(since = "1.3.0", note = "use the errors of Io instead")]
    pub const NO_ROUTE: _EK = _EK::new(_c::NET, 1);

    #[deprecated(note = "use TIMEOUT instead")]
    pub const SLOW_HOST: _EK = _EK::new(_c::NET, 2);
    pub const NOT_FOUND: _EK = _EK::new(_c::IO, 1);
    pub const TIMEOUT: _EK = _EK::new(_c::IO, 2);
}


#[cfg(test)]
#[allow(deprecated)]
mod test {
    use super::*;

    #[test]
    fn test_category_name() {
        use category::*;
        assert_eq!(PARSER.name(), "PARSER");
        assert_eq!(tighterror::Category::name(& PARSER), "PARSER");
        assert_eq!(NET.name(), "NET");
        assert_eq!(tighterror::Category::name(& NET), "NET");
        assert_eq!(IO.name(), "IO");
        assert_eq!(tighterror::Category::name(& IO), "IO")
    }


    #[test]
    fn test_category_display() {
        use category::*;
        assert_eq!(format!("{}", PARSER), "PARSER");
        assert_eq!(format!("{}", NET), "NET");
        assert_eq!(format!("{}", IO), "IO");
    }


    #[test]
    fn test_category_uniqueness() {
        use category::*;
        use ::std::collections::HashSet;
        let cats: [ErrorCategory; 3] = [PARSER, NET, IO];
        let set: HashSet<ErrorCategory> = cats.iter().copied().collect();
        assert_eq!(set.len(), 3);
    }


    #[test]
    fn test_category_values() {
        use category::*;
        let cats: [ErrorCategory; 3] = [PARSER, NET, IO];
        for c in cats {
            assert!(c.0 <= 2);
        }

    }


    #[test]
    fn test_err_kind_name() {
        use kind::*;
        assert_eq!(BAD_TOKEN.name(), "BAD_TOKEN");
        assert_eq!(tighterror::Kind::name(& BAD_TOKEN), "BAD_TOKEN");
        assert_eq!(INVALID_TOKEN.name(), "INVALID_TOKEN");
        assert_eq!(tighterror::Kind::name(& INVALID_TOKEN), "INVALID_TOKEN");
        assert_eq!(QUEUE_FULL.name(), "QUEUE_FULL");
        assert_eq!(tighterror::Kind::name(& QUEUE_FULL), "QUEUE_FULL");
        assert_eq!(NO_ROUTE.name(), "NO_ROUTE");
        assert_eq!(tighterror::Kind::name(& NO_ROUTE), "NO_ROUTE");
        assert_eq!(SLOW_HOST.name(), "SLOW_HOST");
        assert_eq!(tighterror::Kind::name(& SLOW_HOST), "SLOW_HOST");
        assert_eq!(NOT_FOUND.name(), "NOT_FOUND");
        assert_eq!(tighterror::Kind::name(& NOT_FOUND), "NOT_FOUND");
        assert_eq!(TIMEOUT.name(), "TIMEOUT");
        assert_eq!(tighterror::Kind::name(& TIMEOUT), "TIMEOUT");
    }


    #[test]
    fn test_err_kind_display() {
        use kind::*;
        assert_eq!(format!("{}", BAD_TOKEN), "BAD_TOKEN");
        assert_eq!(format!("{}", INVALID_TOKEN), "INVALID_TOKEN");
        assert_eq!(format!("{}", QUEUE_FULL), "QUEUE_FULL");
        assert_eq!(format!("{}", NO_ROUTE), "NO_ROUTE");
        assert_eq!(format!("{}", SLOW_HOST), "SLOW_HOST");
        assert_eq!(format!("{}", NOT_FOUND), "NOT_FOUND");
        assert_eq!(format!("{}", TIMEOUT), "TIMEOUT");
    }


    #[test]
    fn test_err_kind_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [ErrorKind; 7] = [
            BAD_TOKEN,
            INVALID_TOKEN,
            QUEUE_FULL,
            NO_ROUTE,
            SLOW_HOST,
            NOT_FOUND,
            TIMEOUT,
        ];

        let set: HashSet<ErrorKind> = errs.iter().copied().collect();
        assert_eq!(set.len(), 7);
    }


    #[test]
    fn test_err_kind_value_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [ErrorKind; 7] = [
            BAD_TOKEN,
            INVALID_TOKEN,
            QUEUE_FULL,
            NO_ROUTE,
            SLOW_HOST,
            NOT_FOUND,
            TIMEOUT,
        ];

        let set: HashSet<_p::R> = errs.iter().map(|ec| ec.value()).collect();
        assert_eq!(set.len(), 7);
    }


    #[test]
    fn test_err_kind_category() {
        use kind::*;
        assert_eq!(BAD_TOKEN.category(), category::PARSER);
        assert_eq!(INVALID_TOKEN.category(), category::PARSER);
        assert_eq!(QUEUE_FULL.category(), category::PARSER);
        assert_eq!(NO_ROUTE.category(), category::NET);
        assert_eq!(SLOW_HOST.category(), category::NET);
        assert_eq!(NOT_FOUND.category(), category::IO);
        assert_eq!(TIMEOUT.category(), category::IO);
    }


    #[test]
    fn test_err_kind_from_value() {
        use kind::*;
        assert_eq!(ErrorKind::from_value(BAD_TOKEN.value()).unwrap(), BAD_TOKEN);
        assert_eq!(ErrorKind::from_value(INVALID_TOKEN.value()).unwrap(), INVALID_TOKEN);
        assert_eq!(ErrorKind::from_value(QUEUE_FULL.value()).unwrap(), QUEUE_FULL);
        assert_eq!(ErrorKind::from_value(NO_ROUTE.value()).unwrap(), NO_ROUTE);
        assert_eq!(ErrorKind::from_value(SLOW_HOST.value()).unwrap(), SLOW_HOST);
        assert_eq!(ErrorKind::from_value(NOT_FOUND.value()).unwrap(), NOT_FOUND);
        assert_eq!(ErrorKind::from_value(TIMEOUT.value()).unwrap(), TIMEOUT);
    }


    #[test]
    fn test_err_display() {
        use kind::*;
        assert_eq!(format!("{}", Error::from(BAD_TOKEN)), "Decoded an invalid token.");
        assert_eq!(format!("{}", Error::from(INVALID_TOKEN)), "INVALID_TOKEN");
        assert_eq!(format!("{}", Error::from(QUEUE_FULL)), "QUEUE_FULL");
        assert_eq!(
            format!("{}", Error::from(NO_ROUTE)), "There is no route to the host."
        );
        assert_eq!(format!("{}", Error::from(SLOW_HOST)), "SLOW_HOST");
        assert_eq!(format!("{}", Error::from(NOT_FOUND)), "NOT_FOUND");
        assert_eq!(format!("{}", Error::from(TIMEOUT)), "TIMEOUT");
    }


    #[test]
    fn test_category_types() {
        assert_eq!(ParserError::InvalidToken.kind(), kind::INVALID_TOKEN);
        assert_eq!(ParserError::InvalidToken.category(), category::PARSER);
        assert_eq!(ParserError::InvalidToken.name(), "INVALID_TOKEN");
        assert_eq!(ErrorKind::from(ParserError::InvalidToken), kind::INVALID_TOKEN);
        assert_eq!(Error::from(ParserError::InvalidToken).kind(), kind::INVALID_TOKEN);
        assert_eq!(ParserError::QueueFull.kind(), kind::QUEUE_FULL);
        assert_eq!(ParserError::QueueFull.category(), category::PARSER);
        assert_eq!(ParserError::QueueFull.name(), "QUEUE_FULL");
        assert_eq!(ErrorKind::from(ParserError::QueueFull), kind::QUEUE_FULL);
        assert_eq!(Error::from(ParserError::QueueFull).kind(), kind::QUEUE_FULL);
        assert_eq!(NetError::NoRoute.kind(), kind::NO_ROUTE);
        assert_eq!(NetError::NoRoute.category(), category::NET);
        assert_eq!(NetError::NoRoute.name(), "NO_ROUTE");
        assert_eq!(ErrorKind::from(NetError::NoRoute), kind::NO_ROUTE);
        assert_eq!(Error::from(NetError::NoRoute).kind(), kind::NO_ROUTE);
        assert_eq!(NetError::SlowHost.kind(), kind::SLOW_HOST);
        assert_eq!(NetError::SlowHost.category(), category::NET);
        assert_eq!(NetError::SlowHost.name(), "SLOW_HOST");
        assert_eq!(ErrorKind::from(NetError::SlowHost), kind::SLOW_HOST);
        assert_eq!(Error::from(NetError::SlowHost).kind(), kind::SLOW_HOST);
    }


    #[test]
    fn test_category_types_display() {
        assert_eq!(format!("{}", ParserError::InvalidToken), "INVALID_TOKEN");
        assert_eq!(format!("{}", ParserError::QueueFull), "QUEUE_FULL");
        assert_eq!(format!("{}", NetError::NoRoute), "There is no route to the host.");
        assert_eq!(format!("{}", NetError::SlowHost), "SLOW_HOST");
    }

}

