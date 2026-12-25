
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
            Self::A => kind::a::A,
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
            Self::C => kind::c::C,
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

    /// A category error kind constants.
    pub mod a {
        use super::_c;
        use super::_EK;
        pub const A: _EK = _EK::new(_c::A, 1);
    }


    /// B category error kind constants.
    pub mod b {
        use super::_c;
        use super::_EK;
        pub const B: _EK = _EK::new(_c::B, 1);
    }


    /// C category error kind constants.
    pub mod c {
        use super::_c;
        use super::_EK;
        pub const C: _EK = _EK::new(_c::C, 1);
    }


    /// D category error kind constants.
    pub mod d {
        use super::_c;
        use super::_EK;
        pub const D: _EK = _EK::new(_c::D, 1);
    }


    /// E category error kind constants.
    pub mod e {
        use super::_c;
        use super::_EK;
        pub const E: _EK = _EK::new(_c::E, 1);
    }


    /// F category error kind constants.
    pub mod f {
        use super::_c;
        use super::_EK;
        pub const F: _EK = _EK::new(_c::F, 1);
    }


    /// G category error kind constants.
    pub mod g {
        use super::_c;
        use super::_EK;
        pub const G: _EK = _EK::new(_c::G, 1);
    }


    /// H category error kind constants.
    pub mod h {
        use super::_c;
        use super::_EK;
        pub const H: _EK = _EK::new(_c::H, 1);
    }


    /// I category error kind constants.
    pub mod i {
        use super::_c;
        use super::_EK;
        pub const I: _EK = _EK::new(_c::I, 1);
    }


    /// J category error kind constants.
    pub mod j {
        use super::_c;
        use super::_EK;
        pub const J: _EK = _EK::new(_c::J, 1);
    }


    /// K category error kind constants.
    pub mod k {
        use super::_c;
        use super::_EK;
        pub const K: _EK = _EK::new(_c::K, 1);
    }


    /// L category error kind constants.
    pub mod l {
        use super::_c;
        use super::_EK;
        pub const L: _EK = _EK::new(_c::L, 1);
    }


    /// M category error kind constants.
    pub mod m {
        use super::_c;
        use super::_EK;
        pub const M: _EK = _EK::new(_c::M, 1);
    }


    /// N category error kind constants.
    pub mod n {
        use super::_c;
        use super::_EK;
        pub const N: _EK = _EK::new(_c::N, 1);
    }


    /// O category error kind constants.
    pub mod o {
        use super::_c;
        use super::_EK;
        pub const O: _EK = _EK::new(_c::O, 1);
    }


    /// P category error kind constants.
    pub mod p {
        use super::_c;
        use super::_EK;
        pub const P: _EK = _EK::new(_c::P, 1);
    }


    /// Q category error kind constants.
    pub mod q {
        use super::_c;
        use super::_EK;
        pub const Q: _EK = _EK::new(_c::Q, 1);
    }


    /// R category error kind constants.
    pub mod r {
        use super::_c;
        use super::_EK;
        pub const R: _EK = _EK::new(_c::R, 1);
    }


    /// S category error kind constants.
    pub mod s {
        use super::_c;
        use super::_EK;
        pub const S: _EK = _EK::new(_c::S, 1);
    }


    /// T category error kind constants.
    pub mod t {
        use super::_c;
        use super::_EK;
        pub const T: _EK = _EK::new(_c::T, 1);
    }


    /// U category error kind constants.
    pub mod u {
        use super::_c;
        use super::_EK;
        pub const U: _EK = _EK::new(_c::U, 1);
    }


    /// V category error kind constants.
    pub mod v {
        use super::_c;
        use super::_EK;
        pub const V: _EK = _EK::new(_c::V, 1);
    }


    /// W category error kind constants.
    pub mod w {
        use super::_c;
        use super::_EK;
        pub const W: _EK = _EK::new(_c::W, 1);
    }


    /// X category error kind constants.
    pub mod x {
        use super::_c;
        use super::_EK;
        pub const X: _EK = _EK::new(_c::X, 1);
    }


    /// Y category error kind constants.
    pub mod y {
        use super::_c;
        use super::_EK;
        pub const Y: _EK = _EK::new(_c::Y, 1);
    }


    /// Z category error kind constants.
    pub mod z {
        use super::_c;
        use super::_EK;
        pub const Z: _EK = _EK::new(_c::Z, 1);
    }


    /// Ek category error kind constants.
    pub mod ek {
        use super::_c;
        use super::_EK;
        pub const EK: _EK = _EK::new(_c::EK, 1);
    }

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
        assert_eq!(a::A.name(), "A");
        assert_eq!(tighterror::Kind::name(& a::A), "A");
        assert_eq!(b::B.name(), "B");
        assert_eq!(tighterror::Kind::name(& b::B), "B");
        assert_eq!(c::C.name(), "C");
        assert_eq!(tighterror::Kind::name(& c::C), "C");
        assert_eq!(d::D.name(), "D");
        assert_eq!(tighterror::Kind::name(& d::D), "D");
        assert_eq!(e::E.name(), "E");
        assert_eq!(tighterror::Kind::name(& e::E), "E");
        assert_eq!(f::F.name(), "F");
        assert_eq!(tighterror::Kind::name(& f::F), "F");
        assert_eq!(g::G.name(), "G");
        assert_eq!(tighterror::Kind::name(& g::G), "G");
        assert_eq!(h::H.name(), "H");
        assert_eq!(tighterror::Kind::name(& h::H), "H");
        assert_eq!(i::I.name(), "I");
        assert_eq!(tighterror::Kind::name(& i::I), "I");
        assert_eq!(j::J.name(), "J");
        assert_eq!(tighterror::Kind::name(& j::J), "J");
        assert_eq!(k::K.name(), "K");
        assert_eq!(tighterror::Kind::name(& k::K), "K");
        assert_eq!(l::L.name(), "L");
        assert_eq!(tighterror::Kind::name(& l::L), "L");
        assert_eq!(m::M.name(), "M");
        assert_eq!(tighterror::Kind::name(& m::M), "M");
        assert_eq!(n::N.name(), "N");
        assert_eq!(tighterror::Kind::name(& n::N), "N");
        assert_eq!(o::O.name(), "O");
        assert_eq!(tighterror::Kind::name(& o::O), "O");
        assert_eq!(p::P.name(), "P");
        assert_eq!(tighterror::Kind::name(& p::P), "P");
        assert_eq!(q::Q.name(), "Q");
        assert_eq!(tighterror::Kind::name(& q::Q), "Q");
        assert_eq!(r::R.name(), "R");
        assert_eq!(tighterror::Kind::name(& r::R), "R");
        assert_eq!(s::S.name(), "S");
        assert_eq!(tighterror::Kind::name(& s::S), "S");
        assert_eq!(t::T.name(), "T");
        assert_eq!(tighterror::Kind::name(& t::T), "T");
        assert_eq!(u::U.name(), "U");
        assert_eq!(tighterror::Kind::name(& u::U), "U");
        assert_eq!(v::V.name(), "V");
        assert_eq!(tighterror::Kind::name(& v::V), "V");
        assert_eq!(w::W.name(), "W");
        assert_eq!(tighterror::Kind::name(& w::W), "W");
        assert_eq!(x::X.name(), "X");
        assert_eq!(tighterror::Kind::name(& x::X), "X");
        assert_eq!(y::Y.name(), "Y");
        assert_eq!(tighterror::Kind::name(& y::Y), "Y");
        assert_eq!(z::Z.name(), "Z");
        assert_eq!(tighterror::Kind::name(& z::Z), "Z");
        assert_eq!(ek::EK.name(), "EK");
        assert_eq!(tighterror::Kind::name(& ek::EK), "EK");
    }


    #[test]
    fn test_err_kind_display() {
        use kind::*;
        assert_eq!(format!("{}", a::A), "A");
        assert_eq!(format!("{}", b::B), "B");
        assert_eq!(format!("{}", c::C), "C");
        assert_eq!(format!("{}", d::D), "D");
        assert_eq!(format!("{}", e::E), "E");
        assert_eq!(format!("{}", f::F), "F");
        assert_eq!(format!("{}", g::G), "G");
        assert_eq!(format!("{}", h::H), "H");
        assert_eq!(format!("{}", i::I), "I");
        assert_eq!(format!("{}", j::J), "J");
        assert_eq!(format!("{}", k::K), "K");
        assert_eq!(format!("{}", l::L), "L");
        assert_eq!(format!("{}", m::M), "M");
        assert_eq!(format!("{}", n::N), "N");
        assert_eq!(format!("{}", o::O), "O");
        assert_eq!(format!("{}", p::P), "P");
        assert_eq!(format!("{}", q::Q), "Q");
        assert_eq!(format!("{}", r::R), "R");
        assert_eq!(format!("{}", s::S), "S");
        assert_eq!(format!("{}", t::T), "T");
        assert_eq!(format!("{}", u::U), "U");
        assert_eq!(format!("{}", v::V), "V");
        assert_eq!(format!("{}", w::W), "W");
        assert_eq!(format!("{}", x::X), "X");
        assert_eq!(format!("{}", y::Y), "Y");
        assert_eq!(format!("{}", z::Z), "Z");
        assert_eq!(format!("{}", ek::EK), "EK");
    }


    #[test]
    fn test_err_kind_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [ErrorKind; 27] = [
            a::A,
            b::B,
            c::C,
            d::D,
            e::E,
            f::F,
            g::G,
            h::H,
            i::I,
            j::J,
            k::K,
            l::L,
            m::M,
            n::N,
            o::O,
            p::P,
            q::Q,
            r::R,
            s::S,
            t::T,
            u::U,
            v::V,
            w::W,
            x::X,
            y::Y,
            z::Z,
            ek::EK,
        ];

        let set: HashSet<ErrorKind> = errs.iter().copied().collect();
        assert_eq!(set.len(), 27);
    }


    #[test]
    fn test_err_kind_value_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [ErrorKind; 27] = [
            a::A,
            b::B,
            c::C,
            d::D,
            e::E,
            f::F,
            g::G,
            h::H,
            i::I,
            j::J,
            k::K,
            l::L,
            m::M,
            n::N,
            o::O,
            p::P,
            q::Q,
            r::R,
            s::S,
            t::T,
            u::U,
            v::V,
            w::W,
            x::X,
            y::Y,
            z::Z,
            ek::EK,
        ];

        let set: HashSet<_p::R> = errs.iter().map(|ec| ec.value()).collect();
        assert_eq!(set.len(), 27);
    }


    #[test]
    fn test_err_kind_category() {
        use kind::*;
        assert_eq!(a::A.category(), category::A);
        assert_eq!(b::B.category(), category::B);
        assert_eq!(c::C.category(), category::C);
        assert_eq!(d::D.category(), category::D);
        assert_eq!(e::E.category(), category::E);
        assert_eq!(f::F.category(), category::F);
        assert_eq!(g::G.category(), category::G);
        assert_eq!(h::H.category(), category::H);
        assert_eq!(i::I.category(), category::I);
        assert_eq!(j::J.category(), category::J);
        assert_eq!(k::K.category(), category::K);
        assert_eq!(l::L.category(), category::L);
        assert_eq!(m::M.category(), category::M);
        assert_eq!(n::N.category(), category::N);
        assert_eq!(o::O.category(), category::O);
        assert_eq!(p::P.category(), category::P);
        assert_eq!(q::Q.category(), category::Q);
        assert_eq!(r::R.category(), category::R);
        assert_eq!(s::S.category(), category::S);
        assert_eq!(t::T.category(), category::T);
        assert_eq!(u::U.category(), category::U);
        assert_eq!(v::V.category(), category::V);
        assert_eq!(w::W.category(), category::W);
        assert_eq!(x::X.category(), category::X);
        assert_eq!(y::Y.category(), category::Y);
        assert_eq!(z::Z.category(), category::Z);
        assert_eq!(ek::EK.category(), category::EK);
    }


    #[test]
    fn test_err_kind_from_value() {
        use kind::*;
        assert_eq!(ErrorKind::from_value(a::A.value()).unwrap(), a::A);
        assert_eq!(ErrorKind::from_value(b::B.value()).unwrap(), b::B);
        assert_eq!(ErrorKind::from_value(c::C.value()).unwrap(), c::C);
        assert_eq!(ErrorKind::from_value(d::D.value()).unwrap(), d::D);
        assert_eq!(ErrorKind::from_value(e::E.value()).unwrap(), e::E);
        assert_eq!(ErrorKind::from_value(f::F.value()).unwrap(), f::F);
        assert_eq!(ErrorKind::from_value(g::G.value()).unwrap(), g::G);
        assert_eq!(ErrorKind::from_value(h::H.value()).unwrap(), h::H);
        assert_eq!(ErrorKind::from_value(i::I.value()).unwrap(), i::I);
        assert_eq!(ErrorKind::from_value(j::J.value()).unwrap(), j::J);
        assert_eq!(ErrorKind::from_value(k::K.value()).unwrap(), k::K);
        assert_eq!(ErrorKind::from_value(l::L.value()).unwrap(), l::L);
        assert_eq!(ErrorKind::from_value(m::M.value()).unwrap(), m::M);
        assert_eq!(ErrorKind::from_value(n::N.value()).unwrap(), n::N);
        assert_eq!(ErrorKind::from_value(o::O.value()).unwrap(), o::O);
        assert_eq!(ErrorKind::from_value(p::P.value()).unwrap(), p::P);
        assert_eq!(ErrorKind::from_value(q::Q.value()).unwrap(), q::Q);
        assert_eq!(ErrorKind::from_value(r::R.value()).unwrap(), r::R);
        assert_eq!(ErrorKind::from_value(s::S.value()).unwrap(), s::S);
        assert_eq!(ErrorKind::from_value(t::T.value()).unwrap(), t::T);
        assert_eq!(ErrorKind::from_value(u::U.value()).unwrap(), u::U);
        assert_eq!(ErrorKind::from_value(v::V.value()).unwrap(), v::V);
        assert_eq!(ErrorKind::from_value(w::W.value()).unwrap(), w::W);
        assert_eq!(ErrorKind::from_value(x::X.value()).unwrap(), x::X);
        assert_eq!(ErrorKind::from_value(y::Y.value()).unwrap(), y::Y);
        assert_eq!(ErrorKind::from_value(z::Z.value()).unwrap(), z::Z);
        assert_eq!(ErrorKind::from_value(ek::EK.value()).unwrap(), ek::EK);
    }


    #[test]
    fn test_err_display() {
        use kind::*;
        assert_eq!(format!("{}", Error::from(a::A)), "A");
        assert_eq!(format!("{}", Error::from(b::B)), "B");
        assert_eq!(format!("{}", Error::from(c::C)), "C");
        assert_eq!(format!("{}", Error::from(d::D)), "D");
        assert_eq!(format!("{}", Error::from(e::E)), "E");
        assert_eq!(format!("{}", Error::from(f::F)), "F");
        assert_eq!(format!("{}", Error::from(g::G)), "G");
        assert_eq!(format!("{}", Error::from(h::H)), "H");
        assert_eq!(format!("{}", Error::from(i::I)), "I");
        assert_eq!(format!("{}", Error::from(j::J)), "J");
        assert_eq!(format!("{}", Error::from(k::K)), "K");
        assert_eq!(format!("{}", Error::from(l::L)), "L");
        assert_eq!(format!("{}", Error::from(m::M)), "M");
        assert_eq!(format!("{}", Error::from(n::N)), "N");
        assert_eq!(format!("{}", Error::from(o::O)), "O");
        assert_eq!(format!("{}", Error::from(p::P)), "P");
        assert_eq!(format!("{}", Error::from(q::Q)), "Q");
        assert_eq!(format!("{}", Error::from(r::R)), "R");
        assert_eq!(format!("{}", Error::from(s::S)), "S");
        assert_eq!(format!("{}", Error::from(t::T)), "T");
        assert_eq!(format!("{}", Error::from(u::U)), "U");
        assert_eq!(format!("{}", Error::from(v::V)), "V");
        assert_eq!(format!("{}", Error::from(w::W)), "W");
        assert_eq!(format!("{}", Error::from(x::X)), "X");
        assert_eq!(format!("{}", Error::from(y::Y)), "Y");
        assert_eq!(format!("{}", Error::from(z::Z)), "Z");
        assert_eq!(format!("{}", Error::from(ek::EK)), "EK");
    }


    #[test]
    fn test_category_types() {
        assert_eq!(AError::A.kind(), kind::a::A);
        assert_eq!(AError::A.category(), category::A);
        assert_eq!(AError::A.name(), "A");
        assert_eq!(ErrorKind::from(AError::A), kind::a::A);
        assert_eq!(Error::from(AError::A).kind(), kind::a::A);
        assert_eq!(CError::C.kind(), kind::c::C);
        assert_eq!(CError::C.category(), category::C);
        assert_eq!(CError::C.name(), "C");
        assert_eq!(ErrorKind::from(CError::C), kind::c::C);
        assert_eq!(Error::from(CError::C).kind(), kind::c::C);
    }


    #[test]
    fn test_category_types_display() {
        assert_eq!(format!("{}", AError::A), "A");
        assert_eq!(format!("{}", CError::C), "C");
    }

}

