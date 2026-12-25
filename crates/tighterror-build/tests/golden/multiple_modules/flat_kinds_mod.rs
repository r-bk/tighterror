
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
    pub const CAT_ONE: &str = "CAT_ONE";
    pub const CAT_TWO: &str = "CAT_TWO";
    pub static A_: [&str; 2] = [CAT_ONE, CAT_TWO];
}

mod _n {
    pub(crate) mod cat_one {
        pub(crate) const CAT_ONE_ERR_ONE: &str = "CAT_ONE_ERR_ONE";
        pub(crate) const CAT_ONE_ERR_TWO: &str = "CAT_ONE_ERR_TWO";
        pub(crate) const CAT_ONE_WITHOUT_DISPLAY: &str = "CAT_ONE_WITHOUT_DISPLAY";
        pub(crate) const CAT_ONE_WITHOUT_DOC: &str = "CAT_ONE_WITHOUT_DOC";
        pub static A_: [&str; 5] = [
            "",
            CAT_ONE_ERR_ONE,
            CAT_ONE_ERR_TWO,
            CAT_ONE_WITHOUT_DISPLAY,
            CAT_ONE_WITHOUT_DOC,
        ];

    }

    pub(crate) mod cat_two {
        pub(crate) const CAT_TWO_ERR_ONE: &str = "CAT_TWO_ERR_ONE";
        pub(crate) const CAT_TWO_ERR_TWO: &str = "CAT_TWO_ERR_TWO";
        pub(crate) const CAT_TWO_WITHOUT_DISPLAY: &str = "CAT_TWO_WITHOUT_DISPLAY";
        pub static A_: [&str; 4] = [
            "",
            CAT_TWO_ERR_ONE,
            CAT_TWO_ERR_TWO,
            CAT_TWO_WITHOUT_DISPLAY,
        ];

    }

    pub static A_: [&[&str]; 2] = [&cat_one::A_, &cat_two::A_];
}

mod _d {
    pub(crate) mod cat_one {
        use super::super::_n;
        pub(crate) const CAT_ONE_ERR_ONE: &str = "CatOne error #1";
        pub(crate) const CAT_ONE_ERR_TWO: &str = "CatOne error #2";
        const CAT_ONE_WITHOUT_DISPLAY: &str = _n::cat_one::CAT_ONE_WITHOUT_DISPLAY;
        pub(crate) const CAT_ONE_WITHOUT_DOC: &str = "An error without doc string.";
        pub static A_: [&str; 5] = [
            "",
            CAT_ONE_ERR_ONE,
            CAT_ONE_ERR_TWO,
            CAT_ONE_WITHOUT_DISPLAY,
            CAT_ONE_WITHOUT_DOC,
        ];

    }

    pub(crate) mod cat_two {
        use super::super::_n;
        pub(crate) const CAT_TWO_ERR_ONE: &str = "CatTwo error #1";
        pub(crate) const CAT_TWO_ERR_TWO: &str = "CatTwo error #2";
        const CAT_TWO_WITHOUT_DISPLAY: &str = _n::cat_two::CAT_TWO_WITHOUT_DISPLAY;
        pub static A_: [&str; 4] = [
            "",
            CAT_TWO_ERR_ONE,
            CAT_TWO_ERR_TWO,
            CAT_TWO_WITHOUT_DISPLAY,
        ];

    }

    pub static A_: [&[&str]; 2] = [&cat_one::A_, &cat_two::A_];
}

mod _p {
    pub const CAT_BITS: usize = 1;
    pub const VAR_BITS: usize = 3;
    pub const KIND_BITS: usize = CAT_BITS + VAR_BITS;
    pub type R = u8;
    pub const CAT_MAX: R = 1;
    pub const VAR_MASK: R = R::MAX >> (R::BITS as usize - VAR_BITS);
    pub static VAR_MAXES: [R; 2] = [4, 3];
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

    /// Category #1
    pub const CAT_ONE: _C = _C::new(0);

    /// Category #2
    pub const CAT_TWO: _C = _C::new(1);
}


/// Error kind constants.
pub mod kind {
    use super::ErrorKind as _EK;
    use super::category as _c;

    /// CatOne error #1
    pub const CAT_ONE_ERR_ONE: _EK = _EK::new(_c::CAT_ONE, 1);

    /// CatOne error #2
    pub const CAT_ONE_ERR_TWO: _EK = _EK::new(_c::CAT_ONE, 2);

    /// A CatOne error without display string.
    pub const CAT_ONE_WITHOUT_DISPLAY: _EK = _EK::new(_c::CAT_ONE, 3);

    /// An error without doc string.
    pub const CAT_ONE_WITHOUT_DOC: _EK = _EK::new(_c::CAT_ONE, 4);

    /// CatTwo error #1
    pub const CAT_TWO_ERR_ONE: _EK = _EK::new(_c::CAT_TWO, 1);

    /// CatTwo error #2
    pub const CAT_TWO_ERR_TWO: _EK = _EK::new(_c::CAT_TWO, 2);

    /// A CatTwo error without display string.
    pub const CAT_TWO_WITHOUT_DISPLAY: _EK = _EK::new(_c::CAT_TWO, 3);
}


#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_category_name() {
        use category::*;
        assert_eq!(CAT_ONE.name(), "CAT_ONE");
        assert_eq!(tighterror::Category::name(& CAT_ONE), "CAT_ONE");
        assert_eq!(CAT_TWO.name(), "CAT_TWO");
        assert_eq!(tighterror::Category::name(& CAT_TWO), "CAT_TWO")
    }


    #[test]
    fn test_category_display() {
        use category::*;
        assert_eq!(format!("{}", CAT_ONE), "CAT_ONE");
        assert_eq!(format!("{}", CAT_TWO), "CAT_TWO");
    }


    #[test]
    fn test_category_uniqueness() {
        use category::*;
        use ::std::collections::HashSet;
        let cats: [ErrorCategory; 2] = [CAT_ONE, CAT_TWO];
        let set: HashSet<ErrorCategory> = cats.iter().copied().collect();
        assert_eq!(set.len(), 2);
    }


    #[test]
    fn test_category_values() {
        use category::*;
        let cats: [ErrorCategory; 2] = [CAT_ONE, CAT_TWO];
        for c in cats {
            assert!(c.0 <= 1);
        }

    }


    #[test]
    fn test_err_kind_name() {
        use kind::*;
        assert_eq!(CAT_ONE_ERR_ONE.name(), "CAT_ONE_ERR_ONE");
        assert_eq!(tighterror::Kind::name(& CAT_ONE_ERR_ONE), "CAT_ONE_ERR_ONE");
        assert_eq!(CAT_ONE_ERR_TWO.name(), "CAT_ONE_ERR_TWO");
        assert_eq!(tighterror::Kind::name(& CAT_ONE_ERR_TWO), "CAT_ONE_ERR_TWO");
        assert_eq!(CAT_ONE_WITHOUT_DISPLAY.name(), "CAT_ONE_WITHOUT_DISPLAY");
        assert_eq!(
            tighterror::Kind::name(& CAT_ONE_WITHOUT_DISPLAY), "CAT_ONE_WITHOUT_DISPLAY"
        );
        assert_eq!(CAT_ONE_WITHOUT_DOC.name(), "CAT_ONE_WITHOUT_DOC");
        assert_eq!(tighterror::Kind::name(& CAT_ONE_WITHOUT_DOC), "CAT_ONE_WITHOUT_DOC");
        assert_eq!(CAT_TWO_ERR_ONE.name(), "CAT_TWO_ERR_ONE");
        assert_eq!(tighterror::Kind::name(& CAT_TWO_ERR_ONE), "CAT_TWO_ERR_ONE");
        assert_eq!(CAT_TWO_ERR_TWO.name(), "CAT_TWO_ERR_TWO");
        assert_eq!(tighterror::Kind::name(& CAT_TWO_ERR_TWO), "CAT_TWO_ERR_TWO");
        assert_eq!(CAT_TWO_WITHOUT_DISPLAY.name(), "CAT_TWO_WITHOUT_DISPLAY");
        assert_eq!(
            tighterror::Kind::name(& CAT_TWO_WITHOUT_DISPLAY), "CAT_TWO_WITHOUT_DISPLAY"
        );
    }


    #[test]
    fn test_err_kind_display() {
        use kind::*;
        assert_eq!(format!("{}", CAT_ONE_ERR_ONE), "CAT_ONE_ERR_ONE");
        assert_eq!(format!("{}", CAT_ONE_ERR_TWO), "CAT_ONE_ERR_TWO");
        assert_eq!(format!("{}", CAT_ONE_WITHOUT_DISPLAY), "CAT_ONE_WITHOUT_DISPLAY");
        assert_eq!(format!("{}", CAT_ONE_WITHOUT_DOC), "CAT_ONE_WITHOUT_DOC");
        assert_eq!(format!("{}", CAT_TWO_ERR_ONE), "CAT_TWO_ERR_ONE");
        assert_eq!(format!("{}", CAT_TWO_ERR_TWO), "CAT_TWO_ERR_TWO");
        assert_eq!(format!("{}", CAT_TWO_WITHOUT_DISPLAY), "CAT_TWO_WITHOUT_DISPLAY");
    }


    #[test]
    fn test_err_kind_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [ErrorKind; 7] = [
            CAT_ONE_ERR_ONE,
            CAT_ONE_ERR_TWO,
            CAT_ONE_WITHOUT_DISPLAY,
            CAT_ONE_WITHOUT_DOC,
            CAT_TWO_ERR_ONE,
            CAT_TWO_ERR_TWO,
            CAT_TWO_WITHOUT_DISPLAY,
        ];

        let set: HashSet<ErrorKind> = errs.iter().copied().collect();
        assert_eq!(set.len(), 7);
    }


    #[test]
    fn test_err_kind_value_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [ErrorKind; 7] = [
            CAT_ONE_ERR_ONE,
            CAT_ONE_ERR_TWO,
            CAT_ONE_WITHOUT_DISPLAY,
            CAT_ONE_WITHOUT_DOC,
            CAT_TWO_ERR_ONE,
            CAT_TWO_ERR_TWO,
            CAT_TWO_WITHOUT_DISPLAY,
        ];

        let set: HashSet<_p::R> = errs.iter().map(|ec| ec.value()).collect();
        assert_eq!(set.len(), 7);
    }


    #[test]
    fn test_err_kind_category() {
        use kind::*;
        assert_eq!(CAT_ONE_ERR_ONE.category(), category::CAT_ONE);
        assert_eq!(CAT_ONE_ERR_TWO.category(), category::CAT_ONE);
        assert_eq!(CAT_ONE_WITHOUT_DISPLAY.category(), category::CAT_ONE);
        assert_eq!(CAT_ONE_WITHOUT_DOC.category(), category::CAT_ONE);
        assert_eq!(CAT_TWO_ERR_ONE.category(), category::CAT_TWO);
        assert_eq!(CAT_TWO_ERR_TWO.category(), category::CAT_TWO);
        assert_eq!(CAT_TWO_WITHOUT_DISPLAY.category(), category::CAT_TWO);
    }


    #[test]
    fn test_err_kind_from_value() {
        use kind::*;
        assert_eq!(
            ErrorKind::from_value(CAT_ONE_ERR_ONE.value()).unwrap(), CAT_ONE_ERR_ONE
        );
        assert_eq!(
            ErrorKind::from_value(CAT_ONE_ERR_TWO.value()).unwrap(), CAT_ONE_ERR_TWO
        );
        assert_eq!(
            ErrorKind::from_value(CAT_ONE_WITHOUT_DISPLAY.value()).unwrap(),
            CAT_ONE_WITHOUT_DISPLAY
        );
        assert_eq!(
            ErrorKind::from_value(CAT_ONE_WITHOUT_DOC.value()).unwrap(),
            CAT_ONE_WITHOUT_DOC
        );
        assert_eq!(
            ErrorKind::from_value(CAT_TWO_ERR_ONE.value()).unwrap(), CAT_TWO_ERR_ONE
        );
        assert_eq!(
            ErrorKind::from_value(CAT_TWO_ERR_TWO.value()).unwrap(), CAT_TWO_ERR_TWO
        );
        assert_eq!(
            ErrorKind::from_value(CAT_TWO_WITHOUT_DISPLAY.value()).unwrap(),
            CAT_TWO_WITHOUT_DISPLAY
        );
    }


    #[test]
    fn test_err_display() {
        use kind::*;
        assert_eq!(format!("{}", Error::from(CAT_ONE_ERR_ONE)), "CatOne error #1");
        assert_eq!(format!("{}", Error::from(CAT_ONE_ERR_TWO)), "CatOne error #2");
        assert_eq!(
            format!("{}", Error::from(CAT_ONE_WITHOUT_DISPLAY)),
            "CAT_ONE_WITHOUT_DISPLAY"
        );
        assert_eq!(
            format!("{}", Error::from(CAT_ONE_WITHOUT_DOC)),
            "An error without doc string."
        );
        assert_eq!(format!("{}", Error::from(CAT_TWO_ERR_ONE)), "CatTwo error #1");
        assert_eq!(format!("{}", Error::from(CAT_TWO_ERR_TWO)), "CatTwo error #2");
        assert_eq!(
            format!("{}", Error::from(CAT_TWO_WITHOUT_DISPLAY)),
            "CAT_TWO_WITHOUT_DISPLAY"
        );
    }

}

