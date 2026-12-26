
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

#[allow(deprecated)]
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


    /// Returns the kind of an I/O error, or `None` for a kind of another category.
    pub fn io_kind(&self) -> ::core::option::Option<::std::io::ErrorKind> {
        match *self {
            kind::OTHER => ::core::option::Option::Some(::std::io::ErrorKind::Other),
            kind::NOT_FOUND => {
                ::core::option::Option::Some(::std::io::ErrorKind::NotFound)
            }

            kind::PERMISSION_DENIED => {
                ::core::option::Option::Some(::std::io::ErrorKind::PermissionDenied)
            }

            kind::CONNECTION_REFUSED => {
                ::core::option::Option::Some(::std::io::ErrorKind::ConnectionRefused)
            }

            kind::CONNECTION_RESET => {
                ::core::option::Option::Some(::std::io::ErrorKind::ConnectionReset)
            }

            kind::HOST_UNREACHABLE => {
                ::core::option::Option::Some(::std::io::ErrorKind::HostUnreachable)
            }

            kind::NETWORK_UNREACHABLE => {
                ::core::option::Option::Some(::std::io::ErrorKind::NetworkUnreachable)
            }

            kind::CONNECTION_ABORTED => {
                ::core::option::Option::Some(::std::io::ErrorKind::ConnectionAborted)
            }

            kind::NOT_CONNECTED => {
                ::core::option::Option::Some(::std::io::ErrorKind::NotConnected)
            }

            kind::ADDR_IN_USE => {
                ::core::option::Option::Some(::std::io::ErrorKind::AddrInUse)
            }

            kind::ADDR_NOT_AVAILABLE => {
                ::core::option::Option::Some(::std::io::ErrorKind::AddrNotAvailable)
            }

            kind::NETWORK_DOWN => {
                ::core::option::Option::Some(::std::io::ErrorKind::NetworkDown)
            }

            kind::BROKEN_PIPE => {
                ::core::option::Option::Some(::std::io::ErrorKind::BrokenPipe)
            }

            kind::ALREADY_EXISTS => {
                ::core::option::Option::Some(::std::io::ErrorKind::AlreadyExists)
            }

            kind::WOULD_BLOCK => {
                ::core::option::Option::Some(::std::io::ErrorKind::WouldBlock)
            }

            kind::NOT_A_DIRECTORY => {
                ::core::option::Option::Some(::std::io::ErrorKind::NotADirectory)
            }

            kind::IS_A_DIRECTORY => {
                ::core::option::Option::Some(::std::io::ErrorKind::IsADirectory)
            }

            kind::DIRECTORY_NOT_EMPTY => {
                ::core::option::Option::Some(::std::io::ErrorKind::DirectoryNotEmpty)
            }

            kind::READ_ONLY_FILESYSTEM => {
                ::core::option::Option::Some(::std::io::ErrorKind::ReadOnlyFilesystem)
            }

            kind::STALE_NETWORK_FILE_HANDLE => {
                ::core::option::Option::Some(
                    ::std::io::ErrorKind::StaleNetworkFileHandle,
                )
            }

            kind::INVALID_INPUT => {
                ::core::option::Option::Some(::std::io::ErrorKind::InvalidInput)
            }

            kind::INVALID_DATA => {
                ::core::option::Option::Some(::std::io::ErrorKind::InvalidData)
            }

            kind::TIMED_OUT => {
                ::core::option::Option::Some(::std::io::ErrorKind::TimedOut)
            }

            kind::WRITE_ZERO => {
                ::core::option::Option::Some(::std::io::ErrorKind::WriteZero)
            }

            kind::STORAGE_FULL => {
                ::core::option::Option::Some(::std::io::ErrorKind::StorageFull)
            }

            kind::NOT_SEEKABLE => {
                ::core::option::Option::Some(::std::io::ErrorKind::NotSeekable)
            }

            kind::QUOTA_EXCEEDED => {
                ::core::option::Option::Some(::std::io::ErrorKind::QuotaExceeded)
            }

            kind::FILE_TOO_LARGE => {
                ::core::option::Option::Some(::std::io::ErrorKind::FileTooLarge)
            }

            kind::RESOURCE_BUSY => {
                ::core::option::Option::Some(::std::io::ErrorKind::ResourceBusy)
            }

            kind::EXECUTABLE_FILE_BUSY => {
                ::core::option::Option::Some(::std::io::ErrorKind::ExecutableFileBusy)
            }

            kind::DEADLOCK => {
                ::core::option::Option::Some(::std::io::ErrorKind::Deadlock)
            }

            kind::CROSSES_DEVICES => {
                ::core::option::Option::Some(::std::io::ErrorKind::CrossesDevices)
            }

            kind::TOO_MANY_LINKS => {
                ::core::option::Option::Some(::std::io::ErrorKind::TooManyLinks)
            }

            kind::INVALID_FILENAME => {
                ::core::option::Option::Some(::std::io::ErrorKind::InvalidFilename)
            }

            kind::ARGUMENT_LIST_TOO_LONG => {
                ::core::option::Option::Some(::std::io::ErrorKind::ArgumentListTooLong)
            }

            kind::INTERRUPTED => {
                ::core::option::Option::Some(::std::io::ErrorKind::Interrupted)
            }

            kind::UNSUPPORTED => {
                ::core::option::Option::Some(::std::io::ErrorKind::Unsupported)
            }

            kind::UNEXPECTED_EOF => {
                ::core::option::Option::Some(::std::io::ErrorKind::UnexpectedEof)
            }

            kind::OUT_OF_MEMORY => {
                ::core::option::Option::Some(::std::io::ErrorKind::OutOfMemory)
            }

            _ => ::core::option::Option::None,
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


#[allow(deprecated)]
impl tighterror::Wraps<test_wrap_text::errors::ErrorKind> for ErrorKind {
    const CATEGORY: ErrorCategory = category::TEXT;
}


#[allow(deprecated)]
impl ::core::convert::From<test_wrap_text::errors::ErrorKind> for ErrorKind {
    #[inline]
    fn from(k: test_wrap_text::errors::ErrorKind) -> Self {
        Self::new(category::TEXT, tighterror::Kind::value(&k) as _p::R)
    }

}


#[allow(deprecated)]
impl ::core::convert::From<::std::io::ErrorKind> for ErrorKind {
    fn from(k: ::std::io::ErrorKind) -> Self {
        match k {
            ::std::io::ErrorKind::NotFound => kind::NOT_FOUND,
            ::std::io::ErrorKind::PermissionDenied => kind::PERMISSION_DENIED,
            ::std::io::ErrorKind::ConnectionRefused => kind::CONNECTION_REFUSED,
            ::std::io::ErrorKind::ConnectionReset => kind::CONNECTION_RESET,
            ::std::io::ErrorKind::HostUnreachable => kind::HOST_UNREACHABLE,
            ::std::io::ErrorKind::NetworkUnreachable => kind::NETWORK_UNREACHABLE,
            ::std::io::ErrorKind::ConnectionAborted => kind::CONNECTION_ABORTED,
            ::std::io::ErrorKind::NotConnected => kind::NOT_CONNECTED,
            ::std::io::ErrorKind::AddrInUse => kind::ADDR_IN_USE,
            ::std::io::ErrorKind::AddrNotAvailable => kind::ADDR_NOT_AVAILABLE,
            ::std::io::ErrorKind::NetworkDown => kind::NETWORK_DOWN,
            ::std::io::ErrorKind::BrokenPipe => kind::BROKEN_PIPE,
            ::std::io::ErrorKind::AlreadyExists => kind::ALREADY_EXISTS,
            ::std::io::ErrorKind::WouldBlock => kind::WOULD_BLOCK,
            ::std::io::ErrorKind::NotADirectory => kind::NOT_A_DIRECTORY,
            ::std::io::ErrorKind::IsADirectory => kind::IS_A_DIRECTORY,
            ::std::io::ErrorKind::DirectoryNotEmpty => kind::DIRECTORY_NOT_EMPTY,
            ::std::io::ErrorKind::ReadOnlyFilesystem => kind::READ_ONLY_FILESYSTEM,
            ::std::io::ErrorKind::StaleNetworkFileHandle => {
                kind::STALE_NETWORK_FILE_HANDLE
            }

            ::std::io::ErrorKind::InvalidInput => kind::INVALID_INPUT,
            ::std::io::ErrorKind::InvalidData => kind::INVALID_DATA,
            ::std::io::ErrorKind::TimedOut => kind::TIMED_OUT,
            ::std::io::ErrorKind::WriteZero => kind::WRITE_ZERO,
            ::std::io::ErrorKind::StorageFull => kind::STORAGE_FULL,
            ::std::io::ErrorKind::NotSeekable => kind::NOT_SEEKABLE,
            ::std::io::ErrorKind::QuotaExceeded => kind::QUOTA_EXCEEDED,
            ::std::io::ErrorKind::FileTooLarge => kind::FILE_TOO_LARGE,
            ::std::io::ErrorKind::ResourceBusy => kind::RESOURCE_BUSY,
            ::std::io::ErrorKind::ExecutableFileBusy => kind::EXECUTABLE_FILE_BUSY,
            ::std::io::ErrorKind::Deadlock => kind::DEADLOCK,
            ::std::io::ErrorKind::CrossesDevices => kind::CROSSES_DEVICES,
            ::std::io::ErrorKind::TooManyLinks => kind::TOO_MANY_LINKS,
            ::std::io::ErrorKind::InvalidFilename => kind::INVALID_FILENAME,
            ::std::io::ErrorKind::ArgumentListTooLong => kind::ARGUMENT_LIST_TOO_LONG,
            ::std::io::ErrorKind::Interrupted => kind::INTERRUPTED,
            ::std::io::ErrorKind::Unsupported => kind::UNSUPPORTED,
            ::std::io::ErrorKind::UnexpectedEof => kind::UNEXPECTED_EOF,
            ::std::io::ErrorKind::OutOfMemory => kind::OUT_OF_MEMORY,
            _ => kind::OTHER,
        }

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


#[allow(deprecated)]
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


impl ::core::convert::From<::std::io::Error> for Error {
    #[inline]
    fn from(e: ::std::io::Error) -> Self {
        Self(::core::convert::Into::into(e.kind()))
    }

}

mod _cn {
    pub const TEXT: &str = "TEXT";
    pub const OS: &str = "OS";
    pub const GENERAL: &str = "GENERAL";
    pub static A_: [&str; 3] = [TEXT, OS, GENERAL];
}

mod _n {
    pub(crate) mod os {
        pub(crate) const OTHER: &str = "OTHER";
        pub(crate) const NOT_FOUND: &str = "NOT_FOUND";
        pub(crate) const PERMISSION_DENIED: &str = "PERMISSION_DENIED";
        pub(crate) const CONNECTION_REFUSED: &str = "CONNECTION_REFUSED";
        pub(crate) const CONNECTION_RESET: &str = "CONNECTION_RESET";
        pub(crate) const HOST_UNREACHABLE: &str = "HOST_UNREACHABLE";
        pub(crate) const NETWORK_UNREACHABLE: &str = "NETWORK_UNREACHABLE";
        pub(crate) const CONNECTION_ABORTED: &str = "CONNECTION_ABORTED";
        pub(crate) const NOT_CONNECTED: &str = "NOT_CONNECTED";
        pub(crate) const ADDR_IN_USE: &str = "ADDR_IN_USE";
        pub(crate) const ADDR_NOT_AVAILABLE: &str = "ADDR_NOT_AVAILABLE";
        pub(crate) const NETWORK_DOWN: &str = "NETWORK_DOWN";
        pub(crate) const BROKEN_PIPE: &str = "BROKEN_PIPE";
        pub(crate) const ALREADY_EXISTS: &str = "ALREADY_EXISTS";
        pub(crate) const WOULD_BLOCK: &str = "WOULD_BLOCK";
        pub(crate) const NOT_A_DIRECTORY: &str = "NOT_A_DIRECTORY";
        pub(crate) const IS_A_DIRECTORY: &str = "IS_A_DIRECTORY";
        pub(crate) const DIRECTORY_NOT_EMPTY: &str = "DIRECTORY_NOT_EMPTY";
        pub(crate) const READ_ONLY_FILESYSTEM: &str = "READ_ONLY_FILESYSTEM";
        pub(crate) const STALE_NETWORK_FILE_HANDLE: &str = "STALE_NETWORK_FILE_HANDLE";
        pub(crate) const INVALID_INPUT: &str = "INVALID_INPUT";
        pub(crate) const INVALID_DATA: &str = "INVALID_DATA";
        pub(crate) const TIMED_OUT: &str = "TIMED_OUT";
        pub(crate) const WRITE_ZERO: &str = "WRITE_ZERO";
        pub(crate) const STORAGE_FULL: &str = "STORAGE_FULL";
        pub(crate) const NOT_SEEKABLE: &str = "NOT_SEEKABLE";
        pub(crate) const QUOTA_EXCEEDED: &str = "QUOTA_EXCEEDED";
        pub(crate) const FILE_TOO_LARGE: &str = "FILE_TOO_LARGE";
        pub(crate) const RESOURCE_BUSY: &str = "RESOURCE_BUSY";
        pub(crate) const EXECUTABLE_FILE_BUSY: &str = "EXECUTABLE_FILE_BUSY";
        pub(crate) const DEADLOCK: &str = "DEADLOCK";
        pub(crate) const CROSSES_DEVICES: &str = "CROSSES_DEVICES";
        pub(crate) const TOO_MANY_LINKS: &str = "TOO_MANY_LINKS";
        pub(crate) const INVALID_FILENAME: &str = "INVALID_FILENAME";
        pub(crate) const ARGUMENT_LIST_TOO_LONG: &str = "ARGUMENT_LIST_TOO_LONG";
        pub(crate) const INTERRUPTED: &str = "INTERRUPTED";
        pub(crate) const UNSUPPORTED: &str = "UNSUPPORTED";
        pub(crate) const UNEXPECTED_EOF: &str = "UNEXPECTED_EOF";
        pub(crate) const OUT_OF_MEMORY: &str = "OUT_OF_MEMORY";
        pub static A_: [&str; 40] = [
            "",
            OTHER,
            NOT_FOUND,
            PERMISSION_DENIED,
            CONNECTION_REFUSED,
            CONNECTION_RESET,
            HOST_UNREACHABLE,
            NETWORK_UNREACHABLE,
            CONNECTION_ABORTED,
            NOT_CONNECTED,
            ADDR_IN_USE,
            ADDR_NOT_AVAILABLE,
            NETWORK_DOWN,
            BROKEN_PIPE,
            ALREADY_EXISTS,
            WOULD_BLOCK,
            NOT_A_DIRECTORY,
            IS_A_DIRECTORY,
            DIRECTORY_NOT_EMPTY,
            READ_ONLY_FILESYSTEM,
            STALE_NETWORK_FILE_HANDLE,
            INVALID_INPUT,
            INVALID_DATA,
            TIMED_OUT,
            WRITE_ZERO,
            STORAGE_FULL,
            NOT_SEEKABLE,
            QUOTA_EXCEEDED,
            FILE_TOO_LARGE,
            RESOURCE_BUSY,
            EXECUTABLE_FILE_BUSY,
            DEADLOCK,
            CROSSES_DEVICES,
            TOO_MANY_LINKS,
            INVALID_FILENAME,
            ARGUMENT_LIST_TOO_LONG,
            INTERRUPTED,
            UNSUPPORTED,
            UNEXPECTED_EOF,
            OUT_OF_MEMORY,
        ];

    }

    pub(crate) mod general {
        pub(crate) const BAD_ARG: &str = "BAD_ARG";
        pub static A_: [&str; 2] = ["", BAD_ARG];
    }

    pub static A_: [&[&str]; 3] = [&[], &os::A_, &general::A_];
}

mod _d {
    pub(crate) mod os {
        pub(crate) const OTHER: &str = "other error";
        pub(crate) const NOT_FOUND: &str = "entity not found";
        pub(crate) const PERMISSION_DENIED: &str = "permission denied";
        pub(crate) const CONNECTION_REFUSED: &str = "connection refused";
        pub(crate) const CONNECTION_RESET: &str = "connection reset";
        pub(crate) const HOST_UNREACHABLE: &str = "host unreachable";
        pub(crate) const NETWORK_UNREACHABLE: &str = "network unreachable";
        pub(crate) const CONNECTION_ABORTED: &str = "connection aborted";
        pub(crate) const NOT_CONNECTED: &str = "not connected";
        pub(crate) const ADDR_IN_USE: &str = "address in use";
        pub(crate) const ADDR_NOT_AVAILABLE: &str = "address not available";
        pub(crate) const NETWORK_DOWN: &str = "network down";
        pub(crate) const BROKEN_PIPE: &str = "broken pipe";
        pub(crate) const ALREADY_EXISTS: &str = "entity already exists";
        pub(crate) const WOULD_BLOCK: &str = "operation would block";
        pub(crate) const NOT_A_DIRECTORY: &str = "not a directory";
        pub(crate) const IS_A_DIRECTORY: &str = "is a directory";
        pub(crate) const DIRECTORY_NOT_EMPTY: &str = "directory not empty";
        pub(crate) const READ_ONLY_FILESYSTEM: &str = "read-only filesystem or storage medium";
        pub(crate) const STALE_NETWORK_FILE_HANDLE: &str = "stale network file handle";
        pub(crate) const INVALID_INPUT: &str = "invalid input parameter";
        pub(crate) const INVALID_DATA: &str = "invalid data";
        pub(crate) const TIMED_OUT: &str = "timed out";
        pub(crate) const WRITE_ZERO: &str = "write zero";
        pub(crate) const STORAGE_FULL: &str = "no storage space";
        pub(crate) const NOT_SEEKABLE: &str = "seek on unseekable file";
        pub(crate) const QUOTA_EXCEEDED: &str = "quota exceeded";
        pub(crate) const FILE_TOO_LARGE: &str = "file too large";
        pub(crate) const RESOURCE_BUSY: &str = "resource busy";
        pub(crate) const EXECUTABLE_FILE_BUSY: &str = "executable file busy";
        pub(crate) const DEADLOCK: &str = "deadlock";
        pub(crate) const CROSSES_DEVICES: &str = "cross-device link or rename";
        pub(crate) const TOO_MANY_LINKS: &str = "too many links";
        pub(crate) const INVALID_FILENAME: &str = "invalid filename";
        pub(crate) const ARGUMENT_LIST_TOO_LONG: &str = "argument list too long";
        pub(crate) const INTERRUPTED: &str = "operation interrupted";
        pub(crate) const UNSUPPORTED: &str = "unsupported";
        pub(crate) const UNEXPECTED_EOF: &str = "unexpected end of file";
        pub(crate) const OUT_OF_MEMORY: &str = "out of memory";
        pub static A_: [&str; 40] = [
            "",
            OTHER,
            NOT_FOUND,
            PERMISSION_DENIED,
            CONNECTION_REFUSED,
            CONNECTION_RESET,
            HOST_UNREACHABLE,
            NETWORK_UNREACHABLE,
            CONNECTION_ABORTED,
            NOT_CONNECTED,
            ADDR_IN_USE,
            ADDR_NOT_AVAILABLE,
            NETWORK_DOWN,
            BROKEN_PIPE,
            ALREADY_EXISTS,
            WOULD_BLOCK,
            NOT_A_DIRECTORY,
            IS_A_DIRECTORY,
            DIRECTORY_NOT_EMPTY,
            READ_ONLY_FILESYSTEM,
            STALE_NETWORK_FILE_HANDLE,
            INVALID_INPUT,
            INVALID_DATA,
            TIMED_OUT,
            WRITE_ZERO,
            STORAGE_FULL,
            NOT_SEEKABLE,
            QUOTA_EXCEEDED,
            FILE_TOO_LARGE,
            RESOURCE_BUSY,
            EXECUTABLE_FILE_BUSY,
            DEADLOCK,
            CROSSES_DEVICES,
            TOO_MANY_LINKS,
            INVALID_FILENAME,
            ARGUMENT_LIST_TOO_LONG,
            INTERRUPTED,
            UNSUPPORTED,
            UNEXPECTED_EOF,
            OUT_OF_MEMORY,
        ];

    }

    pub(crate) mod general {
        use super::super::_n;
        const BAD_ARG: &str = _n::general::BAD_ARG;
        pub static A_: [&str; 2] = ["", BAD_ARG];
    }

    pub static A_: [&[&str]; 3] = [&[], &os::A_, &general::A_];
}

mod _p {
    pub const CAT_BITS: usize = 2;
    pub const VAR_BITS: usize = var_bits(6, &super::ErrorKind::WRAPPED_BITS);
    pub const KIND_BITS: usize = CAT_BITS + VAR_BITS;
    pub type R = <::tighterror::Bits<KIND_BITS> as ::tighterror::Repr>::R;
    pub const CAT_MAX: R = 2;
    pub const VAR_MASK: R = R::MAX >> (R::BITS as usize - VAR_BITS);
    pub static VAR_MAXES: [R; 3] = [0, 39, 1];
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
#[allow(deprecated)]
pub mod category {
    use super::ErrorCategory as _C;

    #[deprecated(note = "the text errors move to a crate of their own")]
    pub const TEXT: _C = _C::new(0);

    #[deprecated(note = "the crate does no I/O")]
    pub const OS: _C = _C::new(1);
    pub const GENERAL: _C = _C::new(2);
}


/// Error kind constants.
#[allow(deprecated)]
pub mod kind {
    use super::ErrorKind as _EK;
    use super::category as _c;

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::Other`] kind, and the kinds that have no constant of their own.
    pub const OTHER: _EK = _EK::new(_c::OS, 1);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::NotFound`] kind.
    pub const NOT_FOUND: _EK = _EK::new(_c::OS, 2);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::PermissionDenied`] kind.
    pub const PERMISSION_DENIED: _EK = _EK::new(_c::OS, 3);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::ConnectionRefused`] kind.
    pub const CONNECTION_REFUSED: _EK = _EK::new(_c::OS, 4);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::ConnectionReset`] kind.
    pub const CONNECTION_RESET: _EK = _EK::new(_c::OS, 5);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::HostUnreachable`] kind.
    pub const HOST_UNREACHABLE: _EK = _EK::new(_c::OS, 6);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::NetworkUnreachable`] kind.
    pub const NETWORK_UNREACHABLE: _EK = _EK::new(_c::OS, 7);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::ConnectionAborted`] kind.
    pub const CONNECTION_ABORTED: _EK = _EK::new(_c::OS, 8);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::NotConnected`] kind.
    pub const NOT_CONNECTED: _EK = _EK::new(_c::OS, 9);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::AddrInUse`] kind.
    pub const ADDR_IN_USE: _EK = _EK::new(_c::OS, 10);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::AddrNotAvailable`] kind.
    pub const ADDR_NOT_AVAILABLE: _EK = _EK::new(_c::OS, 11);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::NetworkDown`] kind.
    pub const NETWORK_DOWN: _EK = _EK::new(_c::OS, 12);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::BrokenPipe`] kind.
    pub const BROKEN_PIPE: _EK = _EK::new(_c::OS, 13);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::AlreadyExists`] kind.
    pub const ALREADY_EXISTS: _EK = _EK::new(_c::OS, 14);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::WouldBlock`] kind.
    pub const WOULD_BLOCK: _EK = _EK::new(_c::OS, 15);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::NotADirectory`] kind.
    pub const NOT_A_DIRECTORY: _EK = _EK::new(_c::OS, 16);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::IsADirectory`] kind.
    pub const IS_A_DIRECTORY: _EK = _EK::new(_c::OS, 17);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::DirectoryNotEmpty`] kind.
    pub const DIRECTORY_NOT_EMPTY: _EK = _EK::new(_c::OS, 18);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::ReadOnlyFilesystem`] kind.
    pub const READ_ONLY_FILESYSTEM: _EK = _EK::new(_c::OS, 19);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::StaleNetworkFileHandle`] kind.
    pub const STALE_NETWORK_FILE_HANDLE: _EK = _EK::new(_c::OS, 20);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::InvalidInput`] kind.
    pub const INVALID_INPUT: _EK = _EK::new(_c::OS, 21);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::InvalidData`] kind.
    pub const INVALID_DATA: _EK = _EK::new(_c::OS, 22);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::TimedOut`] kind.
    pub const TIMED_OUT: _EK = _EK::new(_c::OS, 23);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::WriteZero`] kind.
    pub const WRITE_ZERO: _EK = _EK::new(_c::OS, 24);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::StorageFull`] kind.
    pub const STORAGE_FULL: _EK = _EK::new(_c::OS, 25);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::NotSeekable`] kind.
    pub const NOT_SEEKABLE: _EK = _EK::new(_c::OS, 26);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::QuotaExceeded`] kind.
    pub const QUOTA_EXCEEDED: _EK = _EK::new(_c::OS, 27);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::FileTooLarge`] kind.
    pub const FILE_TOO_LARGE: _EK = _EK::new(_c::OS, 28);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::ResourceBusy`] kind.
    pub const RESOURCE_BUSY: _EK = _EK::new(_c::OS, 29);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::ExecutableFileBusy`] kind.
    pub const EXECUTABLE_FILE_BUSY: _EK = _EK::new(_c::OS, 30);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::Deadlock`] kind.
    pub const DEADLOCK: _EK = _EK::new(_c::OS, 31);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::CrossesDevices`] kind.
    pub const CROSSES_DEVICES: _EK = _EK::new(_c::OS, 32);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::TooManyLinks`] kind.
    pub const TOO_MANY_LINKS: _EK = _EK::new(_c::OS, 33);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::InvalidFilename`] kind.
    pub const INVALID_FILENAME: _EK = _EK::new(_c::OS, 34);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::ArgumentListTooLong`] kind.
    pub const ARGUMENT_LIST_TOO_LONG: _EK = _EK::new(_c::OS, 35);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::Interrupted`] kind.
    pub const INTERRUPTED: _EK = _EK::new(_c::OS, 36);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::Unsupported`] kind.
    pub const UNSUPPORTED: _EK = _EK::new(_c::OS, 37);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::UnexpectedEof`] kind.
    pub const UNEXPECTED_EOF: _EK = _EK::new(_c::OS, 38);

    #[deprecated(note = "the crate does no I/O")]
    /// The [`std::io::ErrorKind::OutOfMemory`] kind.
    pub const OUT_OF_MEMORY: _EK = _EK::new(_c::OS, 39);
    pub const BAD_ARG: _EK = _EK::new(_c::GENERAL, 1);
}


#[cfg(test)]
#[allow(deprecated)]
mod test {
    use super::*;

    #[test]
    fn test_category_name() {
        use category::*;
        assert_eq!(TEXT.name(), "TEXT");
        assert_eq!(tighterror::Category::name(& TEXT), "TEXT");
        assert_eq!(OS.name(), "OS");
        assert_eq!(tighterror::Category::name(& OS), "OS");
        assert_eq!(GENERAL.name(), "GENERAL");
        assert_eq!(tighterror::Category::name(& GENERAL), "GENERAL")
    }


    #[test]
    fn test_category_display() {
        use category::*;
        assert_eq!(format!("{}", TEXT), "TEXT");
        assert_eq!(format!("{}", OS), "OS");
        assert_eq!(format!("{}", GENERAL), "GENERAL");
    }


    #[test]
    fn test_category_uniqueness() {
        use category::*;
        use ::std::collections::HashSet;
        let cats: [ErrorCategory; 3] = [TEXT, OS, GENERAL];
        let set: HashSet<ErrorCategory> = cats.iter().copied().collect();
        assert_eq!(set.len(), 3);
    }


    #[test]
    fn test_category_values() {
        use category::*;
        let cats: [ErrorCategory; 3] = [TEXT, OS, GENERAL];
        for c in cats {
            assert!(c.0 <= 2);
        }

    }


    #[test]
    fn test_err_kind_name() {
        use kind::*;
        assert_eq!(OTHER.name(), "OTHER");
        assert_eq!(tighterror::Kind::name(& OTHER), "OTHER");
        assert_eq!(NOT_FOUND.name(), "NOT_FOUND");
        assert_eq!(tighterror::Kind::name(& NOT_FOUND), "NOT_FOUND");
        assert_eq!(PERMISSION_DENIED.name(), "PERMISSION_DENIED");
        assert_eq!(tighterror::Kind::name(& PERMISSION_DENIED), "PERMISSION_DENIED");
        assert_eq!(CONNECTION_REFUSED.name(), "CONNECTION_REFUSED");
        assert_eq!(tighterror::Kind::name(& CONNECTION_REFUSED), "CONNECTION_REFUSED");
        assert_eq!(CONNECTION_RESET.name(), "CONNECTION_RESET");
        assert_eq!(tighterror::Kind::name(& CONNECTION_RESET), "CONNECTION_RESET");
        assert_eq!(HOST_UNREACHABLE.name(), "HOST_UNREACHABLE");
        assert_eq!(tighterror::Kind::name(& HOST_UNREACHABLE), "HOST_UNREACHABLE");
        assert_eq!(NETWORK_UNREACHABLE.name(), "NETWORK_UNREACHABLE");
        assert_eq!(tighterror::Kind::name(& NETWORK_UNREACHABLE), "NETWORK_UNREACHABLE");
        assert_eq!(CONNECTION_ABORTED.name(), "CONNECTION_ABORTED");
        assert_eq!(tighterror::Kind::name(& CONNECTION_ABORTED), "CONNECTION_ABORTED");
        assert_eq!(NOT_CONNECTED.name(), "NOT_CONNECTED");
        assert_eq!(tighterror::Kind::name(& NOT_CONNECTED), "NOT_CONNECTED");
        assert_eq!(ADDR_IN_USE.name(), "ADDR_IN_USE");
        assert_eq!(tighterror::Kind::name(& ADDR_IN_USE), "ADDR_IN_USE");
        assert_eq!(ADDR_NOT_AVAILABLE.name(), "ADDR_NOT_AVAILABLE");
        assert_eq!(tighterror::Kind::name(& ADDR_NOT_AVAILABLE), "ADDR_NOT_AVAILABLE");
        assert_eq!(NETWORK_DOWN.name(), "NETWORK_DOWN");
        assert_eq!(tighterror::Kind::name(& NETWORK_DOWN), "NETWORK_DOWN");
        assert_eq!(BROKEN_PIPE.name(), "BROKEN_PIPE");
        assert_eq!(tighterror::Kind::name(& BROKEN_PIPE), "BROKEN_PIPE");
        assert_eq!(ALREADY_EXISTS.name(), "ALREADY_EXISTS");
        assert_eq!(tighterror::Kind::name(& ALREADY_EXISTS), "ALREADY_EXISTS");
        assert_eq!(WOULD_BLOCK.name(), "WOULD_BLOCK");
        assert_eq!(tighterror::Kind::name(& WOULD_BLOCK), "WOULD_BLOCK");
        assert_eq!(NOT_A_DIRECTORY.name(), "NOT_A_DIRECTORY");
        assert_eq!(tighterror::Kind::name(& NOT_A_DIRECTORY), "NOT_A_DIRECTORY");
        assert_eq!(IS_A_DIRECTORY.name(), "IS_A_DIRECTORY");
        assert_eq!(tighterror::Kind::name(& IS_A_DIRECTORY), "IS_A_DIRECTORY");
        assert_eq!(DIRECTORY_NOT_EMPTY.name(), "DIRECTORY_NOT_EMPTY");
        assert_eq!(tighterror::Kind::name(& DIRECTORY_NOT_EMPTY), "DIRECTORY_NOT_EMPTY");
        assert_eq!(READ_ONLY_FILESYSTEM.name(), "READ_ONLY_FILESYSTEM");
        assert_eq!(
            tighterror::Kind::name(& READ_ONLY_FILESYSTEM), "READ_ONLY_FILESYSTEM"
        );
        assert_eq!(STALE_NETWORK_FILE_HANDLE.name(), "STALE_NETWORK_FILE_HANDLE");
        assert_eq!(
            tighterror::Kind::name(& STALE_NETWORK_FILE_HANDLE),
            "STALE_NETWORK_FILE_HANDLE"
        );
        assert_eq!(INVALID_INPUT.name(), "INVALID_INPUT");
        assert_eq!(tighterror::Kind::name(& INVALID_INPUT), "INVALID_INPUT");
        assert_eq!(INVALID_DATA.name(), "INVALID_DATA");
        assert_eq!(tighterror::Kind::name(& INVALID_DATA), "INVALID_DATA");
        assert_eq!(TIMED_OUT.name(), "TIMED_OUT");
        assert_eq!(tighterror::Kind::name(& TIMED_OUT), "TIMED_OUT");
        assert_eq!(WRITE_ZERO.name(), "WRITE_ZERO");
        assert_eq!(tighterror::Kind::name(& WRITE_ZERO), "WRITE_ZERO");
        assert_eq!(STORAGE_FULL.name(), "STORAGE_FULL");
        assert_eq!(tighterror::Kind::name(& STORAGE_FULL), "STORAGE_FULL");
        assert_eq!(NOT_SEEKABLE.name(), "NOT_SEEKABLE");
        assert_eq!(tighterror::Kind::name(& NOT_SEEKABLE), "NOT_SEEKABLE");
        assert_eq!(QUOTA_EXCEEDED.name(), "QUOTA_EXCEEDED");
        assert_eq!(tighterror::Kind::name(& QUOTA_EXCEEDED), "QUOTA_EXCEEDED");
        assert_eq!(FILE_TOO_LARGE.name(), "FILE_TOO_LARGE");
        assert_eq!(tighterror::Kind::name(& FILE_TOO_LARGE), "FILE_TOO_LARGE");
        assert_eq!(RESOURCE_BUSY.name(), "RESOURCE_BUSY");
        assert_eq!(tighterror::Kind::name(& RESOURCE_BUSY), "RESOURCE_BUSY");
        assert_eq!(EXECUTABLE_FILE_BUSY.name(), "EXECUTABLE_FILE_BUSY");
        assert_eq!(
            tighterror::Kind::name(& EXECUTABLE_FILE_BUSY), "EXECUTABLE_FILE_BUSY"
        );
        assert_eq!(DEADLOCK.name(), "DEADLOCK");
        assert_eq!(tighterror::Kind::name(& DEADLOCK), "DEADLOCK");
        assert_eq!(CROSSES_DEVICES.name(), "CROSSES_DEVICES");
        assert_eq!(tighterror::Kind::name(& CROSSES_DEVICES), "CROSSES_DEVICES");
        assert_eq!(TOO_MANY_LINKS.name(), "TOO_MANY_LINKS");
        assert_eq!(tighterror::Kind::name(& TOO_MANY_LINKS), "TOO_MANY_LINKS");
        assert_eq!(INVALID_FILENAME.name(), "INVALID_FILENAME");
        assert_eq!(tighterror::Kind::name(& INVALID_FILENAME), "INVALID_FILENAME");
        assert_eq!(ARGUMENT_LIST_TOO_LONG.name(), "ARGUMENT_LIST_TOO_LONG");
        assert_eq!(
            tighterror::Kind::name(& ARGUMENT_LIST_TOO_LONG), "ARGUMENT_LIST_TOO_LONG"
        );
        assert_eq!(INTERRUPTED.name(), "INTERRUPTED");
        assert_eq!(tighterror::Kind::name(& INTERRUPTED), "INTERRUPTED");
        assert_eq!(UNSUPPORTED.name(), "UNSUPPORTED");
        assert_eq!(tighterror::Kind::name(& UNSUPPORTED), "UNSUPPORTED");
        assert_eq!(UNEXPECTED_EOF.name(), "UNEXPECTED_EOF");
        assert_eq!(tighterror::Kind::name(& UNEXPECTED_EOF), "UNEXPECTED_EOF");
        assert_eq!(OUT_OF_MEMORY.name(), "OUT_OF_MEMORY");
        assert_eq!(tighterror::Kind::name(& OUT_OF_MEMORY), "OUT_OF_MEMORY");
        assert_eq!(BAD_ARG.name(), "BAD_ARG");
        assert_eq!(tighterror::Kind::name(& BAD_ARG), "BAD_ARG");
    }


    #[test]
    fn test_err_kind_display() {
        use kind::*;
        assert_eq!(format!("{}", OTHER), "OTHER");
        assert_eq!(format!("{}", NOT_FOUND), "NOT_FOUND");
        assert_eq!(format!("{}", PERMISSION_DENIED), "PERMISSION_DENIED");
        assert_eq!(format!("{}", CONNECTION_REFUSED), "CONNECTION_REFUSED");
        assert_eq!(format!("{}", CONNECTION_RESET), "CONNECTION_RESET");
        assert_eq!(format!("{}", HOST_UNREACHABLE), "HOST_UNREACHABLE");
        assert_eq!(format!("{}", NETWORK_UNREACHABLE), "NETWORK_UNREACHABLE");
        assert_eq!(format!("{}", CONNECTION_ABORTED), "CONNECTION_ABORTED");
        assert_eq!(format!("{}", NOT_CONNECTED), "NOT_CONNECTED");
        assert_eq!(format!("{}", ADDR_IN_USE), "ADDR_IN_USE");
        assert_eq!(format!("{}", ADDR_NOT_AVAILABLE), "ADDR_NOT_AVAILABLE");
        assert_eq!(format!("{}", NETWORK_DOWN), "NETWORK_DOWN");
        assert_eq!(format!("{}", BROKEN_PIPE), "BROKEN_PIPE");
        assert_eq!(format!("{}", ALREADY_EXISTS), "ALREADY_EXISTS");
        assert_eq!(format!("{}", WOULD_BLOCK), "WOULD_BLOCK");
        assert_eq!(format!("{}", NOT_A_DIRECTORY), "NOT_A_DIRECTORY");
        assert_eq!(format!("{}", IS_A_DIRECTORY), "IS_A_DIRECTORY");
        assert_eq!(format!("{}", DIRECTORY_NOT_EMPTY), "DIRECTORY_NOT_EMPTY");
        assert_eq!(format!("{}", READ_ONLY_FILESYSTEM), "READ_ONLY_FILESYSTEM");
        assert_eq!(
            format!("{}", STALE_NETWORK_FILE_HANDLE), "STALE_NETWORK_FILE_HANDLE"
        );
        assert_eq!(format!("{}", INVALID_INPUT), "INVALID_INPUT");
        assert_eq!(format!("{}", INVALID_DATA), "INVALID_DATA");
        assert_eq!(format!("{}", TIMED_OUT), "TIMED_OUT");
        assert_eq!(format!("{}", WRITE_ZERO), "WRITE_ZERO");
        assert_eq!(format!("{}", STORAGE_FULL), "STORAGE_FULL");
        assert_eq!(format!("{}", NOT_SEEKABLE), "NOT_SEEKABLE");
        assert_eq!(format!("{}", QUOTA_EXCEEDED), "QUOTA_EXCEEDED");
        assert_eq!(format!("{}", FILE_TOO_LARGE), "FILE_TOO_LARGE");
        assert_eq!(format!("{}", RESOURCE_BUSY), "RESOURCE_BUSY");
        assert_eq!(format!("{}", EXECUTABLE_FILE_BUSY), "EXECUTABLE_FILE_BUSY");
        assert_eq!(format!("{}", DEADLOCK), "DEADLOCK");
        assert_eq!(format!("{}", CROSSES_DEVICES), "CROSSES_DEVICES");
        assert_eq!(format!("{}", TOO_MANY_LINKS), "TOO_MANY_LINKS");
        assert_eq!(format!("{}", INVALID_FILENAME), "INVALID_FILENAME");
        assert_eq!(format!("{}", ARGUMENT_LIST_TOO_LONG), "ARGUMENT_LIST_TOO_LONG");
        assert_eq!(format!("{}", INTERRUPTED), "INTERRUPTED");
        assert_eq!(format!("{}", UNSUPPORTED), "UNSUPPORTED");
        assert_eq!(format!("{}", UNEXPECTED_EOF), "UNEXPECTED_EOF");
        assert_eq!(format!("{}", OUT_OF_MEMORY), "OUT_OF_MEMORY");
        assert_eq!(format!("{}", BAD_ARG), "BAD_ARG");
    }


    #[test]
    fn test_err_kind_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [ErrorKind; 40] = [
            OTHER,
            NOT_FOUND,
            PERMISSION_DENIED,
            CONNECTION_REFUSED,
            CONNECTION_RESET,
            HOST_UNREACHABLE,
            NETWORK_UNREACHABLE,
            CONNECTION_ABORTED,
            NOT_CONNECTED,
            ADDR_IN_USE,
            ADDR_NOT_AVAILABLE,
            NETWORK_DOWN,
            BROKEN_PIPE,
            ALREADY_EXISTS,
            WOULD_BLOCK,
            NOT_A_DIRECTORY,
            IS_A_DIRECTORY,
            DIRECTORY_NOT_EMPTY,
            READ_ONLY_FILESYSTEM,
            STALE_NETWORK_FILE_HANDLE,
            INVALID_INPUT,
            INVALID_DATA,
            TIMED_OUT,
            WRITE_ZERO,
            STORAGE_FULL,
            NOT_SEEKABLE,
            QUOTA_EXCEEDED,
            FILE_TOO_LARGE,
            RESOURCE_BUSY,
            EXECUTABLE_FILE_BUSY,
            DEADLOCK,
            CROSSES_DEVICES,
            TOO_MANY_LINKS,
            INVALID_FILENAME,
            ARGUMENT_LIST_TOO_LONG,
            INTERRUPTED,
            UNSUPPORTED,
            UNEXPECTED_EOF,
            OUT_OF_MEMORY,
            BAD_ARG,
        ];

        let set: HashSet<ErrorKind> = errs.iter().copied().collect();
        assert_eq!(set.len(), 40);
    }


    #[test]
    fn test_err_kind_value_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [ErrorKind; 40] = [
            OTHER,
            NOT_FOUND,
            PERMISSION_DENIED,
            CONNECTION_REFUSED,
            CONNECTION_RESET,
            HOST_UNREACHABLE,
            NETWORK_UNREACHABLE,
            CONNECTION_ABORTED,
            NOT_CONNECTED,
            ADDR_IN_USE,
            ADDR_NOT_AVAILABLE,
            NETWORK_DOWN,
            BROKEN_PIPE,
            ALREADY_EXISTS,
            WOULD_BLOCK,
            NOT_A_DIRECTORY,
            IS_A_DIRECTORY,
            DIRECTORY_NOT_EMPTY,
            READ_ONLY_FILESYSTEM,
            STALE_NETWORK_FILE_HANDLE,
            INVALID_INPUT,
            INVALID_DATA,
            TIMED_OUT,
            WRITE_ZERO,
            STORAGE_FULL,
            NOT_SEEKABLE,
            QUOTA_EXCEEDED,
            FILE_TOO_LARGE,
            RESOURCE_BUSY,
            EXECUTABLE_FILE_BUSY,
            DEADLOCK,
            CROSSES_DEVICES,
            TOO_MANY_LINKS,
            INVALID_FILENAME,
            ARGUMENT_LIST_TOO_LONG,
            INTERRUPTED,
            UNSUPPORTED,
            UNEXPECTED_EOF,
            OUT_OF_MEMORY,
            BAD_ARG,
        ];

        let set: HashSet<_p::R> = errs.iter().map(|ec| ec.value()).collect();
        assert_eq!(set.len(), 40);
    }


    #[test]
    fn test_err_kind_category() {
        use kind::*;
        assert_eq!(OTHER.category(), category::OS);
        assert_eq!(NOT_FOUND.category(), category::OS);
        assert_eq!(PERMISSION_DENIED.category(), category::OS);
        assert_eq!(CONNECTION_REFUSED.category(), category::OS);
        assert_eq!(CONNECTION_RESET.category(), category::OS);
        assert_eq!(HOST_UNREACHABLE.category(), category::OS);
        assert_eq!(NETWORK_UNREACHABLE.category(), category::OS);
        assert_eq!(CONNECTION_ABORTED.category(), category::OS);
        assert_eq!(NOT_CONNECTED.category(), category::OS);
        assert_eq!(ADDR_IN_USE.category(), category::OS);
        assert_eq!(ADDR_NOT_AVAILABLE.category(), category::OS);
        assert_eq!(NETWORK_DOWN.category(), category::OS);
        assert_eq!(BROKEN_PIPE.category(), category::OS);
        assert_eq!(ALREADY_EXISTS.category(), category::OS);
        assert_eq!(WOULD_BLOCK.category(), category::OS);
        assert_eq!(NOT_A_DIRECTORY.category(), category::OS);
        assert_eq!(IS_A_DIRECTORY.category(), category::OS);
        assert_eq!(DIRECTORY_NOT_EMPTY.category(), category::OS);
        assert_eq!(READ_ONLY_FILESYSTEM.category(), category::OS);
        assert_eq!(STALE_NETWORK_FILE_HANDLE.category(), category::OS);
        assert_eq!(INVALID_INPUT.category(), category::OS);
        assert_eq!(INVALID_DATA.category(), category::OS);
        assert_eq!(TIMED_OUT.category(), category::OS);
        assert_eq!(WRITE_ZERO.category(), category::OS);
        assert_eq!(STORAGE_FULL.category(), category::OS);
        assert_eq!(NOT_SEEKABLE.category(), category::OS);
        assert_eq!(QUOTA_EXCEEDED.category(), category::OS);
        assert_eq!(FILE_TOO_LARGE.category(), category::OS);
        assert_eq!(RESOURCE_BUSY.category(), category::OS);
        assert_eq!(EXECUTABLE_FILE_BUSY.category(), category::OS);
        assert_eq!(DEADLOCK.category(), category::OS);
        assert_eq!(CROSSES_DEVICES.category(), category::OS);
        assert_eq!(TOO_MANY_LINKS.category(), category::OS);
        assert_eq!(INVALID_FILENAME.category(), category::OS);
        assert_eq!(ARGUMENT_LIST_TOO_LONG.category(), category::OS);
        assert_eq!(INTERRUPTED.category(), category::OS);
        assert_eq!(UNSUPPORTED.category(), category::OS);
        assert_eq!(UNEXPECTED_EOF.category(), category::OS);
        assert_eq!(OUT_OF_MEMORY.category(), category::OS);
        assert_eq!(BAD_ARG.category(), category::GENERAL);
    }


    #[test]
    fn test_err_kind_from_value() {
        use kind::*;
        assert_eq!(ErrorKind::from_value(OTHER.value()).unwrap(), OTHER);
        assert_eq!(ErrorKind::from_value(NOT_FOUND.value()).unwrap(), NOT_FOUND);
        assert_eq!(
            ErrorKind::from_value(PERMISSION_DENIED.value()).unwrap(), PERMISSION_DENIED
        );
        assert_eq!(
            ErrorKind::from_value(CONNECTION_REFUSED.value()).unwrap(),
            CONNECTION_REFUSED
        );
        assert_eq!(
            ErrorKind::from_value(CONNECTION_RESET.value()).unwrap(), CONNECTION_RESET
        );
        assert_eq!(
            ErrorKind::from_value(HOST_UNREACHABLE.value()).unwrap(), HOST_UNREACHABLE
        );
        assert_eq!(
            ErrorKind::from_value(NETWORK_UNREACHABLE.value()).unwrap(),
            NETWORK_UNREACHABLE
        );
        assert_eq!(
            ErrorKind::from_value(CONNECTION_ABORTED.value()).unwrap(),
            CONNECTION_ABORTED
        );
        assert_eq!(ErrorKind::from_value(NOT_CONNECTED.value()).unwrap(), NOT_CONNECTED);
        assert_eq!(ErrorKind::from_value(ADDR_IN_USE.value()).unwrap(), ADDR_IN_USE);
        assert_eq!(
            ErrorKind::from_value(ADDR_NOT_AVAILABLE.value()).unwrap(),
            ADDR_NOT_AVAILABLE
        );
        assert_eq!(ErrorKind::from_value(NETWORK_DOWN.value()).unwrap(), NETWORK_DOWN);
        assert_eq!(ErrorKind::from_value(BROKEN_PIPE.value()).unwrap(), BROKEN_PIPE);
        assert_eq!(
            ErrorKind::from_value(ALREADY_EXISTS.value()).unwrap(), ALREADY_EXISTS
        );
        assert_eq!(ErrorKind::from_value(WOULD_BLOCK.value()).unwrap(), WOULD_BLOCK);
        assert_eq!(
            ErrorKind::from_value(NOT_A_DIRECTORY.value()).unwrap(), NOT_A_DIRECTORY
        );
        assert_eq!(
            ErrorKind::from_value(IS_A_DIRECTORY.value()).unwrap(), IS_A_DIRECTORY
        );
        assert_eq!(
            ErrorKind::from_value(DIRECTORY_NOT_EMPTY.value()).unwrap(),
            DIRECTORY_NOT_EMPTY
        );
        assert_eq!(
            ErrorKind::from_value(READ_ONLY_FILESYSTEM.value()).unwrap(),
            READ_ONLY_FILESYSTEM
        );
        assert_eq!(
            ErrorKind::from_value(STALE_NETWORK_FILE_HANDLE.value()).unwrap(),
            STALE_NETWORK_FILE_HANDLE
        );
        assert_eq!(ErrorKind::from_value(INVALID_INPUT.value()).unwrap(), INVALID_INPUT);
        assert_eq!(ErrorKind::from_value(INVALID_DATA.value()).unwrap(), INVALID_DATA);
        assert_eq!(ErrorKind::from_value(TIMED_OUT.value()).unwrap(), TIMED_OUT);
        assert_eq!(ErrorKind::from_value(WRITE_ZERO.value()).unwrap(), WRITE_ZERO);
        assert_eq!(ErrorKind::from_value(STORAGE_FULL.value()).unwrap(), STORAGE_FULL);
        assert_eq!(ErrorKind::from_value(NOT_SEEKABLE.value()).unwrap(), NOT_SEEKABLE);
        assert_eq!(
            ErrorKind::from_value(QUOTA_EXCEEDED.value()).unwrap(), QUOTA_EXCEEDED
        );
        assert_eq!(
            ErrorKind::from_value(FILE_TOO_LARGE.value()).unwrap(), FILE_TOO_LARGE
        );
        assert_eq!(ErrorKind::from_value(RESOURCE_BUSY.value()).unwrap(), RESOURCE_BUSY);
        assert_eq!(
            ErrorKind::from_value(EXECUTABLE_FILE_BUSY.value()).unwrap(),
            EXECUTABLE_FILE_BUSY
        );
        assert_eq!(ErrorKind::from_value(DEADLOCK.value()).unwrap(), DEADLOCK);
        assert_eq!(
            ErrorKind::from_value(CROSSES_DEVICES.value()).unwrap(), CROSSES_DEVICES
        );
        assert_eq!(
            ErrorKind::from_value(TOO_MANY_LINKS.value()).unwrap(), TOO_MANY_LINKS
        );
        assert_eq!(
            ErrorKind::from_value(INVALID_FILENAME.value()).unwrap(), INVALID_FILENAME
        );
        assert_eq!(
            ErrorKind::from_value(ARGUMENT_LIST_TOO_LONG.value()).unwrap(),
            ARGUMENT_LIST_TOO_LONG
        );
        assert_eq!(ErrorKind::from_value(INTERRUPTED.value()).unwrap(), INTERRUPTED);
        assert_eq!(ErrorKind::from_value(UNSUPPORTED.value()).unwrap(), UNSUPPORTED);
        assert_eq!(
            ErrorKind::from_value(UNEXPECTED_EOF.value()).unwrap(), UNEXPECTED_EOF
        );
        assert_eq!(ErrorKind::from_value(OUT_OF_MEMORY.value()).unwrap(), OUT_OF_MEMORY);
        assert_eq!(ErrorKind::from_value(BAD_ARG.value()).unwrap(), BAD_ARG);
    }


    #[test]
    fn test_err_display() {
        use kind::*;
        assert_eq!(format!("{}", Error::from(OTHER)), "other error");
        assert_eq!(format!("{}", Error::from(NOT_FOUND)), "entity not found");
        assert_eq!(format!("{}", Error::from(PERMISSION_DENIED)), "permission denied");
        assert_eq!(format!("{}", Error::from(CONNECTION_REFUSED)), "connection refused");
        assert_eq!(format!("{}", Error::from(CONNECTION_RESET)), "connection reset");
        assert_eq!(format!("{}", Error::from(HOST_UNREACHABLE)), "host unreachable");
        assert_eq!(
            format!("{}", Error::from(NETWORK_UNREACHABLE)), "network unreachable"
        );
        assert_eq!(format!("{}", Error::from(CONNECTION_ABORTED)), "connection aborted");
        assert_eq!(format!("{}", Error::from(NOT_CONNECTED)), "not connected");
        assert_eq!(format!("{}", Error::from(ADDR_IN_USE)), "address in use");
        assert_eq!(
            format!("{}", Error::from(ADDR_NOT_AVAILABLE)), "address not available"
        );
        assert_eq!(format!("{}", Error::from(NETWORK_DOWN)), "network down");
        assert_eq!(format!("{}", Error::from(BROKEN_PIPE)), "broken pipe");
        assert_eq!(format!("{}", Error::from(ALREADY_EXISTS)), "entity already exists");
        assert_eq!(format!("{}", Error::from(WOULD_BLOCK)), "operation would block");
        assert_eq!(format!("{}", Error::from(NOT_A_DIRECTORY)), "not a directory");
        assert_eq!(format!("{}", Error::from(IS_A_DIRECTORY)), "is a directory");
        assert_eq!(
            format!("{}", Error::from(DIRECTORY_NOT_EMPTY)), "directory not empty"
        );
        assert_eq!(
            format!("{}", Error::from(READ_ONLY_FILESYSTEM)),
            "read-only filesystem or storage medium"
        );
        assert_eq!(
            format!("{}", Error::from(STALE_NETWORK_FILE_HANDLE)),
            "stale network file handle"
        );
        assert_eq!(format!("{}", Error::from(INVALID_INPUT)), "invalid input parameter");
        assert_eq!(format!("{}", Error::from(INVALID_DATA)), "invalid data");
        assert_eq!(format!("{}", Error::from(TIMED_OUT)), "timed out");
        assert_eq!(format!("{}", Error::from(WRITE_ZERO)), "write zero");
        assert_eq!(format!("{}", Error::from(STORAGE_FULL)), "no storage space");
        assert_eq!(format!("{}", Error::from(NOT_SEEKABLE)), "seek on unseekable file");
        assert_eq!(format!("{}", Error::from(QUOTA_EXCEEDED)), "quota exceeded");
        assert_eq!(format!("{}", Error::from(FILE_TOO_LARGE)), "file too large");
        assert_eq!(format!("{}", Error::from(RESOURCE_BUSY)), "resource busy");
        assert_eq!(
            format!("{}", Error::from(EXECUTABLE_FILE_BUSY)), "executable file busy"
        );
        assert_eq!(format!("{}", Error::from(DEADLOCK)), "deadlock");
        assert_eq!(
            format!("{}", Error::from(CROSSES_DEVICES)), "cross-device link or rename"
        );
        assert_eq!(format!("{}", Error::from(TOO_MANY_LINKS)), "too many links");
        assert_eq!(format!("{}", Error::from(INVALID_FILENAME)), "invalid filename");
        assert_eq!(
            format!("{}", Error::from(ARGUMENT_LIST_TOO_LONG)), "argument list too long"
        );
        assert_eq!(format!("{}", Error::from(INTERRUPTED)), "operation interrupted");
        assert_eq!(format!("{}", Error::from(UNSUPPORTED)), "unsupported");
        assert_eq!(format!("{}", Error::from(UNEXPECTED_EOF)), "unexpected end of file");
        assert_eq!(format!("{}", Error::from(OUT_OF_MEMORY)), "out of memory");
        assert_eq!(format!("{}", Error::from(BAD_ARG)), "BAD_ARG");
    }

}

