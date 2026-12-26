//! This is a test crate to check `tighterror.kdl`
//! with deprecated errors and categories.
//!
//! It denies warnings, so a use of a deprecated item inside the generated
//! code fails its build.
//! Some of the deprecated items have a doc of several lines or a long note,
//! since clippy checks the lines between an attribute and a doc.

#![deny(warnings)]

/// Errors with flat kinds and category types.
pub mod errors {
    tighterror::include_errors!(errors);
}

/// Errors with a module of kinds per category.
pub mod nested {
    tighterror::include_errors!(nested);
}

/// Errors that come from another crate and from the I/O of the platform.
pub mod sources {
    tighterror::include_errors!(sources);
}

/// The same errors in a module that is deprecated as a whole.
///
/// It isn't a part of the unit tests, because the test harness of Rust uses
/// the generated tests, and there is no way to allow that.
#[cfg(not(test))]
#[deprecated(note = "use the modules of the crate root instead")]
pub mod old {
    /// Errors with flat kinds and category types.
    pub mod errors {
        tighterror::include_errors!(errors);
    }

    /// Errors with a module of kinds per category.
    pub mod nested {
        tighterror::include_errors!(nested);
    }

    /// Errors that come from another crate and from the I/O of the platform.
    pub mod sources {
        tighterror::include_errors!(sources);
    }
}

#[cfg(test)]
#[allow(deprecated)]
mod tests {
    use super::*;
    use test_wrap_text::errors::kind as text_kind;

    // Checks that a deprecated error works as any other one. It simulates a
    // crate that deprecates errors which its functions still return.
    #[test]
    fn test_deprecated_error() {
        use errors::{ErrorKind, ParserError, category, kind};

        // a deprecated kind keeps its name, category and value
        assert_eq!(kind::BAD_TOKEN.name(), "BAD_TOKEN");
        assert_eq!(kind::BAD_TOKEN.category(), category::PARSER);
        assert_eq!(
            ErrorKind::from_value(kind::QUEUE_FULL.value()),
            Some(kind::QUEUE_FULL)
        );

        // a deprecated variant keeps its fields, and converts with `?`
        fn parse() -> Result<(), ParserError<'static>> {
            ParserError::BadToken { token: "<<" }.into()
        }
        fn run() -> Result<(), errors::Error> {
            Ok(parse()?)
        }
        let e = parse().unwrap_err();
        assert_eq!(e.to_string(), "invalid token \"<<\"");
        let e = run().unwrap_err();
        assert_eq!(e.kind(), kind::BAD_TOKEN);
        assert_eq!(e.to_string(), "Decoded an invalid token.");
    }

    // Checks that a deprecated category works as any other one. It simulates
    // a caller that handles the whole category in one match arm.
    #[test]
    fn test_deprecated_category() {
        use errors::{Error, NetError, category, kind};

        // the category type converts into Error, and keeps its kind
        let e = Error::from(NetError::NoRoute);
        assert_eq!(e.kind(), kind::NO_ROUTE);
        assert_eq!(e.to_string(), "There is no route to the host.");

        // its constant matches the errors of the category
        assert!(matches!(e.category(), category::NET));
        assert!(!matches!(kind::NOT_FOUND.category(), category::NET));

        // the same without flat kinds
        assert_eq!(nested::kind::net::BAD_TOKEN.category().name(), "NET");
    }

    // Checks that a deprecated category that wraps the errors of another
    // crate, and one of I/O errors, still convert them.
    #[test]
    fn test_deprecated_sources() {
        use sources::{Error, ErrorKind, category, kind};

        // an error of the other crate
        let e = Error::from(test_wrap_text::errors::Error::from(text_kind::NO_FONT));
        assert_eq!(e.category(), category::TEXT);
        assert_eq!(e.kind().name(), "NO_FONT");
        assert_eq!(e.to_string(), "Font is missing.");
        assert_eq!(ErrorKind::from_value(e.kind().value()), Some(e.kind()));

        // an I/O error
        let e = Error::from(std::io::Error::from(std::io::ErrorKind::NotFound));
        assert_eq!(e.kind(), kind::NOT_FOUND);
        assert_eq!(e.kind().io_kind(), Some(std::io::ErrorKind::NotFound));
    }
}
