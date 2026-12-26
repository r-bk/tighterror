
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

mod _cn {
    pub const PARSER: &str = "PARSER";
    pub const NET: &str = "NET";
    pub static A_: [&str; 2] = [PARSER, NET];
}

mod _n {
    pub(crate) mod parser {
        pub(crate) const BAD_TOKEN: &str = "BAD_TOKEN";
        pub(crate) const QUEUE_FULL: &str = "QUEUE_FULL";
        pub static A_: [&str; 3] = ["", BAD_TOKEN, QUEUE_FULL];
    }

    pub(crate) mod net {
        pub(crate) const BAD_TOKEN: &str = "BAD_TOKEN";
        pub static A_: [&str; 2] = ["", BAD_TOKEN];
    }

    pub static A_: [&[&str]; 2] = [&parser::A_, &net::A_];
}

mod _d {
    pub(crate) mod parser {
        use super::super::_n;
        const BAD_TOKEN: &str = _n::parser::BAD_TOKEN;
        const QUEUE_FULL: &str = _n::parser::QUEUE_FULL;
        pub static A_: [&str; 3] = ["", BAD_TOKEN, QUEUE_FULL];
    }

    pub(crate) mod net {
        use super::super::_n;
        const BAD_TOKEN: &str = _n::net::BAD_TOKEN;
        pub static A_: [&str; 2] = ["", BAD_TOKEN];
    }

    pub static A_: [&[&str]; 2] = [&parser::A_, &net::A_];
}

mod _p {
    pub const CAT_BITS: usize = 1;
    pub const VAR_BITS: usize = 2;
    pub const KIND_BITS: usize = CAT_BITS + VAR_BITS;
    pub type R = u8;
    pub const CAT_MAX: R = 1;
    pub const VAR_MASK: R = R::MAX >> (R::BITS as usize - VAR_BITS);
    pub static VAR_MAXES: [R; 2] = [2, 1];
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

    #[deprecated(note = "the network is always up")]
    pub const NET: _C = _C::new(1);
}


/// Error kind constants.
#[allow(deprecated)]
pub mod kind {
    use super::ErrorKind as _EK;
    use super::category as _c;

    /// Parser category error kind constants.
    pub mod parser {
        use super::_c;
        use super::_EK;

        #[deprecated(note = "every token is valid")]
        pub const BAD_TOKEN: _EK = _EK::new(_c::PARSER, 1);
        pub const QUEUE_FULL: _EK = _EK::new(_c::PARSER, 2);
    }


    /// Net category error kind constants.
    pub mod net {
        use super::_c;
        use super::_EK;

        #[deprecated(note = "the network is always up")]
        pub const BAD_TOKEN: _EK = _EK::new(_c::NET, 1);
    }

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
        assert_eq!(tighterror::Category::name(& NET), "NET")
    }


    #[test]
    fn test_category_display() {
        use category::*;
        assert_eq!(format!("{}", PARSER), "PARSER");
        assert_eq!(format!("{}", NET), "NET");
    }


    #[test]
    fn test_category_uniqueness() {
        use category::*;
        use ::std::collections::HashSet;
        let cats: [ErrorCategory; 2] = [PARSER, NET];
        let set: HashSet<ErrorCategory> = cats.iter().copied().collect();
        assert_eq!(set.len(), 2);
    }


    #[test]
    fn test_category_values() {
        use category::*;
        let cats: [ErrorCategory; 2] = [PARSER, NET];
        for c in cats {
            assert!(c.0 <= 1);
        }

    }


    #[test]
    fn test_err_kind_name() {
        use kind::*;
        assert_eq!(parser::BAD_TOKEN.name(), "BAD_TOKEN");
        assert_eq!(tighterror::Kind::name(& parser::BAD_TOKEN), "BAD_TOKEN");
        assert_eq!(parser::QUEUE_FULL.name(), "QUEUE_FULL");
        assert_eq!(tighterror::Kind::name(& parser::QUEUE_FULL), "QUEUE_FULL");
        assert_eq!(net::BAD_TOKEN.name(), "BAD_TOKEN");
        assert_eq!(tighterror::Kind::name(& net::BAD_TOKEN), "BAD_TOKEN");
    }


    #[test]
    fn test_err_kind_display() {
        use kind::*;
        assert_eq!(format!("{}", parser::BAD_TOKEN), "BAD_TOKEN");
        assert_eq!(format!("{}", parser::QUEUE_FULL), "QUEUE_FULL");
        assert_eq!(format!("{}", net::BAD_TOKEN), "BAD_TOKEN");
    }


    #[test]
    fn test_err_kind_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [ErrorKind; 3] = [
            parser::BAD_TOKEN,
            parser::QUEUE_FULL,
            net::BAD_TOKEN,
        ];

        let set: HashSet<ErrorKind> = errs.iter().copied().collect();
        assert_eq!(set.len(), 3);
    }


    #[test]
    fn test_err_kind_value_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [ErrorKind; 3] = [
            parser::BAD_TOKEN,
            parser::QUEUE_FULL,
            net::BAD_TOKEN,
        ];

        let set: HashSet<_p::R> = errs.iter().map(|ec| ec.value()).collect();
        assert_eq!(set.len(), 3);
    }


    #[test]
    fn test_err_kind_category() {
        use kind::*;
        assert_eq!(parser::BAD_TOKEN.category(), category::PARSER);
        assert_eq!(parser::QUEUE_FULL.category(), category::PARSER);
        assert_eq!(net::BAD_TOKEN.category(), category::NET);
    }


    #[test]
    fn test_err_kind_from_value() {
        use kind::*;
        assert_eq!(
            ErrorKind::from_value(parser::BAD_TOKEN.value()).unwrap(), parser::BAD_TOKEN
        );
        assert_eq!(
            ErrorKind::from_value(parser::QUEUE_FULL.value()).unwrap(),
            parser::QUEUE_FULL
        );
        assert_eq!(
            ErrorKind::from_value(net::BAD_TOKEN.value()).unwrap(), net::BAD_TOKEN
        );
    }


    #[test]
    fn test_err_display() {
        use kind::*;
        assert_eq!(format!("{}", Error::from(parser::BAD_TOKEN)), "BAD_TOKEN");
        assert_eq!(format!("{}", Error::from(parser::QUEUE_FULL)), "QUEUE_FULL");
        assert_eq!(format!("{}", Error::from(net::BAD_TOKEN)), "BAD_TOKEN");
    }

}

