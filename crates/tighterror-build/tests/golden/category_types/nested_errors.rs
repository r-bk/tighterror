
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


/// Error type of the Parser category.
#[derive(::core::fmt::Debug)]
#[non_exhaustive]
#[allow(clippy::enum_variant_names)]
pub enum ParserError {

    /// Configuration file is malformed.
    BadFile,
}


impl ParserError {
    /// Returns the error kind.
    #[inline]
    pub fn kind(&self) -> ErrorKind {
        match self {
            Self::BadFile => kind::parser::BAD_FILE,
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


impl tighterror::Error for ParserError {
    type R = _p::R;
    type Category = ErrorCategory;
    type Kind = ErrorKind;

    #[inline]
    fn kind(&self) -> ErrorKind {
        self.kind()
    }

}


impl ::core::fmt::Display for ParserError {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.pad(self.kind().display())
    }

}


impl ::core::convert::From<ParserError> for ErrorKind {
    #[inline]
    fn from(e: ParserError) -> Self {
        e.kind()
    }

}


impl ::core::convert::From<ParserError> for Error {
    #[inline]
    fn from(e: ParserError) -> Self {
        Self(e.kind())
    }

}


impl<T> ::core::convert::From<ParserError> for ::core::result::Result<T, ParserError> {
    #[inline]
    fn from(e: ParserError) -> Self {
        ::core::result::Result::Err(e)
    }

}


impl<T> ::core::convert::From<ParserError> for ::core::result::Result<T, Error> {
    #[inline]
    fn from(e: ParserError) -> Self {
        ::core::result::Result::Err(::core::convert::Into::into(e))
    }

}


/// Error type of the Processor category.
#[derive(::core::fmt::Debug)]
#[non_exhaustive]
#[allow(clippy::enum_variant_names)]
pub enum ProcessorError {

    /// Processor file is malformed or missing.
    BadFile,
}


impl ProcessorError {
    /// Returns the error kind.
    #[inline]
    pub fn kind(&self) -> ErrorKind {
        match self {
            Self::BadFile => kind::processor::BAD_FILE,
        }

    }


    /// Returns the error category.
    #[inline]
    pub fn category(&self) -> ErrorCategory {
        category::PROCESSOR
    }


    /// Returns the error kind name.
    #[inline]
    pub fn name(&self) -> &'static str {
        self.kind().name()
    }

}


impl tighterror::Error for ProcessorError {
    type R = _p::R;
    type Category = ErrorCategory;
    type Kind = ErrorKind;

    #[inline]
    fn kind(&self) -> ErrorKind {
        self.kind()
    }

}


impl ::core::fmt::Display for ProcessorError {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.pad(self.kind().display())
    }

}


impl ::core::convert::From<ProcessorError> for ErrorKind {
    #[inline]
    fn from(e: ProcessorError) -> Self {
        e.kind()
    }

}


impl ::core::convert::From<ProcessorError> for Error {
    #[inline]
    fn from(e: ProcessorError) -> Self {
        Self(e.kind())
    }

}


impl<T> ::core::convert::From<ProcessorError>
for ::core::result::Result<T, ProcessorError> {

    #[inline]
    fn from(e: ProcessorError) -> Self {
        ::core::result::Result::Err(e)
    }

}


impl<T> ::core::convert::From<ProcessorError> for ::core::result::Result<T, Error> {
    #[inline]
    fn from(e: ProcessorError) -> Self {
        ::core::result::Result::Err(::core::convert::Into::into(e))
    }

}


/// Error type of the Net category.
#[derive(::core::fmt::Debug)]
#[non_exhaustive]
#[allow(clippy::enum_variant_names)]
pub enum NetError<'h, 'p> {

    /// A connection was refused.
    Refused {

        /// The peer.
        peer: &'p str,

        /// The port.
        port: u16,
    },

    /// A host answers too slowly.
    SlowHost {

        /// The host.
        host: &'h str,

        /// The width of the host column.
        width: usize,
    },
}


impl<'h, 'p> NetError<'h, 'p> {
    /// Returns the error kind.
    #[inline]
    pub fn kind(&self) -> ErrorKind {
        match self {
            Self::Refused { .. } => kind::net::REFUSED,
            Self::SlowHost { .. } => kind::net::SLOW_HOST,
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


impl<'h, 'p> tighterror::Error for NetError<'h, 'p> {
    type R = _p::R;
    type Category = ErrorCategory;
    type Kind = ErrorKind;

    #[inline]
    fn kind(&self) -> ErrorKind {
        self.kind()
    }

}


impl<'h, 'p> ::core::fmt::Display for NetError<'h, 'p> {
    #[inline]
    fn fmt(&self, f_: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        match self {
            Self::Refused { peer, port } => {
                ::core::write!(f_, "{peer} refused the connection to port {port}")
            }

            Self::SlowHost { host, width } => {
                ::core::write!(f_, "[{host:>width$}] answers too slowly")
            }

        }

    }

}


impl<'h, 'p> ::core::convert::From<NetError<'h, 'p>> for ErrorKind {
    #[inline]
    fn from(e: NetError<'h, 'p>) -> Self {
        e.kind()
    }

}


impl<'h, 'p> ::core::convert::From<NetError<'h, 'p>> for Error {
    #[inline]
    fn from(e: NetError<'h, 'p>) -> Self {
        Self(e.kind())
    }

}


impl<'h, 'p, T> ::core::convert::From<NetError<'h, 'p>>
for ::core::result::Result<T, NetError<'h, 'p>> {

    #[inline]
    fn from(e: NetError<'h, 'p>) -> Self {
        ::core::result::Result::Err(e)
    }

}


impl<'h, 'p, T> ::core::convert::From<NetError<'h, 'p>>
for ::core::result::Result<T, Error> {

    #[inline]
    fn from(e: NetError<'h, 'p>) -> Self {
        ::core::result::Result::Err(::core::convert::Into::into(e))
    }

}

mod _cn {
    pub const PARSER: &str = "PARSER";
    pub const PROCESSOR: &str = "PROCESSOR";
    pub const NET: &str = "NET";
    pub static A_: [&str; 3] = [PARSER, PROCESSOR, NET];
}

mod _n {
    pub(crate) mod parser {
        pub(crate) const BAD_FILE: &str = "BAD_FILE";
        pub static A_: [&str; 2] = ["", BAD_FILE];
    }

    pub(crate) mod processor {
        pub(crate) const BAD_FILE: &str = "BAD_FILE";
        pub static A_: [&str; 2] = ["", BAD_FILE];
    }

    pub(crate) mod net {
        pub(crate) const REFUSED: &str = "REFUSED";
        pub(crate) const SLOW_HOST: &str = "SLOW_HOST";
        pub static A_: [&str; 3] = ["", REFUSED, SLOW_HOST];
    }

    pub static A_: [&[&str]; 3] = [&parser::A_, &processor::A_, &net::A_];
}

mod _d {
    pub(crate) mod parser {
        pub(crate) const BAD_FILE: &str = "Configuration file is malformed.";
        pub static A_: [&str; 2] = ["", BAD_FILE];
    }

    pub(crate) mod processor {
        pub(crate) const BAD_FILE: &str = "Processor file is malformed or missing.";
        pub static A_: [&str; 2] = ["", BAD_FILE];
    }

    pub(crate) mod net {
        pub(crate) const REFUSED: &str = "A connection was refused.";
        pub(crate) const SLOW_HOST: &str = "A host answers too slowly.";
        pub static A_: [&str; 3] = ["", REFUSED, SLOW_HOST];
    }

    pub static A_: [&[&str]; 3] = [&parser::A_, &processor::A_, &net::A_];
}

mod _p {
    pub const CAT_BITS: usize = 2;
    pub const VAR_BITS: usize = 2;
    pub const KIND_BITS: usize = CAT_BITS + VAR_BITS;
    pub type R = u8;
    pub const CAT_MAX: R = 2;
    pub const VAR_MASK: R = R::MAX >> (R::BITS as usize - VAR_BITS);
    pub static VAR_MAXES: [R; 3] = [1, 1, 2];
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

    /// Parser errors category.
    pub const PARSER: _C = _C::new(0);

    /// Processor errors category.
    pub const PROCESSOR: _C = _C::new(1);

    /// Network errors category.
    pub const NET: _C = _C::new(2);
}


/// Error kind constants.
pub mod kind {
    use super::ErrorKind as _EK;
    use super::category as _c;

    /// Parser category error kind constants.
    pub mod parser {
        use super::_c;
        use super::_EK;

        /// Configuration file is malformed.
        pub const BAD_FILE: _EK = _EK::new(_c::PARSER, 1);
    }


    /// Processor category error kind constants.
    pub mod processor {
        use super::_c;
        use super::_EK;

        /// Processor file is malformed or missing.
        pub const BAD_FILE: _EK = _EK::new(_c::PROCESSOR, 1);
    }


    /// Net category error kind constants.
    pub mod net {
        use super::_c;
        use super::_EK;

        /// A connection was refused.
        pub const REFUSED: _EK = _EK::new(_c::NET, 1);

        /// A host answers too slowly.
        pub const SLOW_HOST: _EK = _EK::new(_c::NET, 2);
    }

}


#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_category_name() {
        use category::*;
        assert_eq!(PARSER.name(), "PARSER");
        assert_eq!(tighterror::Category::name(& PARSER), "PARSER");
        assert_eq!(PROCESSOR.name(), "PROCESSOR");
        assert_eq!(tighterror::Category::name(& PROCESSOR), "PROCESSOR");
        assert_eq!(NET.name(), "NET");
        assert_eq!(tighterror::Category::name(& NET), "NET")
    }


    #[test]
    fn test_category_display() {
        use category::*;
        assert_eq!(format!("{}", PARSER), "PARSER");
        assert_eq!(format!("{}", PROCESSOR), "PROCESSOR");
        assert_eq!(format!("{}", NET), "NET");
    }


    #[test]
    fn test_category_uniqueness() {
        use category::*;
        use ::std::collections::HashSet;
        let cats: [ErrorCategory; 3] = [PARSER, PROCESSOR, NET];
        let set: HashSet<ErrorCategory> = cats.iter().copied().collect();
        assert_eq!(set.len(), 3);
    }


    #[test]
    fn test_category_values() {
        use category::*;
        let cats: [ErrorCategory; 3] = [PARSER, PROCESSOR, NET];
        for c in cats {
            assert!(c.0 <= 2);
        }

    }


    #[test]
    fn test_err_kind_name() {
        use kind::*;
        assert_eq!(parser::BAD_FILE.name(), "BAD_FILE");
        assert_eq!(tighterror::Kind::name(& parser::BAD_FILE), "BAD_FILE");
        assert_eq!(processor::BAD_FILE.name(), "BAD_FILE");
        assert_eq!(tighterror::Kind::name(& processor::BAD_FILE), "BAD_FILE");
        assert_eq!(net::REFUSED.name(), "REFUSED");
        assert_eq!(tighterror::Kind::name(& net::REFUSED), "REFUSED");
        assert_eq!(net::SLOW_HOST.name(), "SLOW_HOST");
        assert_eq!(tighterror::Kind::name(& net::SLOW_HOST), "SLOW_HOST");
    }


    #[test]
    fn test_err_kind_display() {
        use kind::*;
        assert_eq!(format!("{}", parser::BAD_FILE), "BAD_FILE");
        assert_eq!(format!("{}", processor::BAD_FILE), "BAD_FILE");
        assert_eq!(format!("{}", net::REFUSED), "REFUSED");
        assert_eq!(format!("{}", net::SLOW_HOST), "SLOW_HOST");
    }


    #[test]
    fn test_err_kind_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [ErrorKind; 4] = [
            parser::BAD_FILE,
            processor::BAD_FILE,
            net::REFUSED,
            net::SLOW_HOST,
        ];

        let set: HashSet<ErrorKind> = errs.iter().copied().collect();
        assert_eq!(set.len(), 4);
    }


    #[test]
    fn test_err_kind_value_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [ErrorKind; 4] = [
            parser::BAD_FILE,
            processor::BAD_FILE,
            net::REFUSED,
            net::SLOW_HOST,
        ];

        let set: HashSet<_p::R> = errs.iter().map(|ec| ec.value()).collect();
        assert_eq!(set.len(), 4);
    }


    #[test]
    fn test_err_kind_category() {
        use kind::*;
        assert_eq!(parser::BAD_FILE.category(), category::PARSER);
        assert_eq!(processor::BAD_FILE.category(), category::PROCESSOR);
        assert_eq!(net::REFUSED.category(), category::NET);
        assert_eq!(net::SLOW_HOST.category(), category::NET);
    }


    #[test]
    fn test_err_kind_from_value() {
        use kind::*;
        assert_eq!(
            ErrorKind::from_value(parser::BAD_FILE.value()).unwrap(), parser::BAD_FILE
        );
        assert_eq!(
            ErrorKind::from_value(processor::BAD_FILE.value()).unwrap(),
            processor::BAD_FILE
        );
        assert_eq!(ErrorKind::from_value(net::REFUSED.value()).unwrap(), net::REFUSED);
        assert_eq!(
            ErrorKind::from_value(net::SLOW_HOST.value()).unwrap(), net::SLOW_HOST
        );
    }


    #[test]
    fn test_err_display() {
        use kind::*;
        assert_eq!(
            format!("{}", Error::from(parser::BAD_FILE)),
            "Configuration file is malformed."
        );
        assert_eq!(
            format!("{}", Error::from(processor::BAD_FILE)),
            "Processor file is malformed or missing."
        );
        assert_eq!(
            format!("{}", Error::from(net::REFUSED)), "A connection was refused."
        );
        assert_eq!(
            format!("{}", Error::from(net::SLOW_HOST)), "A host answers too slowly."
        );
    }


    #[test]
    fn test_category_types() {
        assert_eq!(ParserError::BadFile.kind(), kind::parser::BAD_FILE);
        assert_eq!(ParserError::BadFile.category(), category::PARSER);
        assert_eq!(ParserError::BadFile.name(), "BAD_FILE");
        assert_eq!(ErrorKind::from(ParserError::BadFile), kind::parser::BAD_FILE);
        assert_eq!(Error::from(ParserError::BadFile).kind(), kind::parser::BAD_FILE);
        assert_eq!(ProcessorError::BadFile.kind(), kind::processor::BAD_FILE);
        assert_eq!(ProcessorError::BadFile.category(), category::PROCESSOR);
        assert_eq!(ProcessorError::BadFile.name(), "BAD_FILE");
        assert_eq!(ErrorKind::from(ProcessorError::BadFile), kind::processor::BAD_FILE);
        assert_eq!(
            Error::from(ProcessorError::BadFile).kind(), kind::processor::BAD_FILE
        );
    }


    #[test]
    fn test_category_types_display() {
        assert_eq!(
            format!("{}", ParserError::BadFile), "Configuration file is malformed."
        );
        assert_eq!(
            format!("{}", ProcessorError::BadFile),
            "Processor file is malformed or missing."
        );
    }

}

