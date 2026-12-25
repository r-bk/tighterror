//! This is a test crate to check `tighterror.kdl`
//! with categories of I/O errors.

#![deny(missing_docs)]
#![deny(warnings)]

/// Crate errors.
pub mod errors {
    tighterror::include_errors!(errors);
}

/// Errors with a namespace per category and custom type names, next to the
/// wrapped errors of another crate.
pub mod nested {
    tighterror::include_errors!(nested);
}

/// I/O errors alone.
pub mod io_only {
    tighterror::include_errors!(io_only);
}

#[cfg(test)]
mod tests {
    use crate::{errors, io_only, nested};
    use std::io;

    // Every stable std kind, in the order of the numbers of their errors,
    // which start at 1.
    const IO_KINDS: [io::ErrorKind; 39] = [
        io::ErrorKind::Other,
        io::ErrorKind::NotFound,
        io::ErrorKind::PermissionDenied,
        io::ErrorKind::ConnectionRefused,
        io::ErrorKind::ConnectionReset,
        io::ErrorKind::HostUnreachable,
        io::ErrorKind::NetworkUnreachable,
        io::ErrorKind::ConnectionAborted,
        io::ErrorKind::NotConnected,
        io::ErrorKind::AddrInUse,
        io::ErrorKind::AddrNotAvailable,
        io::ErrorKind::NetworkDown,
        io::ErrorKind::BrokenPipe,
        io::ErrorKind::AlreadyExists,
        io::ErrorKind::WouldBlock,
        io::ErrorKind::NotADirectory,
        io::ErrorKind::IsADirectory,
        io::ErrorKind::DirectoryNotEmpty,
        io::ErrorKind::ReadOnlyFilesystem,
        io::ErrorKind::StaleNetworkFileHandle,
        io::ErrorKind::InvalidInput,
        io::ErrorKind::InvalidData,
        io::ErrorKind::TimedOut,
        io::ErrorKind::WriteZero,
        io::ErrorKind::StorageFull,
        io::ErrorKind::NotSeekable,
        io::ErrorKind::QuotaExceeded,
        io::ErrorKind::FileTooLarge,
        io::ErrorKind::ResourceBusy,
        io::ErrorKind::ExecutableFileBusy,
        io::ErrorKind::Deadlock,
        io::ErrorKind::CrossesDevices,
        io::ErrorKind::TooManyLinks,
        io::ErrorKind::InvalidFilename,
        io::ErrorKind::ArgumentListTooLong,
        io::ErrorKind::Interrupted,
        io::ErrorKind::Unsupported,
        io::ErrorKind::UnexpectedEof,
        io::ErrorKind::OutOfMemory,
    ];

    // Checks the conversion of every stable std kind and back, in each
    // module. It pins the value of each: the number of the category, then the
    // number of the error.
    #[test]
    fn test_every_kind() {
        for (i, &io_kind) in IO_KINDS.iter().enumerate() {
            let number = i + 1;

            // the category 1 above 8 variant bits
            let k = errors::ErrorKind::from(io_kind);
            assert_eq!(usize::from(k.value()), 1 << 8 | number, "{io_kind:?}");
            assert_eq!(k.category(), errors::category::IO);
            assert_eq!(k.io_kind(), Some(io_kind));

            // the category 1 above the 6 bits that the errors need
            let k = nested::NestedErrorKind::from(io_kind);
            assert_eq!(usize::from(k.value()), 1 << 6 | number, "{io_kind:?}");
            assert_eq!(k.category(), nested::category::FILE);
            assert_eq!(k.io_kind(), Some(io_kind));

            // the only category takes no bits
            let k = io_only::ErrorKind::from(io_kind);
            assert_eq!(usize::from(k.value()), number, "{io_kind:?}");
            assert_eq!(k.io_kind(), Some(io_kind));
        }
    }

    // Checks that `?` converts a real I/O error. It simulates a function
    // that opens a file that doesn't exist, in a module with flat kinds and
    // in one with a namespace per category, where another category has an
    // error of the same name.
    #[test]
    fn test_question_mark() {
        fn open() -> Result<std::fs::File, errors::Error> {
            Ok(std::fs::File::open("no-such-file")?)
        }
        fn open_nested() -> Result<std::fs::File, nested::NestedError> {
            Ok(std::fs::File::open("no-such-file")?)
        }

        // the error has the kind and the text of its std kind
        let e = open().unwrap_err();
        assert_eq!(e.kind(), errors::kind::NOT_FOUND);
        assert_eq!(e.category(), errors::category::IO);
        assert_eq!(e.to_string(), "entity not found");

        // the category tells the two errors of one name apart
        let e = open_nested().unwrap_err();
        assert_eq!(e.kind(), nested::kind::file::NOT_FOUND);
        assert_ne!(e.kind(), nested::kind::store::NOT_FOUND);
    }

    // Checks the errors that end in `OTHER`: one made with `io::Error::other`,
    // and an OS error whose std kind is unstable, so that the generated code
    // can't name it. EMFILE, "too many open files", is 24 on Linux.
    #[test]
    fn test_other() {
        let e = errors::Error::from(io::Error::other("lost"));
        assert_eq!(e.kind(), errors::kind::OTHER);
        assert_eq!(e.to_string(), "other error");

        if cfg!(target_os = "linux") {
            let e = errors::Error::from(io::Error::from_raw_os_error(24));
            assert_eq!(e.kind(), errors::kind::OTHER);
            assert_eq!(e.kind().io_kind(), Some(io::ErrorKind::Other));
        }
    }

    // Checks that an error of another category has no std kind, even when it
    // shares its name with an I/O error.
    #[test]
    fn test_no_io_kind() {
        assert_eq!(errors::kind::BAD_ARG.io_kind(), None);
        assert_eq!(nested::kind::store::NOT_FOUND.io_kind(), None);
    }

    // Checks a module that both wraps the errors of another crate and holds
    // the I/O errors. It simulates an application on top of a library with
    // a tighterror of its own.
    #[test]
    fn test_wrapping_module() {
        let text = test_wrap_text::errors::kind::NO_FONT;

        // a wrapped kind comes back, and has no std kind
        let k = nested::NestedErrorKind::from(text);
        assert_eq!(k.category(), nested::category::TEXT);
        assert_eq!(k.wrapped(), Some(text));
        assert_eq!(k.io_kind(), None);

        // an I/O error is not a wrapped one
        let k = nested::NestedErrorKind::from(io::ErrorKind::TimedOut);
        assert_eq!(k.wrapped::<test_wrap_text::errors::ErrorKind>(), None);

        // both come back from their values
        for k in [text.into(), k] {
            assert_eq!(nested::NestedErrorKind::from_value(k.value()), Some(k));
        }
    }

    // Checks that the `category-type` of a module skips its category of I/O
    // errors and still applies to the others.
    #[test]
    fn test_category_type() {
        let e: nested::NestedError = nested::StoreError::NotFound.into();
        assert_eq!(e.kind(), nested::kind::store::NOT_FOUND);
    }
}
