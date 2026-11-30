//! This is a test crate to check `tighterror.kdl`
//! with custom type names.

#![deny(missing_docs)]
#![deny(warnings)]

/// Crate errors.
pub mod errors {
    include!(concat!(env!("OUT_DIR"), "/tighterror.rs"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_name() {
        fn foo(e: errors::IcError, name: &str) {
            assert_eq!(format!("{}", e.kind()), name);
        }
        foo(errors::kind::BAD_INPUT.into(), "BAD_INPUT");
    }

    #[test]
    fn test_error_kind_name() {
        fn foo(ec: errors::IcErrorKind, name: &str) {
            assert_eq!(format!("{ec}"), name);
        }
        foo(errors::kind::BAD_INPUT, "BAD_INPUT");
    }

    #[test]
    fn test_error_cat_name() {
        fn foo(ec: errors::IcErrorCategory, name: &str) {
            assert_eq!(format!("{ec}"), name);
        }
        foo(errors::category::GENERAL, "GENERAL");
    }

    // Checks that a category type converts into the error and kind types
    // of their custom names. It simulates a module that renames them and
    // turns off the conversions into Result and the error trait.
    #[test]
    fn test_category_type() {
        // the kind and the error keep the kind of the variant
        let e = errors::GeneralError::BadInput;
        assert_eq!(errors::IcErrorKind::from(e), errors::kind::BAD_INPUT);
        let e = errors::IcError::from(errors::GeneralError::BadInput);
        assert_eq!(e.kind(), errors::kind::BAD_INPUT);

        // the conversions into Result of the category type remain
        let r: Result<(), errors::IcError> = errors::GeneralError::LongDescription.into();
        assert_eq!(r.unwrap_err().kind(), errors::kind::LONG_DESCRIPTION);
    }
}
