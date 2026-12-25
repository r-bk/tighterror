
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
        if cat <= _p::CAT_MAX && variant != 0 && variant <= _p::VAR_MAXES[cat as usize]
            && !_n::A_[cat as usize][variant as usize].is_empty()
        {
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
    pub const IO: &str = "IO";
    pub static A_: [&str; 3] = [PARSER, "", IO];
}

mod _n {
    pub(crate) mod parser {
        pub(crate) const BAD_TOKEN: &str = "BAD_TOKEN";
        pub(crate) const QUEUE_FULL: &str = "QUEUE_FULL";
        pub(crate) const EMPTY: &str = "EMPTY";
        pub static A_: [&str; 5] = ["", BAD_TOKEN, "", QUEUE_FULL, EMPTY];
    }

    pub(crate) mod io {
        pub(crate) const NOT_FOUND: &str = "NOT_FOUND";
        pub static A_: [&str; 3] = ["", "", NOT_FOUND];
    }

    pub static A_: [&[&str]; 3] = [&parser::A_, &[], &io::A_];
}

mod _d {
    pub(crate) mod parser {
        pub(crate) const BAD_TOKEN: &str = "Decoded an invalid token.";
        pub(crate) const QUEUE_FULL: &str = "The queue is full.";
        pub(crate) const EMPTY: &str = "The queue is empty.";
        pub static A_: [&str; 5] = ["", BAD_TOKEN, "", QUEUE_FULL, EMPTY];
    }

    pub(crate) mod io {
        pub(crate) const NOT_FOUND: &str = "File not found.";
        pub static A_: [&str; 3] = ["", "", NOT_FOUND];
    }

    pub static A_: [&[&str]; 3] = [&parser::A_, &[], &io::A_];
}

mod _p {
    pub const CAT_BITS: usize = 2;
    pub const VAR_BITS: usize = 3;
    pub const KIND_BITS: usize = CAT_BITS + VAR_BITS;
    pub type R = u8;
    pub const CAT_MAX: R = 2;
    pub const VAR_MASK: R = R::MAX >> (R::BITS as usize - VAR_BITS);
    pub static VAR_MAXES: [R; 3] = [4, 0, 2];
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
    use super::ErrorCategory as _C;

    /// Parser errors.
    pub const PARSER: _C = _C::new(0);

    /// I/O errors.
    pub const IO: _C = _C::new(2);
}


/// Error kind constants.
pub mod kind {
    use super::ErrorKind as _EK;
    use super::category as _c;

    /// Decoded an invalid token.
    pub const BAD_TOKEN: _EK = _EK::new(_c::PARSER, 1);

    /// The queue is full.
    pub const QUEUE_FULL: _EK = _EK::new(_c::PARSER, 3);

    /// The queue is empty.
    pub const EMPTY: _EK = _EK::new(_c::PARSER, 4);

    /// File not found.
    pub const NOT_FOUND: _EK = _EK::new(_c::IO, 2);
}


#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_category_name() {
        use category::*;
        assert_eq!(PARSER.name(), "PARSER");
        assert_eq!(tighterror::Category::name(& PARSER), "PARSER");
        assert_eq!(IO.name(), "IO");
        assert_eq!(tighterror::Category::name(& IO), "IO")
    }


    #[test]
    fn test_category_display() {
        use category::*;
        assert_eq!(format!("{}", PARSER), "PARSER");
        assert_eq!(format!("{}", IO), "IO");
    }


    #[test]
    fn test_category_uniqueness() {
        use category::*;
        use ::std::collections::HashSet;
        let cats: [ErrorCategory; 2] = [PARSER, IO];
        let set: HashSet<ErrorCategory> = cats.iter().copied().collect();
        assert_eq!(set.len(), 2);
    }


    #[test]
    fn test_category_values() {
        use category::*;
        let cats: [ErrorCategory; 2] = [PARSER, IO];
        for c in cats {
            assert!(c.0 <= 2);
        }

    }


    #[test]
    fn test_err_kind_name() {
        use kind::*;
        assert_eq!(BAD_TOKEN.name(), "BAD_TOKEN");
        assert_eq!(tighterror::Kind::name(& BAD_TOKEN), "BAD_TOKEN");
        assert_eq!(QUEUE_FULL.name(), "QUEUE_FULL");
        assert_eq!(tighterror::Kind::name(& QUEUE_FULL), "QUEUE_FULL");
        assert_eq!(EMPTY.name(), "EMPTY");
        assert_eq!(tighterror::Kind::name(& EMPTY), "EMPTY");
        assert_eq!(NOT_FOUND.name(), "NOT_FOUND");
        assert_eq!(tighterror::Kind::name(& NOT_FOUND), "NOT_FOUND");
    }


    #[test]
    fn test_err_kind_display() {
        use kind::*;
        assert_eq!(format!("{}", BAD_TOKEN), "BAD_TOKEN");
        assert_eq!(format!("{}", QUEUE_FULL), "QUEUE_FULL");
        assert_eq!(format!("{}", EMPTY), "EMPTY");
        assert_eq!(format!("{}", NOT_FOUND), "NOT_FOUND");
    }


    #[test]
    fn test_err_kind_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [ErrorKind; 4] = [BAD_TOKEN, QUEUE_FULL, EMPTY, NOT_FOUND];
        let set: HashSet<ErrorKind> = errs.iter().copied().collect();
        assert_eq!(set.len(), 4);
    }


    #[test]
    fn test_err_kind_value_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [ErrorKind; 4] = [BAD_TOKEN, QUEUE_FULL, EMPTY, NOT_FOUND];
        let set: HashSet<_p::R> = errs.iter().map(|ec| ec.value()).collect();
        assert_eq!(set.len(), 4);
    }


    #[test]
    fn test_err_kind_category() {
        use kind::*;
        assert_eq!(BAD_TOKEN.category(), category::PARSER);
        assert_eq!(QUEUE_FULL.category(), category::PARSER);
        assert_eq!(EMPTY.category(), category::PARSER);
        assert_eq!(NOT_FOUND.category(), category::IO);
    }


    #[test]
    fn test_err_kind_from_value() {
        use kind::*;
        assert_eq!(ErrorKind::from_value(BAD_TOKEN.value()).unwrap(), BAD_TOKEN);
        assert_eq!(ErrorKind::from_value(QUEUE_FULL.value()).unwrap(), QUEUE_FULL);
        assert_eq!(ErrorKind::from_value(EMPTY.value()).unwrap(), EMPTY);
        assert_eq!(ErrorKind::from_value(NOT_FOUND.value()).unwrap(), NOT_FOUND);
    }


    #[test]
    fn test_err_kind_holes() {
        let numbers: [_p::R; 2] = [0, 2];
        for c in 0..=_p::CAT_MAX {
            if !numbers.contains(&c) {
                let value = c << _p::VAR_BITS | 1;
                assert!(ErrorKind::from_value(value).is_none());
            }

        }

        let numbers: [_p::R; 3] = [1, 3, 4];
        let cat: ErrorCategory = category::PARSER;
        for v in 1..=_p::VAR_MAXES[cat.0 as usize] {
            let value = ErrorKind::new(cat, v).value();
            assert_eq!(ErrorKind::from_value(value).is_some(), numbers.contains(& v));
        }

        let numbers: [_p::R; 1] = [2];
        let cat: ErrorCategory = category::IO;
        for v in 1..=_p::VAR_MAXES[cat.0 as usize] {
            let value = ErrorKind::new(cat, v).value();
            assert_eq!(ErrorKind::from_value(value).is_some(), numbers.contains(& v));
        }

    }


    #[test]
    fn test_err_display() {
        use kind::*;
        assert_eq!(format!("{}", Error::from(BAD_TOKEN)), "Decoded an invalid token.");
        assert_eq!(format!("{}", Error::from(QUEUE_FULL)), "The queue is full.");
        assert_eq!(format!("{}", Error::from(EMPTY)), "The queue is empty.");
        assert_eq!(format!("{}", Error::from(NOT_FOUND)), "File not found.");
    }

}

