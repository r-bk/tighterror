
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

/// Error type of the A category.
#[derive(::core::fmt::Debug)]
#[non_exhaustive]
#[allow(clippy::enum_variant_names)]
pub enum AError {
    A,
}


impl AError {
    /// Returns the error kind.
    #[inline]
    pub fn kind(&self) -> ErrorKind {
        match self {
            Self::A => kind::A,
        }

    }


    /// Returns the error category.
    #[inline]
    pub fn category(&self) -> ErrorCategory {
        category::A
    }


    /// Returns the error kind name.
    #[inline]
    pub fn name(&self) -> &'static str {
        self.kind().name()
    }

}


impl tighterror::Error for AError {
    type R = _p::R;
    type Category = ErrorCategory;
    type Kind = ErrorKind;

    #[inline]
    fn kind(&self) -> ErrorKind {
        self.kind()
    }

}


impl ::core::fmt::Display for AError {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.pad(self.kind().display())
    }

}


impl ::core::convert::From<AError> for ErrorKind {
    #[inline]
    fn from(e: AError) -> Self {
        e.kind()
    }

}


impl ::core::convert::From<AError> for Error {
    #[inline]
    fn from(e: AError) -> Self {
        Self(e.kind())
    }

}


impl<T> ::core::convert::From<AError> for ::core::result::Result<T, AError> {
    #[inline]
    fn from(e: AError) -> Self {
        ::core::result::Result::Err(e)
    }

}


impl<T> ::core::convert::From<AError> for ::core::result::Result<T, Error> {
    #[inline]
    fn from(e: AError) -> Self {
        ::core::result::Result::Err(::core::convert::Into::into(e))
    }

}


impl ::core::error::Error for AError {}

/// Error type of the C category.
#[derive(::core::fmt::Debug)]
#[non_exhaustive]
#[allow(clippy::enum_variant_names)]
pub enum CError {
    C,
}


impl CError {
    /// Returns the error kind.
    #[inline]
    pub fn kind(&self) -> ErrorKind {
        match self {
            Self::C => kind::C,
        }

    }


    /// Returns the error category.
    #[inline]
    pub fn category(&self) -> ErrorCategory {
        category::C
    }


    /// Returns the error kind name.
    #[inline]
    pub fn name(&self) -> &'static str {
        self.kind().name()
    }

}


impl tighterror::Error for CError {
    type R = _p::R;
    type Category = ErrorCategory;
    type Kind = ErrorKind;

    #[inline]
    fn kind(&self) -> ErrorKind {
        self.kind()
    }

}


impl ::core::fmt::Display for CError {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.pad(self.kind().display())
    }

}


impl ::core::convert::From<CError> for ErrorKind {
    #[inline]
    fn from(e: CError) -> Self {
        e.kind()
    }

}


impl ::core::convert::From<CError> for Error {
    #[inline]
    fn from(e: CError) -> Self {
        Self(e.kind())
    }

}


impl<T> ::core::convert::From<CError> for ::core::result::Result<T, CError> {
    #[inline]
    fn from(e: CError) -> Self {
        ::core::result::Result::Err(e)
    }

}


impl<T> ::core::convert::From<CError> for ::core::result::Result<T, Error> {
    #[inline]
    fn from(e: CError) -> Self {
        ::core::result::Result::Err(::core::convert::Into::into(e))
    }

}


impl ::core::error::Error for CError {}

mod _cn {
    pub const A: &str = "A";
    pub const B: &str = "B";
    pub const C: &str = "C";
    pub const D: &str = "D";
    pub const E: &str = "E";
    pub const F: &str = "F";
    pub const G: &str = "G";
    pub const H: &str = "H";
    pub const I: &str = "I";
    pub const J: &str = "J";
    pub const K: &str = "K";
    pub const L: &str = "L";
    pub const M: &str = "M";
    pub const N: &str = "N";
    pub const O: &str = "O";
    pub const P: &str = "P";
    pub const Q: &str = "Q";
    pub const R: &str = "R";
    pub const S: &str = "S";
    pub const T: &str = "T";
    pub const U: &str = "U";
    pub const V: &str = "V";
    pub const W: &str = "W";
    pub const X: &str = "X";
    pub const Y: &str = "Y";
    pub const Z: &str = "Z";
    pub const EK: &str = "EK";
    pub static A_: [&str; 27] = [
        A,
        B,
        C,
        D,
        E,
        F,
        G,
        H,
        I,
        J,
        K,
        L,
        M,
        N,
        O,
        P,
        Q,
        R,
        S,
        T,
        U,
        V,
        W,
        X,
        Y,
        Z,
        EK,
    ];

}

mod _n {
    pub(crate) mod a {
        pub(crate) const A: &str = "A";
        pub static A_: [&str; 2] = ["", A];
    }

    pub(crate) mod b {
        pub(crate) const B: &str = "B";
        pub static A_: [&str; 2] = ["", B];
    }

    pub(crate) mod c {
        pub(crate) const C: &str = "C";
        pub static A_: [&str; 2] = ["", C];
    }

    pub(crate) mod d {
        pub(crate) const D: &str = "D";
        pub static A_: [&str; 2] = ["", D];
    }

    pub(crate) mod e {
        pub(crate) const E: &str = "E";
        pub static A_: [&str; 2] = ["", E];
    }

    pub(crate) mod f {
        pub(crate) const F: &str = "F";
        pub static A_: [&str; 2] = ["", F];
    }

    pub(crate) mod g {
        pub(crate) const G: &str = "G";
        pub static A_: [&str; 2] = ["", G];
    }

    pub(crate) mod h {
        pub(crate) const H: &str = "H";
        pub static A_: [&str; 2] = ["", H];
    }

    pub(crate) mod i {
        pub(crate) const I: &str = "I";
        pub static A_: [&str; 2] = ["", I];
    }

    pub(crate) mod j {
        pub(crate) const J: &str = "J";
        pub static A_: [&str; 2] = ["", J];
    }

    pub(crate) mod k {
        pub(crate) const K: &str = "K";
        pub static A_: [&str; 2] = ["", K];
    }

    pub(crate) mod l {
        pub(crate) const L: &str = "L";
        pub static A_: [&str; 2] = ["", L];
    }

    pub(crate) mod m {
        pub(crate) const M: &str = "M";
        pub static A_: [&str; 2] = ["", M];
    }

    pub(crate) mod n {
        pub(crate) const N: &str = "N";
        pub static A_: [&str; 2] = ["", N];
    }

    pub(crate) mod o {
        pub(crate) const O: &str = "O";
        pub static A_: [&str; 2] = ["", O];
    }

    pub(crate) mod p {
        pub(crate) const P: &str = "P";
        pub static A_: [&str; 2] = ["", P];
    }

    pub(crate) mod q {
        pub(crate) const Q: &str = "Q";
        pub static A_: [&str; 2] = ["", Q];
    }

    pub(crate) mod r {
        pub(crate) const R: &str = "R";
        pub static A_: [&str; 2] = ["", R];
    }

    pub(crate) mod s {
        pub(crate) const S: &str = "S";
        pub static A_: [&str; 2] = ["", S];
    }

    pub(crate) mod t {
        pub(crate) const T: &str = "T";
        pub static A_: [&str; 2] = ["", T];
    }

    pub(crate) mod u {
        pub(crate) const U: &str = "U";
        pub static A_: [&str; 2] = ["", U];
    }

    pub(crate) mod v {
        pub(crate) const V: &str = "V";
        pub static A_: [&str; 2] = ["", V];
    }

    pub(crate) mod w {
        pub(crate) const W: &str = "W";
        pub static A_: [&str; 2] = ["", W];
    }

    pub(crate) mod x {
        pub(crate) const X: &str = "X";
        pub static A_: [&str; 2] = ["", X];
    }

    pub(crate) mod y {
        pub(crate) const Y: &str = "Y";
        pub static A_: [&str; 2] = ["", Y];
    }

    pub(crate) mod z {
        pub(crate) const Z: &str = "Z";
        pub static A_: [&str; 2] = ["", Z];
    }

    pub(crate) mod ek {
        pub(crate) const EK: &str = "EK";
        pub static A_: [&str; 2] = ["", EK];
    }

    pub static A_: [&[&str]; 27] = [
        &a::A_,
        &b::A_,
        &c::A_,
        &d::A_,
        &e::A_,
        &f::A_,
        &g::A_,
        &h::A_,
        &i::A_,
        &j::A_,
        &k::A_,
        &l::A_,
        &m::A_,
        &n::A_,
        &o::A_,
        &p::A_,
        &q::A_,
        &r::A_,
        &s::A_,
        &t::A_,
        &u::A_,
        &v::A_,
        &w::A_,
        &x::A_,
        &y::A_,
        &z::A_,
        &ek::A_,
    ];

}

mod _d {
    pub(crate) mod a {
        use super::super::_n;
        const A: &str = _n::a::A;
        pub static A_: [&str; 2] = ["", A];
    }

    pub(crate) mod b {
        use super::super::_n;
        const B: &str = _n::b::B;
        pub static A_: [&str; 2] = ["", B];
    }

    pub(crate) mod c {
        use super::super::_n;
        const C: &str = _n::c::C;
        pub static A_: [&str; 2] = ["", C];
    }

    pub(crate) mod d {
        use super::super::_n;
        const D: &str = _n::d::D;
        pub static A_: [&str; 2] = ["", D];
    }

    pub(crate) mod e {
        use super::super::_n;
        const E: &str = _n::e::E;
        pub static A_: [&str; 2] = ["", E];
    }

    pub(crate) mod f {
        use super::super::_n;
        const F: &str = _n::f::F;
        pub static A_: [&str; 2] = ["", F];
    }

    pub(crate) mod g {
        use super::super::_n;
        const G: &str = _n::g::G;
        pub static A_: [&str; 2] = ["", G];
    }

    pub(crate) mod h {
        use super::super::_n;
        const H: &str = _n::h::H;
        pub static A_: [&str; 2] = ["", H];
    }

    pub(crate) mod i {
        use super::super::_n;
        const I: &str = _n::i::I;
        pub static A_: [&str; 2] = ["", I];
    }

    pub(crate) mod j {
        use super::super::_n;
        const J: &str = _n::j::J;
        pub static A_: [&str; 2] = ["", J];
    }

    pub(crate) mod k {
        use super::super::_n;
        const K: &str = _n::k::K;
        pub static A_: [&str; 2] = ["", K];
    }

    pub(crate) mod l {
        use super::super::_n;
        const L: &str = _n::l::L;
        pub static A_: [&str; 2] = ["", L];
    }

    pub(crate) mod m {
        use super::super::_n;
        const M: &str = _n::m::M;
        pub static A_: [&str; 2] = ["", M];
    }

    pub(crate) mod n {
        use super::super::_n;
        const N: &str = _n::n::N;
        pub static A_: [&str; 2] = ["", N];
    }

    pub(crate) mod o {
        use super::super::_n;
        const O: &str = _n::o::O;
        pub static A_: [&str; 2] = ["", O];
    }

    pub(crate) mod p {
        use super::super::_n;
        const P: &str = _n::p::P;
        pub static A_: [&str; 2] = ["", P];
    }

    pub(crate) mod q {
        use super::super::_n;
        const Q: &str = _n::q::Q;
        pub static A_: [&str; 2] = ["", Q];
    }

    pub(crate) mod r {
        use super::super::_n;
        const R: &str = _n::r::R;
        pub static A_: [&str; 2] = ["", R];
    }

    pub(crate) mod s {
        use super::super::_n;
        const S: &str = _n::s::S;
        pub static A_: [&str; 2] = ["", S];
    }

    pub(crate) mod t {
        use super::super::_n;
        const T: &str = _n::t::T;
        pub static A_: [&str; 2] = ["", T];
    }

    pub(crate) mod u {
        use super::super::_n;
        const U: &str = _n::u::U;
        pub static A_: [&str; 2] = ["", U];
    }

    pub(crate) mod v {
        use super::super::_n;
        const V: &str = _n::v::V;
        pub static A_: [&str; 2] = ["", V];
    }

    pub(crate) mod w {
        use super::super::_n;
        const W: &str = _n::w::W;
        pub static A_: [&str; 2] = ["", W];
    }

    pub(crate) mod x {
        use super::super::_n;
        const X: &str = _n::x::X;
        pub static A_: [&str; 2] = ["", X];
    }

    pub(crate) mod y {
        use super::super::_n;
        const Y: &str = _n::y::Y;
        pub static A_: [&str; 2] = ["", Y];
    }

    pub(crate) mod z {
        use super::super::_n;
        const Z: &str = _n::z::Z;
        pub static A_: [&str; 2] = ["", Z];
    }

    pub(crate) mod ek {
        use super::super::_n;
        const EK: &str = _n::ek::EK;
        pub static A_: [&str; 2] = ["", EK];
    }

    pub static A_: [&[&str]; 27] = [
        &a::A_,
        &b::A_,
        &c::A_,
        &d::A_,
        &e::A_,
        &f::A_,
        &g::A_,
        &h::A_,
        &i::A_,
        &j::A_,
        &k::A_,
        &l::A_,
        &m::A_,
        &n::A_,
        &o::A_,
        &p::A_,
        &q::A_,
        &r::A_,
        &s::A_,
        &t::A_,
        &u::A_,
        &v::A_,
        &w::A_,
        &x::A_,
        &y::A_,
        &z::A_,
        &ek::A_,
    ];

}

mod _p {
    pub const CAT_BITS: usize = 5;
    pub const VAR_BITS: usize = 1;
    pub const KIND_BITS: usize = CAT_BITS + VAR_BITS;
    pub type R = u8;
    pub const CAT_MAX: R = 26;
    pub const VAR_MASK: R = R::MAX >> (R::BITS as usize - VAR_BITS);
    pub static VAR_MAXES: [R; 27] = [
        1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    ];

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
    pub const A: _C = _C::new(0);
    pub const B: _C = _C::new(1);
    pub const C: _C = _C::new(2);
    pub const D: _C = _C::new(3);
    pub const E: _C = _C::new(4);
    pub const F: _C = _C::new(5);
    pub const G: _C = _C::new(6);
    pub const H: _C = _C::new(7);
    pub const I: _C = _C::new(8);
    pub const J: _C = _C::new(9);
    pub const K: _C = _C::new(10);
    pub const L: _C = _C::new(11);
    pub const M: _C = _C::new(12);
    pub const N: _C = _C::new(13);
    pub const O: _C = _C::new(14);
    pub const P: _C = _C::new(15);
    pub const Q: _C = _C::new(16);
    pub const R: _C = _C::new(17);
    pub const S: _C = _C::new(18);
    pub const T: _C = _C::new(19);
    pub const U: _C = _C::new(20);
    pub const V: _C = _C::new(21);
    pub const W: _C = _C::new(22);
    pub const X: _C = _C::new(23);
    pub const Y: _C = _C::new(24);
    pub const Z: _C = _C::new(25);
    pub const EK: _C = _C::new(26);
}


/// Error kind constants.
pub mod kind {
    use super::ErrorKind as _EK;
    use super::category as _c;
    pub const A: _EK = _EK::new(_c::A, 1);
    pub const B: _EK = _EK::new(_c::B, 1);
    pub const C: _EK = _EK::new(_c::C, 1);
    pub const D: _EK = _EK::new(_c::D, 1);
    pub const E: _EK = _EK::new(_c::E, 1);
    pub const F: _EK = _EK::new(_c::F, 1);
    pub const G: _EK = _EK::new(_c::G, 1);
    pub const H: _EK = _EK::new(_c::H, 1);
    pub const I: _EK = _EK::new(_c::I, 1);
    pub const J: _EK = _EK::new(_c::J, 1);
    pub const K: _EK = _EK::new(_c::K, 1);
    pub const L: _EK = _EK::new(_c::L, 1);
    pub const M: _EK = _EK::new(_c::M, 1);
    pub const N: _EK = _EK::new(_c::N, 1);
    pub const O: _EK = _EK::new(_c::O, 1);
    pub const P: _EK = _EK::new(_c::P, 1);
    pub const Q: _EK = _EK::new(_c::Q, 1);
    pub const R: _EK = _EK::new(_c::R, 1);
    pub const S: _EK = _EK::new(_c::S, 1);
    pub const T: _EK = _EK::new(_c::T, 1);
    pub const U: _EK = _EK::new(_c::U, 1);
    pub const V: _EK = _EK::new(_c::V, 1);
    pub const W: _EK = _EK::new(_c::W, 1);
    pub const X: _EK = _EK::new(_c::X, 1);
    pub const Y: _EK = _EK::new(_c::Y, 1);
    pub const Z: _EK = _EK::new(_c::Z, 1);
    pub const EK: _EK = _EK::new(_c::EK, 1);
}


#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_category_name() {
        use category::*;
        assert_eq!(A.name(), "A");
        assert_eq!(tighterror::Category::name(& A), "A");
        assert_eq!(B.name(), "B");
        assert_eq!(tighterror::Category::name(& B), "B");
        assert_eq!(C.name(), "C");
        assert_eq!(tighterror::Category::name(& C), "C");
        assert_eq!(D.name(), "D");
        assert_eq!(tighterror::Category::name(& D), "D");
        assert_eq!(E.name(), "E");
        assert_eq!(tighterror::Category::name(& E), "E");
        assert_eq!(F.name(), "F");
        assert_eq!(tighterror::Category::name(& F), "F");
        assert_eq!(G.name(), "G");
        assert_eq!(tighterror::Category::name(& G), "G");
        assert_eq!(H.name(), "H");
        assert_eq!(tighterror::Category::name(& H), "H");
        assert_eq!(I.name(), "I");
        assert_eq!(tighterror::Category::name(& I), "I");
        assert_eq!(J.name(), "J");
        assert_eq!(tighterror::Category::name(& J), "J");
        assert_eq!(K.name(), "K");
        assert_eq!(tighterror::Category::name(& K), "K");
        assert_eq!(L.name(), "L");
        assert_eq!(tighterror::Category::name(& L), "L");
        assert_eq!(M.name(), "M");
        assert_eq!(tighterror::Category::name(& M), "M");
        assert_eq!(N.name(), "N");
        assert_eq!(tighterror::Category::name(& N), "N");
        assert_eq!(O.name(), "O");
        assert_eq!(tighterror::Category::name(& O), "O");
        assert_eq!(P.name(), "P");
        assert_eq!(tighterror::Category::name(& P), "P");
        assert_eq!(Q.name(), "Q");
        assert_eq!(tighterror::Category::name(& Q), "Q");
        assert_eq!(R.name(), "R");
        assert_eq!(tighterror::Category::name(& R), "R");
        assert_eq!(S.name(), "S");
        assert_eq!(tighterror::Category::name(& S), "S");
        assert_eq!(T.name(), "T");
        assert_eq!(tighterror::Category::name(& T), "T");
        assert_eq!(U.name(), "U");
        assert_eq!(tighterror::Category::name(& U), "U");
        assert_eq!(V.name(), "V");
        assert_eq!(tighterror::Category::name(& V), "V");
        assert_eq!(W.name(), "W");
        assert_eq!(tighterror::Category::name(& W), "W");
        assert_eq!(X.name(), "X");
        assert_eq!(tighterror::Category::name(& X), "X");
        assert_eq!(Y.name(), "Y");
        assert_eq!(tighterror::Category::name(& Y), "Y");
        assert_eq!(Z.name(), "Z");
        assert_eq!(tighterror::Category::name(& Z), "Z");
        assert_eq!(EK.name(), "EK");
        assert_eq!(tighterror::Category::name(& EK), "EK")
    }


    #[test]
    fn test_category_display() {
        use category::*;
        assert_eq!(format!("{}", A), "A");
        assert_eq!(format!("{}", B), "B");
        assert_eq!(format!("{}", C), "C");
        assert_eq!(format!("{}", D), "D");
        assert_eq!(format!("{}", E), "E");
        assert_eq!(format!("{}", F), "F");
        assert_eq!(format!("{}", G), "G");
        assert_eq!(format!("{}", H), "H");
        assert_eq!(format!("{}", I), "I");
        assert_eq!(format!("{}", J), "J");
        assert_eq!(format!("{}", K), "K");
        assert_eq!(format!("{}", L), "L");
        assert_eq!(format!("{}", M), "M");
        assert_eq!(format!("{}", N), "N");
        assert_eq!(format!("{}", O), "O");
        assert_eq!(format!("{}", P), "P");
        assert_eq!(format!("{}", Q), "Q");
        assert_eq!(format!("{}", R), "R");
        assert_eq!(format!("{}", S), "S");
        assert_eq!(format!("{}", T), "T");
        assert_eq!(format!("{}", U), "U");
        assert_eq!(format!("{}", V), "V");
        assert_eq!(format!("{}", W), "W");
        assert_eq!(format!("{}", X), "X");
        assert_eq!(format!("{}", Y), "Y");
        assert_eq!(format!("{}", Z), "Z");
        assert_eq!(format!("{}", EK), "EK");
    }


    #[test]
    fn test_category_uniqueness() {
        use category::*;
        use ::std::collections::HashSet;
        let cats: [ErrorCategory; 27] = [
            A,
            B,
            C,
            D,
            E,
            F,
            G,
            H,
            I,
            J,
            K,
            L,
            M,
            N,
            O,
            P,
            Q,
            R,
            S,
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            EK,
        ];

        let set: HashSet<ErrorCategory> = cats.iter().copied().collect();
        assert_eq!(set.len(), 27);
    }


    #[test]
    fn test_category_values() {
        use category::*;
        let cats: [ErrorCategory; 27] = [
            A,
            B,
            C,
            D,
            E,
            F,
            G,
            H,
            I,
            J,
            K,
            L,
            M,
            N,
            O,
            P,
            Q,
            R,
            S,
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            EK,
        ];

        for c in cats {
            assert!(c.0 <= 26);
        }

    }


    #[test]
    fn test_err_kind_name() {
        use kind::*;
        assert_eq!(A.name(), "A");
        assert_eq!(tighterror::Kind::name(& A), "A");
        assert_eq!(B.name(), "B");
        assert_eq!(tighterror::Kind::name(& B), "B");
        assert_eq!(C.name(), "C");
        assert_eq!(tighterror::Kind::name(& C), "C");
        assert_eq!(D.name(), "D");
        assert_eq!(tighterror::Kind::name(& D), "D");
        assert_eq!(E.name(), "E");
        assert_eq!(tighterror::Kind::name(& E), "E");
        assert_eq!(F.name(), "F");
        assert_eq!(tighterror::Kind::name(& F), "F");
        assert_eq!(G.name(), "G");
        assert_eq!(tighterror::Kind::name(& G), "G");
        assert_eq!(H.name(), "H");
        assert_eq!(tighterror::Kind::name(& H), "H");
        assert_eq!(I.name(), "I");
        assert_eq!(tighterror::Kind::name(& I), "I");
        assert_eq!(J.name(), "J");
        assert_eq!(tighterror::Kind::name(& J), "J");
        assert_eq!(K.name(), "K");
        assert_eq!(tighterror::Kind::name(& K), "K");
        assert_eq!(L.name(), "L");
        assert_eq!(tighterror::Kind::name(& L), "L");
        assert_eq!(M.name(), "M");
        assert_eq!(tighterror::Kind::name(& M), "M");
        assert_eq!(N.name(), "N");
        assert_eq!(tighterror::Kind::name(& N), "N");
        assert_eq!(O.name(), "O");
        assert_eq!(tighterror::Kind::name(& O), "O");
        assert_eq!(P.name(), "P");
        assert_eq!(tighterror::Kind::name(& P), "P");
        assert_eq!(Q.name(), "Q");
        assert_eq!(tighterror::Kind::name(& Q), "Q");
        assert_eq!(R.name(), "R");
        assert_eq!(tighterror::Kind::name(& R), "R");
        assert_eq!(S.name(), "S");
        assert_eq!(tighterror::Kind::name(& S), "S");
        assert_eq!(T.name(), "T");
        assert_eq!(tighterror::Kind::name(& T), "T");
        assert_eq!(U.name(), "U");
        assert_eq!(tighterror::Kind::name(& U), "U");
        assert_eq!(V.name(), "V");
        assert_eq!(tighterror::Kind::name(& V), "V");
        assert_eq!(W.name(), "W");
        assert_eq!(tighterror::Kind::name(& W), "W");
        assert_eq!(X.name(), "X");
        assert_eq!(tighterror::Kind::name(& X), "X");
        assert_eq!(Y.name(), "Y");
        assert_eq!(tighterror::Kind::name(& Y), "Y");
        assert_eq!(Z.name(), "Z");
        assert_eq!(tighterror::Kind::name(& Z), "Z");
        assert_eq!(EK.name(), "EK");
        assert_eq!(tighterror::Kind::name(& EK), "EK");
    }


    #[test]
    fn test_err_kind_display() {
        use kind::*;
        assert_eq!(format!("{}", A), "A");
        assert_eq!(format!("{}", B), "B");
        assert_eq!(format!("{}", C), "C");
        assert_eq!(format!("{}", D), "D");
        assert_eq!(format!("{}", E), "E");
        assert_eq!(format!("{}", F), "F");
        assert_eq!(format!("{}", G), "G");
        assert_eq!(format!("{}", H), "H");
        assert_eq!(format!("{}", I), "I");
        assert_eq!(format!("{}", J), "J");
        assert_eq!(format!("{}", K), "K");
        assert_eq!(format!("{}", L), "L");
        assert_eq!(format!("{}", M), "M");
        assert_eq!(format!("{}", N), "N");
        assert_eq!(format!("{}", O), "O");
        assert_eq!(format!("{}", P), "P");
        assert_eq!(format!("{}", Q), "Q");
        assert_eq!(format!("{}", R), "R");
        assert_eq!(format!("{}", S), "S");
        assert_eq!(format!("{}", T), "T");
        assert_eq!(format!("{}", U), "U");
        assert_eq!(format!("{}", V), "V");
        assert_eq!(format!("{}", W), "W");
        assert_eq!(format!("{}", X), "X");
        assert_eq!(format!("{}", Y), "Y");
        assert_eq!(format!("{}", Z), "Z");
        assert_eq!(format!("{}", EK), "EK");
    }


    #[test]
    fn test_err_kind_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [ErrorKind; 27] = [
            A,
            B,
            C,
            D,
            E,
            F,
            G,
            H,
            I,
            J,
            K,
            L,
            M,
            N,
            O,
            P,
            Q,
            R,
            S,
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            EK,
        ];

        let set: HashSet<ErrorKind> = errs.iter().copied().collect();
        assert_eq!(set.len(), 27);
    }


    #[test]
    fn test_err_kind_value_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [ErrorKind; 27] = [
            A,
            B,
            C,
            D,
            E,
            F,
            G,
            H,
            I,
            J,
            K,
            L,
            M,
            N,
            O,
            P,
            Q,
            R,
            S,
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            EK,
        ];

        let set: HashSet<_p::R> = errs.iter().map(|ec| ec.value()).collect();
        assert_eq!(set.len(), 27);
    }


    #[test]
    fn test_err_kind_category() {
        use kind::*;
        assert_eq!(A.category(), category::A);
        assert_eq!(B.category(), category::B);
        assert_eq!(C.category(), category::C);
        assert_eq!(D.category(), category::D);
        assert_eq!(E.category(), category::E);
        assert_eq!(F.category(), category::F);
        assert_eq!(G.category(), category::G);
        assert_eq!(H.category(), category::H);
        assert_eq!(I.category(), category::I);
        assert_eq!(J.category(), category::J);
        assert_eq!(K.category(), category::K);
        assert_eq!(L.category(), category::L);
        assert_eq!(M.category(), category::M);
        assert_eq!(N.category(), category::N);
        assert_eq!(O.category(), category::O);
        assert_eq!(P.category(), category::P);
        assert_eq!(Q.category(), category::Q);
        assert_eq!(R.category(), category::R);
        assert_eq!(S.category(), category::S);
        assert_eq!(T.category(), category::T);
        assert_eq!(U.category(), category::U);
        assert_eq!(V.category(), category::V);
        assert_eq!(W.category(), category::W);
        assert_eq!(X.category(), category::X);
        assert_eq!(Y.category(), category::Y);
        assert_eq!(Z.category(), category::Z);
        assert_eq!(EK.category(), category::EK);
    }


    #[test]
    fn test_err_kind_from_value() {
        use kind::*;
        assert_eq!(ErrorKind::from_value(A.value()).unwrap(), A);
        assert_eq!(ErrorKind::from_value(B.value()).unwrap(), B);
        assert_eq!(ErrorKind::from_value(C.value()).unwrap(), C);
        assert_eq!(ErrorKind::from_value(D.value()).unwrap(), D);
        assert_eq!(ErrorKind::from_value(E.value()).unwrap(), E);
        assert_eq!(ErrorKind::from_value(F.value()).unwrap(), F);
        assert_eq!(ErrorKind::from_value(G.value()).unwrap(), G);
        assert_eq!(ErrorKind::from_value(H.value()).unwrap(), H);
        assert_eq!(ErrorKind::from_value(I.value()).unwrap(), I);
        assert_eq!(ErrorKind::from_value(J.value()).unwrap(), J);
        assert_eq!(ErrorKind::from_value(K.value()).unwrap(), K);
        assert_eq!(ErrorKind::from_value(L.value()).unwrap(), L);
        assert_eq!(ErrorKind::from_value(M.value()).unwrap(), M);
        assert_eq!(ErrorKind::from_value(N.value()).unwrap(), N);
        assert_eq!(ErrorKind::from_value(O.value()).unwrap(), O);
        assert_eq!(ErrorKind::from_value(P.value()).unwrap(), P);
        assert_eq!(ErrorKind::from_value(Q.value()).unwrap(), Q);
        assert_eq!(ErrorKind::from_value(R.value()).unwrap(), R);
        assert_eq!(ErrorKind::from_value(S.value()).unwrap(), S);
        assert_eq!(ErrorKind::from_value(T.value()).unwrap(), T);
        assert_eq!(ErrorKind::from_value(U.value()).unwrap(), U);
        assert_eq!(ErrorKind::from_value(V.value()).unwrap(), V);
        assert_eq!(ErrorKind::from_value(W.value()).unwrap(), W);
        assert_eq!(ErrorKind::from_value(X.value()).unwrap(), X);
        assert_eq!(ErrorKind::from_value(Y.value()).unwrap(), Y);
        assert_eq!(ErrorKind::from_value(Z.value()).unwrap(), Z);
        assert_eq!(ErrorKind::from_value(EK.value()).unwrap(), EK);
    }


    #[test]
    fn test_err_display() {
        use kind::*;
        assert_eq!(format!("{}", Error::from(A)), "A");
        assert_eq!(format!("{}", Error::from(B)), "B");
        assert_eq!(format!("{}", Error::from(C)), "C");
        assert_eq!(format!("{}", Error::from(D)), "D");
        assert_eq!(format!("{}", Error::from(E)), "E");
        assert_eq!(format!("{}", Error::from(F)), "F");
        assert_eq!(format!("{}", Error::from(G)), "G");
        assert_eq!(format!("{}", Error::from(H)), "H");
        assert_eq!(format!("{}", Error::from(I)), "I");
        assert_eq!(format!("{}", Error::from(J)), "J");
        assert_eq!(format!("{}", Error::from(K)), "K");
        assert_eq!(format!("{}", Error::from(L)), "L");
        assert_eq!(format!("{}", Error::from(M)), "M");
        assert_eq!(format!("{}", Error::from(N)), "N");
        assert_eq!(format!("{}", Error::from(O)), "O");
        assert_eq!(format!("{}", Error::from(P)), "P");
        assert_eq!(format!("{}", Error::from(Q)), "Q");
        assert_eq!(format!("{}", Error::from(R)), "R");
        assert_eq!(format!("{}", Error::from(S)), "S");
        assert_eq!(format!("{}", Error::from(T)), "T");
        assert_eq!(format!("{}", Error::from(U)), "U");
        assert_eq!(format!("{}", Error::from(V)), "V");
        assert_eq!(format!("{}", Error::from(W)), "W");
        assert_eq!(format!("{}", Error::from(X)), "X");
        assert_eq!(format!("{}", Error::from(Y)), "Y");
        assert_eq!(format!("{}", Error::from(Z)), "Z");
        assert_eq!(format!("{}", Error::from(EK)), "EK");
    }


    #[test]
    fn test_category_types() {
        assert_eq!(AError::A.kind(), kind::A);
        assert_eq!(AError::A.category(), category::A);
        assert_eq!(AError::A.name(), "A");
        assert_eq!(ErrorKind::from(AError::A), kind::A);
        assert_eq!(Error::from(AError::A).kind(), kind::A);
        assert_eq!(CError::C.kind(), kind::C);
        assert_eq!(CError::C.category(), category::C);
        assert_eq!(CError::C.name(), "C");
        assert_eq!(ErrorKind::from(CError::C), kind::C);
        assert_eq!(Error::from(CError::C).kind(), kind::C);
    }


    #[test]
    fn test_category_types_display() {
        assert_eq!(format!("{}", AError::A), "A");
        assert_eq!(format!("{}", CError::C), "C");
    }

}

