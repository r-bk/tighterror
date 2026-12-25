//! This is a test crate to check `tighterror.kdl`
//! with minimal configuration.

#![deny(warnings)]

/// Crate errors.
pub mod errors {
    tighterror::include_errors!(errors);
}

/// Crate errors next to a `Result` alias with one type parameter.
pub mod errors_with_alias {
    pub type Result<T> = core::result::Result<T, Error>;

    tighterror::include_errors!(errors);
}

#[cfg(test)]
mod tests {
    use super::errors::*;

    #[test]
    fn test_result_from_err() {
        let _res: Result<(), Error> = Error::from(kind::BAD_FILE).into();
    }

    #[test]
    fn test_result_from_err_kind() {
        let _res: Result<(), Error> = kind::BAD_FILE.into();
    }

    // Checks that the generated code compiles in a module that defines its
    // own `Result`, and that an error kind converts into it. It simulates a
    // crate that exports the alias from its error module.
    #[test]
    fn test_result_alias() {
        use crate::errors_with_alias::{Result, kind};

        // return the error kind through the alias
        fn fail() -> Result<()> {
            kind::BAD_FILE.into()
        }

        // the error keeps the kind
        assert_eq!(fail().unwrap_err().kind(), kind::BAD_FILE);
    }

    #[test]
    fn test_error_trait() {
        fn foo<T: std::error::Error>(e: T) -> String {
            format!("{e}")
        }
        let e: Error = kind::BAD_FILE.into();
        assert_eq!(foo(e), "BAD_FILE");
    }

    #[test]
    fn test_into_anyhow() {
        let e: anyhow::Error = Error::from(kind::BAD_FILE).into();
        assert_eq!(format!("{e}"), "BAD_FILE");
    }

    // Checks that an Option or a Result of an error takes no more space than
    // the error: the compiler stores None and Ok(()) in the value that no
    // error kind uses.
    #[test]
    fn test_option_takes_no_extra_space() {
        use core::mem::size_of;
        assert_eq!(size_of::<Error>(), 1);
        assert_eq!(size_of::<Option<Error>>(), 1);
        assert_eq!(size_of::<Result<(), Error>>(), 1);
        assert_eq!(size_of::<Option<ErrorKind>>(), 1);
    }
}
