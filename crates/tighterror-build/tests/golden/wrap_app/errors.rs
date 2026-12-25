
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

    const WRAPPED_BITS: [usize; 2] = [
        <test_wrap_render::errors::ErrorKind as tighterror::Kind>::BITS,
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
            category::RENDER => {
                tighterror::Kind::name(
                    &self.wrapped::<test_wrap_render::errors::ErrorKind>().unwrap(),
                )
            }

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
            category::RENDER => {
                Self::wrapped_kind::<test_wrap_render::errors::ErrorKind>(variant)?;
                ::core::num::NonZero::new(value).map(Self)
            }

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


impl tighterror::Wraps<test_wrap_render::errors::ErrorKind> for ErrorKind {
    const CATEGORY: ErrorCategory = category::RENDER;
}


impl ::core::convert::From<test_wrap_render::errors::ErrorKind> for ErrorKind {
    #[inline]
    fn from(k: test_wrap_render::errors::ErrorKind) -> Self {
        Self::new(category::RENDER, tighterror::Kind::value(&k) as _p::R)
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
            category::RENDER => {
                let e = <test_wrap_render::errors::Error as ::core::convert::From<
                    test_wrap_render::errors::ErrorKind,
                >>::from(self.0.wrapped().unwrap());
                ::core::fmt::Display::fmt(&e, f)
            }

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

const _: fn(&test_wrap_render::errors::Error) -> test_wrap_render::errors::ErrorKind = <test_wrap_render::errors::Error as tighterror::Error>::kind;

impl ::core::convert::From<test_wrap_render::errors::Error> for Error {
    #[inline]
    fn from(e: test_wrap_render::errors::Error) -> Self {
        Self(::core::convert::Into::into(tighterror::Error::kind(&e)))
    }

}

const _: fn(&test_wrap_text::errors::Error) -> test_wrap_text::errors::ErrorKind = <test_wrap_text::errors::Error as tighterror::Error>::kind;

impl ::core::convert::From<test_wrap_text::errors::Error> for Error {
    #[inline]
    fn from(e: test_wrap_text::errors::Error) -> Self {
        Self(::core::convert::Into::into(tighterror::Error::kind(&e)))
    }

}

mod _cn {
    pub const RENDER: &str = "RENDER";
    pub const TEXT: &str = "TEXT";
    pub const IO: &str = "IO";
    pub static A_: [&str; 3] = [RENDER, TEXT, IO];
}

mod _n {
    pub(crate) mod io {
        pub(crate) const CONNECTION_REFUSED: &str = "CONNECTION_REFUSED";
        pub static A_: [&str; 2] = ["", CONNECTION_REFUSED];
    }

    pub static A_: [&[&str]; 3] = [&[], &[], &io::A_];
}

mod _d {
    pub(crate) mod io {
        pub(crate) const CONNECTION_REFUSED: &str = "Outgoing network connection was refused.";
        pub static A_: [&str; 2] = ["", CONNECTION_REFUSED];
    }

    pub static A_: [&[&str]; 3] = [&[], &[], &io::A_];
}

mod _p {
    pub const CAT_BITS: usize = 2;
    pub const VAR_BITS: usize = var_bits(1, &super::ErrorKind::WRAPPED_BITS);
    pub const KIND_BITS: usize = CAT_BITS + VAR_BITS;
    pub type R = u16;
    pub const CAT_MAX: R = 2;
    pub const VAR_MASK: R = R::MAX >> (R::BITS as usize - VAR_BITS);
    pub static VAR_MAXES: [R; 3] = [0, 0, 1];
    pub const CAT_MASK: R = (R::MAX >> (R::BITS as usize - CAT_BITS)) << VAR_BITS;
    const _: () = ::core::assert!(
        KIND_BITS <= R::BITS as usize,
        "module `errors`: `repr u16` holds fewer bits than the error kinds need"
    );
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

    /// Errors of the render crate.
    pub const RENDER: _C = _C::new(0);

    /// Errors of the text crate.
    pub const TEXT: _C = _C::new(1);

    /// I/O errors category.
    pub const IO: _C = _C::new(2);
}


/// Error kind constants.
pub mod kind {
    use super::ErrorKind as _EK;
    use super::category as _c;

    /// Io category error kind constants.
    pub mod io {
        use super::_c;
        use super::_EK;

        /// Outgoing network connection was refused.
        pub const CONNECTION_REFUSED: _EK = _EK::new(_c::IO, 1);
    }

}


#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_category_name() {
        use category::*;
        assert_eq!(RENDER.name(), "RENDER");
        assert_eq!(tighterror::Category::name(& RENDER), "RENDER");
        assert_eq!(TEXT.name(), "TEXT");
        assert_eq!(tighterror::Category::name(& TEXT), "TEXT");
        assert_eq!(IO.name(), "IO");
        assert_eq!(tighterror::Category::name(& IO), "IO")
    }


    #[test]
    fn test_category_display() {
        use category::*;
        assert_eq!(format!("{}", RENDER), "RENDER");
        assert_eq!(format!("{}", TEXT), "TEXT");
        assert_eq!(format!("{}", IO), "IO");
    }


    #[test]
    fn test_category_uniqueness() {
        use category::*;
        use ::std::collections::HashSet;
        let cats: [ErrorCategory; 3] = [RENDER, TEXT, IO];
        let set: HashSet<ErrorCategory> = cats.iter().copied().collect();
        assert_eq!(set.len(), 3);
    }


    #[test]
    fn test_category_values() {
        use category::*;
        let cats: [ErrorCategory; 3] = [RENDER, TEXT, IO];
        for c in cats {
            assert!(c.0 <= 2);
        }

    }


    #[test]
    fn test_err_kind_name() {
        use kind::*;
        assert_eq!(io::CONNECTION_REFUSED.name(), "CONNECTION_REFUSED");
        assert_eq!(
            tighterror::Kind::name(& io::CONNECTION_REFUSED), "CONNECTION_REFUSED"
        );
    }


    #[test]
    fn test_err_kind_display() {
        use kind::*;
        assert_eq!(format!("{}", io::CONNECTION_REFUSED), "CONNECTION_REFUSED");
    }


    #[test]
    fn test_err_kind_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [ErrorKind; 1] = [io::CONNECTION_REFUSED];
        let set: HashSet<ErrorKind> = errs.iter().copied().collect();
        assert_eq!(set.len(), 1);
    }


    #[test]
    fn test_err_kind_value_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [ErrorKind; 1] = [io::CONNECTION_REFUSED];
        let set: HashSet<_p::R> = errs.iter().map(|ec| ec.value()).collect();
        assert_eq!(set.len(), 1);
    }


    #[test]
    fn test_err_kind_category() {
        use kind::*;
        assert_eq!(io::CONNECTION_REFUSED.category(), category::IO);
    }


    #[test]
    fn test_err_kind_from_value() {
        use kind::*;
        assert_eq!(
            ErrorKind::from_value(io::CONNECTION_REFUSED.value()).unwrap(),
            io::CONNECTION_REFUSED
        );
    }


    #[test]
    fn test_err_display() {
        use kind::*;
        assert_eq!(
            format!("{}", Error::from(io::CONNECTION_REFUSED)),
            "Outgoing network connection was refused."
        );
    }

}

