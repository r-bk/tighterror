//! This is a test crate to check `tighterror.kdl`
//! with minimal configuration in no_std environment.

#![deny(warnings)]
#![no_std]

/// Crate errors.
pub mod errors {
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

    // Checks that a no_std crate gets the error trait by default: the error
    // implements the trait from core, which needs no std.
    #[test]
    fn test_error_trait() {
        fn is_error<T: core::error::Error>(_: &T) {}
        is_error(&Error::from(kind::BAD_FILE));
    }

    // Checks that a category type converts into a Result and implements the
    // error trait from core in a no_std crate, also with a variant that has
    // a field and a format. It simulates a function that fails with the
    // category type.
    #[test]
    fn test_category_type() {
        // fail with a variant, and with the module's error
        let _res: Result<(), GeneralError> = GeneralError::BadFile.into();
        let _res: Result<(), Error> = GeneralError::BadArg.into();

        // the category type is an error of core
        fn is_error<T: core::error::Error>(_: &T) {}
        is_error(&GeneralError::IoError { code: 5 });
    }
}
