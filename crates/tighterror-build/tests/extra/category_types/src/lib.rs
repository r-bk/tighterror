//! This is a test crate to check the category types of `tighterror.kdl`.

#![deny(missing_docs)]
#![deny(warnings)]

/// Crate errors.
pub mod errors {
    tighterror::include_errors!(errors);
}

/// Errors with a module of kinds per category.
pub mod nested_errors {
    tighterror::include_errors!(nested_errors);
}

#[cfg(test)]
mod tests {
    use crate::{
        errors::{ArgsError, Error, ErrorKind, FileError, category, kind},
        nested_errors::{self, ParserError, ProcessorError},
    };

    // Checks that a variant of a category type tells the kind, the category,
    // the name and the display text of its error. It simulates the module
    // default, a category that names its type, and an error without a
    // display text.
    #[test]
    fn test_variant_tells_its_error() {
        // a variant of the module default type
        let e = ArgsError::NoSuchOption;
        assert_eq!(e.kind(), kind::NO_SUCH_OPTION);
        assert_eq!(e.category(), category::ARGS);
        assert_eq!(e.name(), "NO_SUCH_OPTION");
        assert_eq!(e.to_string(), "The command line has an unknown option.");

        // an error without a display text shows its name
        assert_eq!(ArgsError::NoValue.to_string(), "NO_VALUE");

        // a variant of the type that its category names
        let e = FileError::NoSuchFile;
        assert_eq!(e.kind(), kind::NO_SUCH_FILE);
        assert_eq!(e.category(), category::IO);
        assert_eq!(e.to_string(), "The file doesn't exist.");

        // a variant named like the Kind type of tighterror::Error
        let e = FileError::Kind;
        assert_eq!(tighterror::Error::kind(&e), kind::KIND);
    }

    // Checks that the trait methods of tighterror::Error agree with the
    // methods of the category type. It simulates code that is generic over
    // tighterror errors.
    #[test]
    fn test_tighterror_error_trait() {
        // read the kind and the category through the trait
        fn parts<E: tighterror::Error>(e: &E) -> (E::Kind, E::Category) {
            (e.kind(), e.category())
        }
        assert_eq!(
            parts(&ArgsError::ConflictingOptions),
            (kind::CONFLICTING_OPTIONS, category::ARGS)
        );
    }

    // Checks that `?` turns a category type into the module's Error and
    // keeps its kind. It simulates a parser that fails with a category type,
    // called by a function that fails with Error.
    #[test]
    fn test_question_mark_into_error() {
        // the parser fails with a category type
        fn parse(arg: &str) -> Result<&str, ArgsError> {
            match arg {
                "" => Err(ArgsError::NoValue),
                a if a.starts_with('-') => Err(ArgsError::NoSuchOption),
                a => Ok(a),
            }
        }

        // the caller passes its error on with `?`
        fn run(arg: &str) -> Result<&str, Error> {
            Ok(parse(arg)?)
        }

        assert_eq!(run("x"), Ok("x"));
        assert_eq!(run("--tabs").unwrap_err().kind(), kind::NO_SUCH_OPTION);
        assert_eq!(run("").unwrap_err().to_string(), "NO_VALUE");
    }

    // Checks that `.into()` turns a variant into an `Err` of the category
    // type, of the module's Error and into an ErrorKind. It simulates early
    // returns from functions of either error type.
    #[test]
    fn test_into() {
        // into an Err of the category type
        fn parse() -> Result<(), ArgsError> {
            ArgsError::ConflictingOptions.into()
        }
        assert!(matches!(parse(), Err(ArgsError::ConflictingOptions)));

        // into an Err of the module's Error
        fn open() -> Result<(), Error> {
            FileError::NoSuchFile.into()
        }
        assert_eq!(open().unwrap_err().kind(), kind::NO_SUCH_FILE);

        // into an ErrorKind
        assert_eq!(ErrorKind::from(ArgsError::NoValue), kind::NO_VALUE);
    }

    // Checks that a match on a category type needs no `_` arm in the crate
    // that defines it. It simulates a caller that reports each error of a
    // category in its own way.
    #[test]
    fn test_exhaustive_match() {
        // name every variant, and no `_` arm
        let short = |e: ArgsError| match e {
            ArgsError::NoSuchOption => "option",
            ArgsError::ConflictingOptions => "conflict",
            ArgsError::NoValue => "value",
        };
        assert_eq!(short(ArgsError::NoValue), "value");
    }

    // Checks that a category type implements the error trait of core when
    // the module does. It simulates a caller that boxes the error.
    #[test]
    fn test_error_trait() {
        // box the error as a trait object
        let e: Box<dyn core::error::Error> = Box::new(ArgsError::NoSuchOption);
        assert_eq!(e.to_string(), "The command line has an unknown option.");
    }

    // Checks the category types of a module that puts the kinds of each
    // category in a module of its own. It simulates two categories that
    // hold an error of the same name.
    #[test]
    fn test_nested_kinds() {
        // the variants of the same name are different kinds
        assert_eq!(
            ParserError::BadFile.kind(),
            nested_errors::kind::parser::BAD_FILE
        );
        assert_eq!(
            ProcessorError::BadFile.kind(),
            nested_errors::kind::processor::BAD_FILE
        );

        // `?` turns them into the module's Error
        fn read() -> Result<(), ProcessorError> {
            Err(ProcessorError::BadFile)
        }
        fn load() -> Result<(), nested_errors::Error> {
            read()?;
            Ok(())
        }
        assert_eq!(
            load().unwrap_err().to_string(),
            "Processor file is malformed or missing."
        );
    }

    // Checks that a category without a category type and a wrapped one
    // still convert into the module's Error. It simulates a module that
    // mixes them with category types.
    #[test]
    fn test_other_categories() {
        // an error of a category without a category type
        let e: Error = kind::TIMEOUT.into();
        assert_eq!(e.category(), category::GENERAL);

        // an error of the wrapped crate
        let e: Error = ErrorKind::from(test_wrap_text::errors::kind::NO_FONT).into();
        assert_eq!(e.category(), category::TEXT);
    }
}
