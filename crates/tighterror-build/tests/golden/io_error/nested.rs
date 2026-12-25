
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
pub struct NestedErrorCategory(_p::R);

impl NestedErrorCategory {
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


impl tighterror::Category for NestedErrorCategory {
    type R = _p::R;
    const BITS: usize = _p::CAT_BITS;

    #[inline]
    fn name(&self) -> &'static str {
        self.name()
    }

}


impl ::core::fmt::Display for NestedErrorCategory {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.pad(self.name())
    }

}


impl ::core::fmt::Debug for NestedErrorCategory {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.debug_tuple("NestedErrorCategory").field(&_p::Ident(self.name())).finish()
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
pub struct NestedErrorKind(::core::num::NonZero<_p::R>);

impl NestedErrorKind {
    const fn new(cat: NestedErrorCategory, variant: _p::R) -> Self {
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
    pub fn category(&self) -> NestedErrorCategory {
        NestedErrorCategory::new(self.category_value())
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
        match NestedErrorCategory::new(cat) {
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
            kind::file::OTHER => {
                ::core::option::Option::Some(::std::io::ErrorKind::Other)
            }

            kind::file::NOT_FOUND => {
                ::core::option::Option::Some(::std::io::ErrorKind::NotFound)
            }

            kind::file::PERMISSION_DENIED => {
                ::core::option::Option::Some(::std::io::ErrorKind::PermissionDenied)
            }

            kind::file::CONNECTION_REFUSED => {
                ::core::option::Option::Some(::std::io::ErrorKind::ConnectionRefused)
            }

            kind::file::CONNECTION_RESET => {
                ::core::option::Option::Some(::std::io::ErrorKind::ConnectionReset)
            }

            kind::file::HOST_UNREACHABLE => {
                ::core::option::Option::Some(::std::io::ErrorKind::HostUnreachable)
            }

            kind::file::NETWORK_UNREACHABLE => {
                ::core::option::Option::Some(::std::io::ErrorKind::NetworkUnreachable)
            }

            kind::file::CONNECTION_ABORTED => {
                ::core::option::Option::Some(::std::io::ErrorKind::ConnectionAborted)
            }

            kind::file::NOT_CONNECTED => {
                ::core::option::Option::Some(::std::io::ErrorKind::NotConnected)
            }

            kind::file::ADDR_IN_USE => {
                ::core::option::Option::Some(::std::io::ErrorKind::AddrInUse)
            }

            kind::file::ADDR_NOT_AVAILABLE => {
                ::core::option::Option::Some(::std::io::ErrorKind::AddrNotAvailable)
            }

            kind::file::NETWORK_DOWN => {
                ::core::option::Option::Some(::std::io::ErrorKind::NetworkDown)
            }

            kind::file::BROKEN_PIPE => {
                ::core::option::Option::Some(::std::io::ErrorKind::BrokenPipe)
            }

            kind::file::ALREADY_EXISTS => {
                ::core::option::Option::Some(::std::io::ErrorKind::AlreadyExists)
            }

            kind::file::WOULD_BLOCK => {
                ::core::option::Option::Some(::std::io::ErrorKind::WouldBlock)
            }

            kind::file::NOT_A_DIRECTORY => {
                ::core::option::Option::Some(::std::io::ErrorKind::NotADirectory)
            }

            kind::file::IS_A_DIRECTORY => {
                ::core::option::Option::Some(::std::io::ErrorKind::IsADirectory)
            }

            kind::file::DIRECTORY_NOT_EMPTY => {
                ::core::option::Option::Some(::std::io::ErrorKind::DirectoryNotEmpty)
            }

            kind::file::READ_ONLY_FILESYSTEM => {
                ::core::option::Option::Some(::std::io::ErrorKind::ReadOnlyFilesystem)
            }

            kind::file::STALE_NETWORK_FILE_HANDLE => {
                ::core::option::Option::Some(
                    ::std::io::ErrorKind::StaleNetworkFileHandle,
                )
            }

            kind::file::INVALID_INPUT => {
                ::core::option::Option::Some(::std::io::ErrorKind::InvalidInput)
            }

            kind::file::INVALID_DATA => {
                ::core::option::Option::Some(::std::io::ErrorKind::InvalidData)
            }

            kind::file::TIMED_OUT => {
                ::core::option::Option::Some(::std::io::ErrorKind::TimedOut)
            }

            kind::file::WRITE_ZERO => {
                ::core::option::Option::Some(::std::io::ErrorKind::WriteZero)
            }

            kind::file::STORAGE_FULL => {
                ::core::option::Option::Some(::std::io::ErrorKind::StorageFull)
            }

            kind::file::NOT_SEEKABLE => {
                ::core::option::Option::Some(::std::io::ErrorKind::NotSeekable)
            }

            kind::file::QUOTA_EXCEEDED => {
                ::core::option::Option::Some(::std::io::ErrorKind::QuotaExceeded)
            }

            kind::file::FILE_TOO_LARGE => {
                ::core::option::Option::Some(::std::io::ErrorKind::FileTooLarge)
            }

            kind::file::RESOURCE_BUSY => {
                ::core::option::Option::Some(::std::io::ErrorKind::ResourceBusy)
            }

            kind::file::EXECUTABLE_FILE_BUSY => {
                ::core::option::Option::Some(::std::io::ErrorKind::ExecutableFileBusy)
            }

            kind::file::DEADLOCK => {
                ::core::option::Option::Some(::std::io::ErrorKind::Deadlock)
            }

            kind::file::CROSSES_DEVICES => {
                ::core::option::Option::Some(::std::io::ErrorKind::CrossesDevices)
            }

            kind::file::TOO_MANY_LINKS => {
                ::core::option::Option::Some(::std::io::ErrorKind::TooManyLinks)
            }

            kind::file::INVALID_FILENAME => {
                ::core::option::Option::Some(::std::io::ErrorKind::InvalidFilename)
            }

            kind::file::ARGUMENT_LIST_TOO_LONG => {
                ::core::option::Option::Some(::std::io::ErrorKind::ArgumentListTooLong)
            }

            kind::file::INTERRUPTED => {
                ::core::option::Option::Some(::std::io::ErrorKind::Interrupted)
            }

            kind::file::UNSUPPORTED => {
                ::core::option::Option::Some(::std::io::ErrorKind::Unsupported)
            }

            kind::file::UNEXPECTED_EOF => {
                ::core::option::Option::Some(::std::io::ErrorKind::UnexpectedEof)
            }

            kind::file::OUT_OF_MEMORY => {
                ::core::option::Option::Some(::std::io::ErrorKind::OutOfMemory)
            }

            _ => ::core::option::Option::None,
        }

    }

}


impl tighterror::Kind for NestedErrorKind {
    type R = _p::R;
    type Category = NestedErrorCategory;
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


impl ::core::fmt::Display for NestedErrorKind {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.pad(self.name())
    }

}


impl ::core::fmt::Debug for NestedErrorKind {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.debug_struct("NestedErrorKind")
            .field("cat", &_p::Ident(self.category().name()))
            .field("var", &_p::Ident(self.name()))
            .field("val", &self.0)
            .finish()
    }

}


impl<T> ::core::convert::From<NestedErrorKind>
for ::core::result::Result<T, NestedError> {

    #[inline]
    fn from(v: NestedErrorKind) -> Self {
        ::core::result::Result::Err(::core::convert::Into::into(v))
    }

}


impl tighterror::Wraps<test_wrap_text::errors::ErrorKind> for NestedErrorKind {
    const CATEGORY: NestedErrorCategory = category::TEXT;
}


impl ::core::convert::From<test_wrap_text::errors::ErrorKind> for NestedErrorKind {
    #[inline]
    fn from(k: test_wrap_text::errors::ErrorKind) -> Self {
        Self::new(category::TEXT, tighterror::Kind::value(&k) as _p::R)
    }

}


impl ::core::convert::From<::std::io::ErrorKind> for NestedErrorKind {
    fn from(k: ::std::io::ErrorKind) -> Self {
        match k {
            ::std::io::ErrorKind::NotFound => kind::file::NOT_FOUND,
            ::std::io::ErrorKind::PermissionDenied => kind::file::PERMISSION_DENIED,
            ::std::io::ErrorKind::ConnectionRefused => kind::file::CONNECTION_REFUSED,
            ::std::io::ErrorKind::ConnectionReset => kind::file::CONNECTION_RESET,
            ::std::io::ErrorKind::HostUnreachable => kind::file::HOST_UNREACHABLE,
            ::std::io::ErrorKind::NetworkUnreachable => kind::file::NETWORK_UNREACHABLE,
            ::std::io::ErrorKind::ConnectionAborted => kind::file::CONNECTION_ABORTED,
            ::std::io::ErrorKind::NotConnected => kind::file::NOT_CONNECTED,
            ::std::io::ErrorKind::AddrInUse => kind::file::ADDR_IN_USE,
            ::std::io::ErrorKind::AddrNotAvailable => kind::file::ADDR_NOT_AVAILABLE,
            ::std::io::ErrorKind::NetworkDown => kind::file::NETWORK_DOWN,
            ::std::io::ErrorKind::BrokenPipe => kind::file::BROKEN_PIPE,
            ::std::io::ErrorKind::AlreadyExists => kind::file::ALREADY_EXISTS,
            ::std::io::ErrorKind::WouldBlock => kind::file::WOULD_BLOCK,
            ::std::io::ErrorKind::NotADirectory => kind::file::NOT_A_DIRECTORY,
            ::std::io::ErrorKind::IsADirectory => kind::file::IS_A_DIRECTORY,
            ::std::io::ErrorKind::DirectoryNotEmpty => kind::file::DIRECTORY_NOT_EMPTY,
            ::std::io::ErrorKind::ReadOnlyFilesystem => kind::file::READ_ONLY_FILESYSTEM,
            ::std::io::ErrorKind::StaleNetworkFileHandle => {
                kind::file::STALE_NETWORK_FILE_HANDLE
            }

            ::std::io::ErrorKind::InvalidInput => kind::file::INVALID_INPUT,
            ::std::io::ErrorKind::InvalidData => kind::file::INVALID_DATA,
            ::std::io::ErrorKind::TimedOut => kind::file::TIMED_OUT,
            ::std::io::ErrorKind::WriteZero => kind::file::WRITE_ZERO,
            ::std::io::ErrorKind::StorageFull => kind::file::STORAGE_FULL,
            ::std::io::ErrorKind::NotSeekable => kind::file::NOT_SEEKABLE,
            ::std::io::ErrorKind::QuotaExceeded => kind::file::QUOTA_EXCEEDED,
            ::std::io::ErrorKind::FileTooLarge => kind::file::FILE_TOO_LARGE,
            ::std::io::ErrorKind::ResourceBusy => kind::file::RESOURCE_BUSY,
            ::std::io::ErrorKind::ExecutableFileBusy => kind::file::EXECUTABLE_FILE_BUSY,
            ::std::io::ErrorKind::Deadlock => kind::file::DEADLOCK,
            ::std::io::ErrorKind::CrossesDevices => kind::file::CROSSES_DEVICES,
            ::std::io::ErrorKind::TooManyLinks => kind::file::TOO_MANY_LINKS,
            ::std::io::ErrorKind::InvalidFilename => kind::file::INVALID_FILENAME,
            ::std::io::ErrorKind::ArgumentListTooLong => {
                kind::file::ARGUMENT_LIST_TOO_LONG
            }

            ::std::io::ErrorKind::Interrupted => kind::file::INTERRUPTED,
            ::std::io::ErrorKind::Unsupported => kind::file::UNSUPPORTED,
            ::std::io::ErrorKind::UnexpectedEof => kind::file::UNEXPECTED_EOF,
            ::std::io::ErrorKind::OutOfMemory => kind::file::OUT_OF_MEMORY,
            _ => kind::file::OTHER,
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
pub struct NestedError(NestedErrorKind);

impl NestedError {
    /// Returns the error kind.
    #[inline]
    pub fn kind(&self) -> NestedErrorKind {
        self.0
    }


    /// Returns the error category.
    #[inline]
    pub fn category(&self) -> NestedErrorCategory {
        self.0.category()
    }


    /// Returns the error origin location.
    #[inline]
    pub fn location(&self) -> tighterror::Location {
        tighterror::Location::undefined()
    }

}


impl tighterror::Error for NestedError {
    type R = _p::R;
    type Category = NestedErrorCategory;
    type Kind = NestedErrorKind;

    #[inline]
    fn kind(&self) -> Self::Kind {
        self.kind()
    }


    #[inline]
    fn location(&self) -> tighterror::Location {
        self.location()
    }

}


impl ::core::convert::From<NestedErrorKind> for NestedError {
    #[inline]
    fn from(kind: NestedErrorKind) -> Self {
        Self(kind)
    }

}


impl ::core::fmt::Display for NestedError {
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


impl ::core::cmp::PartialEq for NestedError {
    /// Checks equality based on the error kind only.
    #[inline]
    fn eq(&self, other: &NestedError) -> bool {
        self.0 == other.0
    }

}


impl<T> ::core::convert::From<NestedError> for ::core::result::Result<T, NestedError> {
    #[inline]
    fn from(err: NestedError) -> Self {
        ::core::result::Result::Err(err)
    }

}


impl ::core::error::Error for NestedError {}

const _: fn(&test_wrap_text::errors::Error) -> test_wrap_text::errors::ErrorKind = <test_wrap_text::errors::Error as tighterror::Error>::kind;

impl ::core::convert::From<test_wrap_text::errors::Error> for NestedError {
    #[inline]
    fn from(e: test_wrap_text::errors::Error) -> Self {
        Self(::core::convert::Into::into(tighterror::Error::kind(&e)))
    }

}


impl ::core::convert::From<::std::io::Error> for NestedError {
    #[inline]
    fn from(e: ::std::io::Error) -> Self {
        Self(::core::convert::Into::into(e.kind()))
    }

}


/// Error type of the Store category.
#[derive(::core::fmt::Debug)]
#[non_exhaustive]
#[allow(clippy::enum_variant_names)]
pub enum StoreError {

    /// No such key.
    NotFound,
}


impl StoreError {
    /// Returns the error kind.
    #[inline]
    pub fn kind(&self) -> NestedErrorKind {
        match self {
            Self::NotFound => kind::store::NOT_FOUND,
        }

    }


    /// Returns the error category.
    #[inline]
    pub fn category(&self) -> NestedErrorCategory {
        category::STORE
    }


    /// Returns the error kind name.
    #[inline]
    pub fn name(&self) -> &'static str {
        self.kind().name()
    }

}


impl tighterror::Error for StoreError {
    type R = _p::R;
    type Category = NestedErrorCategory;
    type Kind = NestedErrorKind;

    #[inline]
    fn kind(&self) -> NestedErrorKind {
        self.kind()
    }

}


impl ::core::fmt::Display for StoreError {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.pad(self.kind().display())
    }

}


impl ::core::convert::From<StoreError> for NestedErrorKind {
    #[inline]
    fn from(e: StoreError) -> Self {
        e.kind()
    }

}


impl ::core::convert::From<StoreError> for NestedError {
    #[inline]
    fn from(e: StoreError) -> Self {
        Self(e.kind())
    }

}


impl<T> ::core::convert::From<StoreError> for ::core::result::Result<T, StoreError> {
    #[inline]
    fn from(e: StoreError) -> Self {
        ::core::result::Result::Err(e)
    }

}


impl<T> ::core::convert::From<StoreError> for ::core::result::Result<T, NestedError> {
    #[inline]
    fn from(e: StoreError) -> Self {
        ::core::result::Result::Err(::core::convert::Into::into(e))
    }

}


impl ::core::error::Error for StoreError {}

mod _cn {
    pub const STORE: &str = "STORE";
    pub const FILE: &str = "FILE";
    pub const TEXT: &str = "TEXT";
    pub static A_: [&str; 3] = [STORE, FILE, TEXT];
}

mod _n {
    pub(crate) mod store {
        pub(crate) const NOT_FOUND: &str = "NOT_FOUND";
        pub static A_: [&str; 2] = ["", NOT_FOUND];
    }

    pub(crate) mod file {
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

    pub static A_: [&[&str]; 3] = [&store::A_, &file::A_, &[]];
}

mod _d {
    pub(crate) mod store {
        pub(crate) const NOT_FOUND: &str = "No such key.";
        pub static A_: [&str; 2] = ["", NOT_FOUND];
    }

    pub(crate) mod file {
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

    pub static A_: [&[&str]; 3] = [&store::A_, &file::A_, &[]];
}

mod _p {
    pub const CAT_BITS: usize = 2;
    pub const VAR_BITS: usize = var_bits(6, &super::NestedErrorKind::WRAPPED_BITS);
    pub const KIND_BITS: usize = CAT_BITS + VAR_BITS;
    pub type R = <::tighterror::Bits<KIND_BITS> as ::tighterror::Repr>::R;
    pub const CAT_MAX: R = 2;
    pub const VAR_MASK: R = R::MAX >> (R::BITS as usize - VAR_BITS);
    pub static VAR_MAXES: [R; 3] = [1, 39, 0];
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
    use super::NestedErrorCategory as _C;

    /// Errors of the store.
    pub const STORE: _C = _C::new(0);

    /// File errors.
    pub const FILE: _C = _C::new(1);

    /// Errors of the text crate.
    pub const TEXT: _C = _C::new(2);
}


/// Error kind constants.
pub mod kind {
    use super::NestedErrorKind as _EK;
    use super::category as _c;

    /// Store category error kind constants.
    pub mod store {
        use super::_c;
        use super::_EK;

        /// No such key.
        pub const NOT_FOUND: _EK = _EK::new(_c::STORE, 1);
    }


    /// File category error kind constants.
    pub mod file {
        use super::_c;
        use super::_EK;

        /// The [`std::io::ErrorKind::Other`] kind, and the kinds that have no constant of their own.
        pub const OTHER: _EK = _EK::new(_c::FILE, 1);

        /// The [`std::io::ErrorKind::NotFound`] kind.
        pub const NOT_FOUND: _EK = _EK::new(_c::FILE, 2);

        /// The [`std::io::ErrorKind::PermissionDenied`] kind.
        pub const PERMISSION_DENIED: _EK = _EK::new(_c::FILE, 3);

        /// The [`std::io::ErrorKind::ConnectionRefused`] kind.
        pub const CONNECTION_REFUSED: _EK = _EK::new(_c::FILE, 4);

        /// The [`std::io::ErrorKind::ConnectionReset`] kind.
        pub const CONNECTION_RESET: _EK = _EK::new(_c::FILE, 5);

        /// The [`std::io::ErrorKind::HostUnreachable`] kind.
        pub const HOST_UNREACHABLE: _EK = _EK::new(_c::FILE, 6);

        /// The [`std::io::ErrorKind::NetworkUnreachable`] kind.
        pub const NETWORK_UNREACHABLE: _EK = _EK::new(_c::FILE, 7);

        /// The [`std::io::ErrorKind::ConnectionAborted`] kind.
        pub const CONNECTION_ABORTED: _EK = _EK::new(_c::FILE, 8);

        /// The [`std::io::ErrorKind::NotConnected`] kind.
        pub const NOT_CONNECTED: _EK = _EK::new(_c::FILE, 9);

        /// The [`std::io::ErrorKind::AddrInUse`] kind.
        pub const ADDR_IN_USE: _EK = _EK::new(_c::FILE, 10);

        /// The [`std::io::ErrorKind::AddrNotAvailable`] kind.
        pub const ADDR_NOT_AVAILABLE: _EK = _EK::new(_c::FILE, 11);

        /// The [`std::io::ErrorKind::NetworkDown`] kind.
        pub const NETWORK_DOWN: _EK = _EK::new(_c::FILE, 12);

        /// The [`std::io::ErrorKind::BrokenPipe`] kind.
        pub const BROKEN_PIPE: _EK = _EK::new(_c::FILE, 13);

        /// The [`std::io::ErrorKind::AlreadyExists`] kind.
        pub const ALREADY_EXISTS: _EK = _EK::new(_c::FILE, 14);

        /// The [`std::io::ErrorKind::WouldBlock`] kind.
        pub const WOULD_BLOCK: _EK = _EK::new(_c::FILE, 15);

        /// The [`std::io::ErrorKind::NotADirectory`] kind.
        pub const NOT_A_DIRECTORY: _EK = _EK::new(_c::FILE, 16);

        /// The [`std::io::ErrorKind::IsADirectory`] kind.
        pub const IS_A_DIRECTORY: _EK = _EK::new(_c::FILE, 17);

        /// The [`std::io::ErrorKind::DirectoryNotEmpty`] kind.
        pub const DIRECTORY_NOT_EMPTY: _EK = _EK::new(_c::FILE, 18);

        /// The [`std::io::ErrorKind::ReadOnlyFilesystem`] kind.
        pub const READ_ONLY_FILESYSTEM: _EK = _EK::new(_c::FILE, 19);

        /// The [`std::io::ErrorKind::StaleNetworkFileHandle`] kind.
        pub const STALE_NETWORK_FILE_HANDLE: _EK = _EK::new(_c::FILE, 20);

        /// The [`std::io::ErrorKind::InvalidInput`] kind.
        pub const INVALID_INPUT: _EK = _EK::new(_c::FILE, 21);

        /// The [`std::io::ErrorKind::InvalidData`] kind.
        pub const INVALID_DATA: _EK = _EK::new(_c::FILE, 22);

        /// The [`std::io::ErrorKind::TimedOut`] kind.
        pub const TIMED_OUT: _EK = _EK::new(_c::FILE, 23);

        /// The [`std::io::ErrorKind::WriteZero`] kind.
        pub const WRITE_ZERO: _EK = _EK::new(_c::FILE, 24);

        /// The [`std::io::ErrorKind::StorageFull`] kind.
        pub const STORAGE_FULL: _EK = _EK::new(_c::FILE, 25);

        /// The [`std::io::ErrorKind::NotSeekable`] kind.
        pub const NOT_SEEKABLE: _EK = _EK::new(_c::FILE, 26);

        /// The [`std::io::ErrorKind::QuotaExceeded`] kind.
        pub const QUOTA_EXCEEDED: _EK = _EK::new(_c::FILE, 27);

        /// The [`std::io::ErrorKind::FileTooLarge`] kind.
        pub const FILE_TOO_LARGE: _EK = _EK::new(_c::FILE, 28);

        /// The [`std::io::ErrorKind::ResourceBusy`] kind.
        pub const RESOURCE_BUSY: _EK = _EK::new(_c::FILE, 29);

        /// The [`std::io::ErrorKind::ExecutableFileBusy`] kind.
        pub const EXECUTABLE_FILE_BUSY: _EK = _EK::new(_c::FILE, 30);

        /// The [`std::io::ErrorKind::Deadlock`] kind.
        pub const DEADLOCK: _EK = _EK::new(_c::FILE, 31);

        /// The [`std::io::ErrorKind::CrossesDevices`] kind.
        pub const CROSSES_DEVICES: _EK = _EK::new(_c::FILE, 32);

        /// The [`std::io::ErrorKind::TooManyLinks`] kind.
        pub const TOO_MANY_LINKS: _EK = _EK::new(_c::FILE, 33);

        /// The [`std::io::ErrorKind::InvalidFilename`] kind.
        pub const INVALID_FILENAME: _EK = _EK::new(_c::FILE, 34);

        /// The [`std::io::ErrorKind::ArgumentListTooLong`] kind.
        pub const ARGUMENT_LIST_TOO_LONG: _EK = _EK::new(_c::FILE, 35);

        /// The [`std::io::ErrorKind::Interrupted`] kind.
        pub const INTERRUPTED: _EK = _EK::new(_c::FILE, 36);

        /// The [`std::io::ErrorKind::Unsupported`] kind.
        pub const UNSUPPORTED: _EK = _EK::new(_c::FILE, 37);

        /// The [`std::io::ErrorKind::UnexpectedEof`] kind.
        pub const UNEXPECTED_EOF: _EK = _EK::new(_c::FILE, 38);

        /// The [`std::io::ErrorKind::OutOfMemory`] kind.
        pub const OUT_OF_MEMORY: _EK = _EK::new(_c::FILE, 39);
    }

}


#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_category_name() {
        use category::*;
        assert_eq!(STORE.name(), "STORE");
        assert_eq!(tighterror::Category::name(& STORE), "STORE");
        assert_eq!(FILE.name(), "FILE");
        assert_eq!(tighterror::Category::name(& FILE), "FILE");
        assert_eq!(TEXT.name(), "TEXT");
        assert_eq!(tighterror::Category::name(& TEXT), "TEXT")
    }


    #[test]
    fn test_category_display() {
        use category::*;
        assert_eq!(format!("{}", STORE), "STORE");
        assert_eq!(format!("{}", FILE), "FILE");
        assert_eq!(format!("{}", TEXT), "TEXT");
    }


    #[test]
    fn test_category_uniqueness() {
        use category::*;
        use ::std::collections::HashSet;
        let cats: [NestedErrorCategory; 3] = [STORE, FILE, TEXT];
        let set: HashSet<NestedErrorCategory> = cats.iter().copied().collect();
        assert_eq!(set.len(), 3);
    }


    #[test]
    fn test_category_values() {
        use category::*;
        let cats: [NestedErrorCategory; 3] = [STORE, FILE, TEXT];
        for c in cats {
            assert!(c.0 <= 2);
        }

    }


    #[test]
    fn test_err_kind_name() {
        use kind::*;
        assert_eq!(store::NOT_FOUND.name(), "NOT_FOUND");
        assert_eq!(tighterror::Kind::name(& store::NOT_FOUND), "NOT_FOUND");
        assert_eq!(file::OTHER.name(), "OTHER");
        assert_eq!(tighterror::Kind::name(& file::OTHER), "OTHER");
        assert_eq!(file::NOT_FOUND.name(), "NOT_FOUND");
        assert_eq!(tighterror::Kind::name(& file::NOT_FOUND), "NOT_FOUND");
        assert_eq!(file::PERMISSION_DENIED.name(), "PERMISSION_DENIED");
        assert_eq!(
            tighterror::Kind::name(& file::PERMISSION_DENIED), "PERMISSION_DENIED"
        );
        assert_eq!(file::CONNECTION_REFUSED.name(), "CONNECTION_REFUSED");
        assert_eq!(
            tighterror::Kind::name(& file::CONNECTION_REFUSED), "CONNECTION_REFUSED"
        );
        assert_eq!(file::CONNECTION_RESET.name(), "CONNECTION_RESET");
        assert_eq!(tighterror::Kind::name(& file::CONNECTION_RESET), "CONNECTION_RESET");
        assert_eq!(file::HOST_UNREACHABLE.name(), "HOST_UNREACHABLE");
        assert_eq!(tighterror::Kind::name(& file::HOST_UNREACHABLE), "HOST_UNREACHABLE");
        assert_eq!(file::NETWORK_UNREACHABLE.name(), "NETWORK_UNREACHABLE");
        assert_eq!(
            tighterror::Kind::name(& file::NETWORK_UNREACHABLE), "NETWORK_UNREACHABLE"
        );
        assert_eq!(file::CONNECTION_ABORTED.name(), "CONNECTION_ABORTED");
        assert_eq!(
            tighterror::Kind::name(& file::CONNECTION_ABORTED), "CONNECTION_ABORTED"
        );
        assert_eq!(file::NOT_CONNECTED.name(), "NOT_CONNECTED");
        assert_eq!(tighterror::Kind::name(& file::NOT_CONNECTED), "NOT_CONNECTED");
        assert_eq!(file::ADDR_IN_USE.name(), "ADDR_IN_USE");
        assert_eq!(tighterror::Kind::name(& file::ADDR_IN_USE), "ADDR_IN_USE");
        assert_eq!(file::ADDR_NOT_AVAILABLE.name(), "ADDR_NOT_AVAILABLE");
        assert_eq!(
            tighterror::Kind::name(& file::ADDR_NOT_AVAILABLE), "ADDR_NOT_AVAILABLE"
        );
        assert_eq!(file::NETWORK_DOWN.name(), "NETWORK_DOWN");
        assert_eq!(tighterror::Kind::name(& file::NETWORK_DOWN), "NETWORK_DOWN");
        assert_eq!(file::BROKEN_PIPE.name(), "BROKEN_PIPE");
        assert_eq!(tighterror::Kind::name(& file::BROKEN_PIPE), "BROKEN_PIPE");
        assert_eq!(file::ALREADY_EXISTS.name(), "ALREADY_EXISTS");
        assert_eq!(tighterror::Kind::name(& file::ALREADY_EXISTS), "ALREADY_EXISTS");
        assert_eq!(file::WOULD_BLOCK.name(), "WOULD_BLOCK");
        assert_eq!(tighterror::Kind::name(& file::WOULD_BLOCK), "WOULD_BLOCK");
        assert_eq!(file::NOT_A_DIRECTORY.name(), "NOT_A_DIRECTORY");
        assert_eq!(tighterror::Kind::name(& file::NOT_A_DIRECTORY), "NOT_A_DIRECTORY");
        assert_eq!(file::IS_A_DIRECTORY.name(), "IS_A_DIRECTORY");
        assert_eq!(tighterror::Kind::name(& file::IS_A_DIRECTORY), "IS_A_DIRECTORY");
        assert_eq!(file::DIRECTORY_NOT_EMPTY.name(), "DIRECTORY_NOT_EMPTY");
        assert_eq!(
            tighterror::Kind::name(& file::DIRECTORY_NOT_EMPTY), "DIRECTORY_NOT_EMPTY"
        );
        assert_eq!(file::READ_ONLY_FILESYSTEM.name(), "READ_ONLY_FILESYSTEM");
        assert_eq!(
            tighterror::Kind::name(& file::READ_ONLY_FILESYSTEM), "READ_ONLY_FILESYSTEM"
        );
        assert_eq!(file::STALE_NETWORK_FILE_HANDLE.name(), "STALE_NETWORK_FILE_HANDLE");
        assert_eq!(
            tighterror::Kind::name(& file::STALE_NETWORK_FILE_HANDLE),
            "STALE_NETWORK_FILE_HANDLE"
        );
        assert_eq!(file::INVALID_INPUT.name(), "INVALID_INPUT");
        assert_eq!(tighterror::Kind::name(& file::INVALID_INPUT), "INVALID_INPUT");
        assert_eq!(file::INVALID_DATA.name(), "INVALID_DATA");
        assert_eq!(tighterror::Kind::name(& file::INVALID_DATA), "INVALID_DATA");
        assert_eq!(file::TIMED_OUT.name(), "TIMED_OUT");
        assert_eq!(tighterror::Kind::name(& file::TIMED_OUT), "TIMED_OUT");
        assert_eq!(file::WRITE_ZERO.name(), "WRITE_ZERO");
        assert_eq!(tighterror::Kind::name(& file::WRITE_ZERO), "WRITE_ZERO");
        assert_eq!(file::STORAGE_FULL.name(), "STORAGE_FULL");
        assert_eq!(tighterror::Kind::name(& file::STORAGE_FULL), "STORAGE_FULL");
        assert_eq!(file::NOT_SEEKABLE.name(), "NOT_SEEKABLE");
        assert_eq!(tighterror::Kind::name(& file::NOT_SEEKABLE), "NOT_SEEKABLE");
        assert_eq!(file::QUOTA_EXCEEDED.name(), "QUOTA_EXCEEDED");
        assert_eq!(tighterror::Kind::name(& file::QUOTA_EXCEEDED), "QUOTA_EXCEEDED");
        assert_eq!(file::FILE_TOO_LARGE.name(), "FILE_TOO_LARGE");
        assert_eq!(tighterror::Kind::name(& file::FILE_TOO_LARGE), "FILE_TOO_LARGE");
        assert_eq!(file::RESOURCE_BUSY.name(), "RESOURCE_BUSY");
        assert_eq!(tighterror::Kind::name(& file::RESOURCE_BUSY), "RESOURCE_BUSY");
        assert_eq!(file::EXECUTABLE_FILE_BUSY.name(), "EXECUTABLE_FILE_BUSY");
        assert_eq!(
            tighterror::Kind::name(& file::EXECUTABLE_FILE_BUSY), "EXECUTABLE_FILE_BUSY"
        );
        assert_eq!(file::DEADLOCK.name(), "DEADLOCK");
        assert_eq!(tighterror::Kind::name(& file::DEADLOCK), "DEADLOCK");
        assert_eq!(file::CROSSES_DEVICES.name(), "CROSSES_DEVICES");
        assert_eq!(tighterror::Kind::name(& file::CROSSES_DEVICES), "CROSSES_DEVICES");
        assert_eq!(file::TOO_MANY_LINKS.name(), "TOO_MANY_LINKS");
        assert_eq!(tighterror::Kind::name(& file::TOO_MANY_LINKS), "TOO_MANY_LINKS");
        assert_eq!(file::INVALID_FILENAME.name(), "INVALID_FILENAME");
        assert_eq!(tighterror::Kind::name(& file::INVALID_FILENAME), "INVALID_FILENAME");
        assert_eq!(file::ARGUMENT_LIST_TOO_LONG.name(), "ARGUMENT_LIST_TOO_LONG");
        assert_eq!(
            tighterror::Kind::name(& file::ARGUMENT_LIST_TOO_LONG),
            "ARGUMENT_LIST_TOO_LONG"
        );
        assert_eq!(file::INTERRUPTED.name(), "INTERRUPTED");
        assert_eq!(tighterror::Kind::name(& file::INTERRUPTED), "INTERRUPTED");
        assert_eq!(file::UNSUPPORTED.name(), "UNSUPPORTED");
        assert_eq!(tighterror::Kind::name(& file::UNSUPPORTED), "UNSUPPORTED");
        assert_eq!(file::UNEXPECTED_EOF.name(), "UNEXPECTED_EOF");
        assert_eq!(tighterror::Kind::name(& file::UNEXPECTED_EOF), "UNEXPECTED_EOF");
        assert_eq!(file::OUT_OF_MEMORY.name(), "OUT_OF_MEMORY");
        assert_eq!(tighterror::Kind::name(& file::OUT_OF_MEMORY), "OUT_OF_MEMORY");
    }


    #[test]
    fn test_err_kind_display() {
        use kind::*;
        assert_eq!(format!("{}", store::NOT_FOUND), "NOT_FOUND");
        assert_eq!(format!("{}", file::OTHER), "OTHER");
        assert_eq!(format!("{}", file::NOT_FOUND), "NOT_FOUND");
        assert_eq!(format!("{}", file::PERMISSION_DENIED), "PERMISSION_DENIED");
        assert_eq!(format!("{}", file::CONNECTION_REFUSED), "CONNECTION_REFUSED");
        assert_eq!(format!("{}", file::CONNECTION_RESET), "CONNECTION_RESET");
        assert_eq!(format!("{}", file::HOST_UNREACHABLE), "HOST_UNREACHABLE");
        assert_eq!(format!("{}", file::NETWORK_UNREACHABLE), "NETWORK_UNREACHABLE");
        assert_eq!(format!("{}", file::CONNECTION_ABORTED), "CONNECTION_ABORTED");
        assert_eq!(format!("{}", file::NOT_CONNECTED), "NOT_CONNECTED");
        assert_eq!(format!("{}", file::ADDR_IN_USE), "ADDR_IN_USE");
        assert_eq!(format!("{}", file::ADDR_NOT_AVAILABLE), "ADDR_NOT_AVAILABLE");
        assert_eq!(format!("{}", file::NETWORK_DOWN), "NETWORK_DOWN");
        assert_eq!(format!("{}", file::BROKEN_PIPE), "BROKEN_PIPE");
        assert_eq!(format!("{}", file::ALREADY_EXISTS), "ALREADY_EXISTS");
        assert_eq!(format!("{}", file::WOULD_BLOCK), "WOULD_BLOCK");
        assert_eq!(format!("{}", file::NOT_A_DIRECTORY), "NOT_A_DIRECTORY");
        assert_eq!(format!("{}", file::IS_A_DIRECTORY), "IS_A_DIRECTORY");
        assert_eq!(format!("{}", file::DIRECTORY_NOT_EMPTY), "DIRECTORY_NOT_EMPTY");
        assert_eq!(format!("{}", file::READ_ONLY_FILESYSTEM), "READ_ONLY_FILESYSTEM");
        assert_eq!(
            format!("{}", file::STALE_NETWORK_FILE_HANDLE), "STALE_NETWORK_FILE_HANDLE"
        );
        assert_eq!(format!("{}", file::INVALID_INPUT), "INVALID_INPUT");
        assert_eq!(format!("{}", file::INVALID_DATA), "INVALID_DATA");
        assert_eq!(format!("{}", file::TIMED_OUT), "TIMED_OUT");
        assert_eq!(format!("{}", file::WRITE_ZERO), "WRITE_ZERO");
        assert_eq!(format!("{}", file::STORAGE_FULL), "STORAGE_FULL");
        assert_eq!(format!("{}", file::NOT_SEEKABLE), "NOT_SEEKABLE");
        assert_eq!(format!("{}", file::QUOTA_EXCEEDED), "QUOTA_EXCEEDED");
        assert_eq!(format!("{}", file::FILE_TOO_LARGE), "FILE_TOO_LARGE");
        assert_eq!(format!("{}", file::RESOURCE_BUSY), "RESOURCE_BUSY");
        assert_eq!(format!("{}", file::EXECUTABLE_FILE_BUSY), "EXECUTABLE_FILE_BUSY");
        assert_eq!(format!("{}", file::DEADLOCK), "DEADLOCK");
        assert_eq!(format!("{}", file::CROSSES_DEVICES), "CROSSES_DEVICES");
        assert_eq!(format!("{}", file::TOO_MANY_LINKS), "TOO_MANY_LINKS");
        assert_eq!(format!("{}", file::INVALID_FILENAME), "INVALID_FILENAME");
        assert_eq!(
            format!("{}", file::ARGUMENT_LIST_TOO_LONG), "ARGUMENT_LIST_TOO_LONG"
        );
        assert_eq!(format!("{}", file::INTERRUPTED), "INTERRUPTED");
        assert_eq!(format!("{}", file::UNSUPPORTED), "UNSUPPORTED");
        assert_eq!(format!("{}", file::UNEXPECTED_EOF), "UNEXPECTED_EOF");
        assert_eq!(format!("{}", file::OUT_OF_MEMORY), "OUT_OF_MEMORY");
    }


    #[test]
    fn test_err_kind_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [NestedErrorKind; 40] = [
            store::NOT_FOUND,
            file::OTHER,
            file::NOT_FOUND,
            file::PERMISSION_DENIED,
            file::CONNECTION_REFUSED,
            file::CONNECTION_RESET,
            file::HOST_UNREACHABLE,
            file::NETWORK_UNREACHABLE,
            file::CONNECTION_ABORTED,
            file::NOT_CONNECTED,
            file::ADDR_IN_USE,
            file::ADDR_NOT_AVAILABLE,
            file::NETWORK_DOWN,
            file::BROKEN_PIPE,
            file::ALREADY_EXISTS,
            file::WOULD_BLOCK,
            file::NOT_A_DIRECTORY,
            file::IS_A_DIRECTORY,
            file::DIRECTORY_NOT_EMPTY,
            file::READ_ONLY_FILESYSTEM,
            file::STALE_NETWORK_FILE_HANDLE,
            file::INVALID_INPUT,
            file::INVALID_DATA,
            file::TIMED_OUT,
            file::WRITE_ZERO,
            file::STORAGE_FULL,
            file::NOT_SEEKABLE,
            file::QUOTA_EXCEEDED,
            file::FILE_TOO_LARGE,
            file::RESOURCE_BUSY,
            file::EXECUTABLE_FILE_BUSY,
            file::DEADLOCK,
            file::CROSSES_DEVICES,
            file::TOO_MANY_LINKS,
            file::INVALID_FILENAME,
            file::ARGUMENT_LIST_TOO_LONG,
            file::INTERRUPTED,
            file::UNSUPPORTED,
            file::UNEXPECTED_EOF,
            file::OUT_OF_MEMORY,
        ];

        let set: HashSet<NestedErrorKind> = errs.iter().copied().collect();
        assert_eq!(set.len(), 40);
    }


    #[test]
    fn test_err_kind_value_uniqueness() {
        use kind::*;
        use ::std::collections::HashSet;
        let errs: [NestedErrorKind; 40] = [
            store::NOT_FOUND,
            file::OTHER,
            file::NOT_FOUND,
            file::PERMISSION_DENIED,
            file::CONNECTION_REFUSED,
            file::CONNECTION_RESET,
            file::HOST_UNREACHABLE,
            file::NETWORK_UNREACHABLE,
            file::CONNECTION_ABORTED,
            file::NOT_CONNECTED,
            file::ADDR_IN_USE,
            file::ADDR_NOT_AVAILABLE,
            file::NETWORK_DOWN,
            file::BROKEN_PIPE,
            file::ALREADY_EXISTS,
            file::WOULD_BLOCK,
            file::NOT_A_DIRECTORY,
            file::IS_A_DIRECTORY,
            file::DIRECTORY_NOT_EMPTY,
            file::READ_ONLY_FILESYSTEM,
            file::STALE_NETWORK_FILE_HANDLE,
            file::INVALID_INPUT,
            file::INVALID_DATA,
            file::TIMED_OUT,
            file::WRITE_ZERO,
            file::STORAGE_FULL,
            file::NOT_SEEKABLE,
            file::QUOTA_EXCEEDED,
            file::FILE_TOO_LARGE,
            file::RESOURCE_BUSY,
            file::EXECUTABLE_FILE_BUSY,
            file::DEADLOCK,
            file::CROSSES_DEVICES,
            file::TOO_MANY_LINKS,
            file::INVALID_FILENAME,
            file::ARGUMENT_LIST_TOO_LONG,
            file::INTERRUPTED,
            file::UNSUPPORTED,
            file::UNEXPECTED_EOF,
            file::OUT_OF_MEMORY,
        ];

        let set: HashSet<_p::R> = errs.iter().map(|ec| ec.value()).collect();
        assert_eq!(set.len(), 40);
    }


    #[test]
    fn test_err_kind_category() {
        use kind::*;
        assert_eq!(store::NOT_FOUND.category(), category::STORE);
        assert_eq!(file::OTHER.category(), category::FILE);
        assert_eq!(file::NOT_FOUND.category(), category::FILE);
        assert_eq!(file::PERMISSION_DENIED.category(), category::FILE);
        assert_eq!(file::CONNECTION_REFUSED.category(), category::FILE);
        assert_eq!(file::CONNECTION_RESET.category(), category::FILE);
        assert_eq!(file::HOST_UNREACHABLE.category(), category::FILE);
        assert_eq!(file::NETWORK_UNREACHABLE.category(), category::FILE);
        assert_eq!(file::CONNECTION_ABORTED.category(), category::FILE);
        assert_eq!(file::NOT_CONNECTED.category(), category::FILE);
        assert_eq!(file::ADDR_IN_USE.category(), category::FILE);
        assert_eq!(file::ADDR_NOT_AVAILABLE.category(), category::FILE);
        assert_eq!(file::NETWORK_DOWN.category(), category::FILE);
        assert_eq!(file::BROKEN_PIPE.category(), category::FILE);
        assert_eq!(file::ALREADY_EXISTS.category(), category::FILE);
        assert_eq!(file::WOULD_BLOCK.category(), category::FILE);
        assert_eq!(file::NOT_A_DIRECTORY.category(), category::FILE);
        assert_eq!(file::IS_A_DIRECTORY.category(), category::FILE);
        assert_eq!(file::DIRECTORY_NOT_EMPTY.category(), category::FILE);
        assert_eq!(file::READ_ONLY_FILESYSTEM.category(), category::FILE);
        assert_eq!(file::STALE_NETWORK_FILE_HANDLE.category(), category::FILE);
        assert_eq!(file::INVALID_INPUT.category(), category::FILE);
        assert_eq!(file::INVALID_DATA.category(), category::FILE);
        assert_eq!(file::TIMED_OUT.category(), category::FILE);
        assert_eq!(file::WRITE_ZERO.category(), category::FILE);
        assert_eq!(file::STORAGE_FULL.category(), category::FILE);
        assert_eq!(file::NOT_SEEKABLE.category(), category::FILE);
        assert_eq!(file::QUOTA_EXCEEDED.category(), category::FILE);
        assert_eq!(file::FILE_TOO_LARGE.category(), category::FILE);
        assert_eq!(file::RESOURCE_BUSY.category(), category::FILE);
        assert_eq!(file::EXECUTABLE_FILE_BUSY.category(), category::FILE);
        assert_eq!(file::DEADLOCK.category(), category::FILE);
        assert_eq!(file::CROSSES_DEVICES.category(), category::FILE);
        assert_eq!(file::TOO_MANY_LINKS.category(), category::FILE);
        assert_eq!(file::INVALID_FILENAME.category(), category::FILE);
        assert_eq!(file::ARGUMENT_LIST_TOO_LONG.category(), category::FILE);
        assert_eq!(file::INTERRUPTED.category(), category::FILE);
        assert_eq!(file::UNSUPPORTED.category(), category::FILE);
        assert_eq!(file::UNEXPECTED_EOF.category(), category::FILE);
        assert_eq!(file::OUT_OF_MEMORY.category(), category::FILE);
    }


    #[test]
    fn test_err_kind_from_value() {
        use kind::*;
        assert_eq!(
            NestedErrorKind::from_value(store::NOT_FOUND.value()).unwrap(),
            store::NOT_FOUND
        );
        assert_eq!(
            NestedErrorKind::from_value(file::OTHER.value()).unwrap(), file::OTHER
        );
        assert_eq!(
            NestedErrorKind::from_value(file::NOT_FOUND.value()).unwrap(),
            file::NOT_FOUND
        );
        assert_eq!(
            NestedErrorKind::from_value(file::PERMISSION_DENIED.value()).unwrap(),
            file::PERMISSION_DENIED
        );
        assert_eq!(
            NestedErrorKind::from_value(file::CONNECTION_REFUSED.value()).unwrap(),
            file::CONNECTION_REFUSED
        );
        assert_eq!(
            NestedErrorKind::from_value(file::CONNECTION_RESET.value()).unwrap(),
            file::CONNECTION_RESET
        );
        assert_eq!(
            NestedErrorKind::from_value(file::HOST_UNREACHABLE.value()).unwrap(),
            file::HOST_UNREACHABLE
        );
        assert_eq!(
            NestedErrorKind::from_value(file::NETWORK_UNREACHABLE.value()).unwrap(),
            file::NETWORK_UNREACHABLE
        );
        assert_eq!(
            NestedErrorKind::from_value(file::CONNECTION_ABORTED.value()).unwrap(),
            file::CONNECTION_ABORTED
        );
        assert_eq!(
            NestedErrorKind::from_value(file::NOT_CONNECTED.value()).unwrap(),
            file::NOT_CONNECTED
        );
        assert_eq!(
            NestedErrorKind::from_value(file::ADDR_IN_USE.value()).unwrap(),
            file::ADDR_IN_USE
        );
        assert_eq!(
            NestedErrorKind::from_value(file::ADDR_NOT_AVAILABLE.value()).unwrap(),
            file::ADDR_NOT_AVAILABLE
        );
        assert_eq!(
            NestedErrorKind::from_value(file::NETWORK_DOWN.value()).unwrap(),
            file::NETWORK_DOWN
        );
        assert_eq!(
            NestedErrorKind::from_value(file::BROKEN_PIPE.value()).unwrap(),
            file::BROKEN_PIPE
        );
        assert_eq!(
            NestedErrorKind::from_value(file::ALREADY_EXISTS.value()).unwrap(),
            file::ALREADY_EXISTS
        );
        assert_eq!(
            NestedErrorKind::from_value(file::WOULD_BLOCK.value()).unwrap(),
            file::WOULD_BLOCK
        );
        assert_eq!(
            NestedErrorKind::from_value(file::NOT_A_DIRECTORY.value()).unwrap(),
            file::NOT_A_DIRECTORY
        );
        assert_eq!(
            NestedErrorKind::from_value(file::IS_A_DIRECTORY.value()).unwrap(),
            file::IS_A_DIRECTORY
        );
        assert_eq!(
            NestedErrorKind::from_value(file::DIRECTORY_NOT_EMPTY.value()).unwrap(),
            file::DIRECTORY_NOT_EMPTY
        );
        assert_eq!(
            NestedErrorKind::from_value(file::READ_ONLY_FILESYSTEM.value()).unwrap(),
            file::READ_ONLY_FILESYSTEM
        );
        assert_eq!(
            NestedErrorKind::from_value(file::STALE_NETWORK_FILE_HANDLE.value())
            .unwrap(), file::STALE_NETWORK_FILE_HANDLE
        );
        assert_eq!(
            NestedErrorKind::from_value(file::INVALID_INPUT.value()).unwrap(),
            file::INVALID_INPUT
        );
        assert_eq!(
            NestedErrorKind::from_value(file::INVALID_DATA.value()).unwrap(),
            file::INVALID_DATA
        );
        assert_eq!(
            NestedErrorKind::from_value(file::TIMED_OUT.value()).unwrap(),
            file::TIMED_OUT
        );
        assert_eq!(
            NestedErrorKind::from_value(file::WRITE_ZERO.value()).unwrap(),
            file::WRITE_ZERO
        );
        assert_eq!(
            NestedErrorKind::from_value(file::STORAGE_FULL.value()).unwrap(),
            file::STORAGE_FULL
        );
        assert_eq!(
            NestedErrorKind::from_value(file::NOT_SEEKABLE.value()).unwrap(),
            file::NOT_SEEKABLE
        );
        assert_eq!(
            NestedErrorKind::from_value(file::QUOTA_EXCEEDED.value()).unwrap(),
            file::QUOTA_EXCEEDED
        );
        assert_eq!(
            NestedErrorKind::from_value(file::FILE_TOO_LARGE.value()).unwrap(),
            file::FILE_TOO_LARGE
        );
        assert_eq!(
            NestedErrorKind::from_value(file::RESOURCE_BUSY.value()).unwrap(),
            file::RESOURCE_BUSY
        );
        assert_eq!(
            NestedErrorKind::from_value(file::EXECUTABLE_FILE_BUSY.value()).unwrap(),
            file::EXECUTABLE_FILE_BUSY
        );
        assert_eq!(
            NestedErrorKind::from_value(file::DEADLOCK.value()).unwrap(), file::DEADLOCK
        );
        assert_eq!(
            NestedErrorKind::from_value(file::CROSSES_DEVICES.value()).unwrap(),
            file::CROSSES_DEVICES
        );
        assert_eq!(
            NestedErrorKind::from_value(file::TOO_MANY_LINKS.value()).unwrap(),
            file::TOO_MANY_LINKS
        );
        assert_eq!(
            NestedErrorKind::from_value(file::INVALID_FILENAME.value()).unwrap(),
            file::INVALID_FILENAME
        );
        assert_eq!(
            NestedErrorKind::from_value(file::ARGUMENT_LIST_TOO_LONG.value()).unwrap(),
            file::ARGUMENT_LIST_TOO_LONG
        );
        assert_eq!(
            NestedErrorKind::from_value(file::INTERRUPTED.value()).unwrap(),
            file::INTERRUPTED
        );
        assert_eq!(
            NestedErrorKind::from_value(file::UNSUPPORTED.value()).unwrap(),
            file::UNSUPPORTED
        );
        assert_eq!(
            NestedErrorKind::from_value(file::UNEXPECTED_EOF.value()).unwrap(),
            file::UNEXPECTED_EOF
        );
        assert_eq!(
            NestedErrorKind::from_value(file::OUT_OF_MEMORY.value()).unwrap(),
            file::OUT_OF_MEMORY
        );
    }


    #[test]
    fn test_err_display() {
        use kind::*;
        assert_eq!(format!("{}", NestedError::from(store::NOT_FOUND)), "No such key.");
        assert_eq!(format!("{}", NestedError::from(file::OTHER)), "other error");
        assert_eq!(
            format!("{}", NestedError::from(file::NOT_FOUND)), "entity not found"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::PERMISSION_DENIED)),
            "permission denied"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::CONNECTION_REFUSED)),
            "connection refused"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::CONNECTION_RESET)), "connection reset"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::HOST_UNREACHABLE)), "host unreachable"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::NETWORK_UNREACHABLE)),
            "network unreachable"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::CONNECTION_ABORTED)),
            "connection aborted"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::NOT_CONNECTED)), "not connected"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::ADDR_IN_USE)), "address in use"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::ADDR_NOT_AVAILABLE)),
            "address not available"
        );
        assert_eq!(format!("{}", NestedError::from(file::NETWORK_DOWN)), "network down");
        assert_eq!(format!("{}", NestedError::from(file::BROKEN_PIPE)), "broken pipe");
        assert_eq!(
            format!("{}", NestedError::from(file::ALREADY_EXISTS)),
            "entity already exists"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::WOULD_BLOCK)), "operation would block"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::NOT_A_DIRECTORY)), "not a directory"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::IS_A_DIRECTORY)), "is a directory"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::DIRECTORY_NOT_EMPTY)),
            "directory not empty"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::READ_ONLY_FILESYSTEM)),
            "read-only filesystem or storage medium"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::STALE_NETWORK_FILE_HANDLE)),
            "stale network file handle"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::INVALID_INPUT)),
            "invalid input parameter"
        );
        assert_eq!(format!("{}", NestedError::from(file::INVALID_DATA)), "invalid data");
        assert_eq!(format!("{}", NestedError::from(file::TIMED_OUT)), "timed out");
        assert_eq!(format!("{}", NestedError::from(file::WRITE_ZERO)), "write zero");
        assert_eq!(
            format!("{}", NestedError::from(file::STORAGE_FULL)), "no storage space"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::NOT_SEEKABLE)),
            "seek on unseekable file"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::QUOTA_EXCEEDED)), "quota exceeded"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::FILE_TOO_LARGE)), "file too large"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::RESOURCE_BUSY)), "resource busy"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::EXECUTABLE_FILE_BUSY)),
            "executable file busy"
        );
        assert_eq!(format!("{}", NestedError::from(file::DEADLOCK)), "deadlock");
        assert_eq!(
            format!("{}", NestedError::from(file::CROSSES_DEVICES)),
            "cross-device link or rename"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::TOO_MANY_LINKS)), "too many links"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::INVALID_FILENAME)), "invalid filename"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::ARGUMENT_LIST_TOO_LONG)),
            "argument list too long"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::INTERRUPTED)), "operation interrupted"
        );
        assert_eq!(format!("{}", NestedError::from(file::UNSUPPORTED)), "unsupported");
        assert_eq!(
            format!("{}", NestedError::from(file::UNEXPECTED_EOF)),
            "unexpected end of file"
        );
        assert_eq!(
            format!("{}", NestedError::from(file::OUT_OF_MEMORY)), "out of memory"
        );
    }


    #[test]
    fn test_category_types() {
        assert_eq!(StoreError::NotFound.kind(), kind::store::NOT_FOUND);
        assert_eq!(StoreError::NotFound.category(), category::STORE);
        assert_eq!(StoreError::NotFound.name(), "NOT_FOUND");
        assert_eq!(NestedErrorKind::from(StoreError::NotFound), kind::store::NOT_FOUND);
        assert_eq!(
            NestedError::from(StoreError::NotFound).kind(), kind::store::NOT_FOUND
        );
    }


    #[test]
    fn test_category_types_display() {
        assert_eq!(format!("{}", StoreError::NotFound), "No such key.");
    }

}

