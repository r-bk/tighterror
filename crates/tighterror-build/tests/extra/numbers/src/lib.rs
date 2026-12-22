//! This is a test crate to check `tighterror.kdl`
//! with numbered errors and categories.

#![deny(missing_docs)]
#![deny(warnings)]

/// Crate errors.
pub mod errors {
    tighterror::include_errors!(errors);

    #[cfg(test)]
    mod layout_tests {
        use super::*;

        // Checks the layout of an error kind whose numbers leave holes: the
        // largest error number, 4, takes three variant bits, and the
        // largest category number, 2, two category bits. It pins the values
        // that the generated code holds for this spec.
        #[test]
        fn test_layout() {
            // the bits follow the largest numbers
            assert_eq!(_p::CAT_BITS, 2);
            assert_eq!(_p::VAR_BITS, 3);
            assert_eq!(_p::KIND_BITS, 5);
            assert_eq!(_p::CAT_MAX, 2);

            // the kinds take their numbers, not their positions
            let value: u8 = kind::BAD_TOKEN.value();
            assert_eq!(value, 0b00_001);
            assert_eq!(kind::QUEUE_FULL.value(), 0b00_011);
            assert_eq!(kind::EMPTY.value(), 0b00_100);
            assert_eq!(kind::NOT_FOUND.value(), 0b10_010);

            // the categories take their numbers
            assert_eq!(kind::BAD_TOKEN.category(), category::PARSER);
            assert_eq!(kind::NOT_FOUND.category(), category::IO);
        }

        // Checks that from_value takes the numbered kinds and rejects the
        // holes: a variant without an error in a category, one above the
        // largest, and every variant of a category number without a
        // category.
        #[test]
        fn test_holes() {
            // every numbered kind comes back
            for k in [
                kind::BAD_TOKEN,
                kind::QUEUE_FULL,
                kind::EMPTY,
                kind::NOT_FOUND,
            ] {
                assert_eq!(ErrorKind::from_value(k.value()), Some(k));
            }

            // the variant 2 of Parser and 1 of Io have no error
            assert_eq!(ErrorKind::from_value(0b00_010), None);
            assert_eq!(ErrorKind::from_value(0b10_001), None);

            // the variants above the largest of each category
            assert_eq!(ErrorKind::from_value(0b00_101), None);
            assert_eq!(ErrorKind::from_value(0b10_011), None);

            // the category number 1 has no category, nor has 3
            assert_eq!(ErrorKind::from_value(0b01_001), None);
            assert_eq!(ErrorKind::from_value(0b11_001), None);
        }

        // Checks the names and the texts of the numbered kinds, which come
        // from the tables that the holes leave gaps in.
        #[test]
        fn test_names() {
            // the names and the texts of the kinds
            assert_eq!(kind::QUEUE_FULL.name(), "QUEUE_FULL");
            assert_eq!(kind::EMPTY.name(), "EMPTY");
            assert_eq!(kind::NOT_FOUND.name(), "NOT_FOUND");
            assert_eq!(
                Error::from(kind::BAD_TOKEN).to_string(),
                "Decoded an invalid token."
            );
            assert_eq!(Error::from(kind::NOT_FOUND).to_string(), "File not found.");

            // the names of the categories
            assert_eq!(category::PARSER.name(), "PARSER");
            assert_eq!(category::IO.name(), "IO");
        }
    }
}

/// Errors of a module with a single category.
pub mod single {
    tighterror::include_errors!(single);

    #[cfg(test)]
    mod layout_tests {
        use super::*;

        // Checks a module whose only category, numbered 0, has a hole: it
        // takes no category bits, and from_value rejects the hole and the
        // variants above the largest number.
        #[test]
        fn test_holes() {
            // no category bits, two variant bits for the number 3
            assert_eq!(_p::CAT_BITS, 0);
            assert_eq!(_p::VAR_BITS, 2);

            // the kinds take their numbers
            let value: u8 = kind::BAD_ARG.value();
            assert_eq!(value, 1);
            assert_eq!(kind::TIMEOUT.value(), 3);
            assert_eq!(ErrorKind::from_value(3), Some(kind::TIMEOUT));

            // the hole, the value 0 and the values above are rejected
            assert_eq!(ErrorKind::from_value(2), None);
            assert_eq!(ErrorKind::from_value(0), None);
            assert_eq!(ErrorKind::from_value(4), None);
        }
    }
}

/// Errors that relay the errors of other crates.
pub mod relay {
    tighterror::include_errors!(relay);

    #[cfg(test)]
    mod layout_tests {
        use super::*;
        use test_wrap_render::errors as render;
        use test_wrap_text::errors as text;

        // Checks a module that wraps in categories numbered 2 and 3, next to
        // its own category 0: the category 1 is a hole, below the wrapped
        // categories.
        #[test]
        fn test_layout() {
            // two category bits above the four of the render kinds
            assert_eq!(_p::CAT_BITS, 2);
            assert_eq!(_p::VAR_BITS, 4);
            assert_eq!(_p::KIND_BITS, 6);

            // a wrapped kind sits in its numbered category
            let e = Error::from(text::Error::from(text::kind::NO_FONT));
            assert_eq!(e.category(), category::TEXT);
            let value: u8 = e.kind().value();
            assert_eq!(value, 2 << 4 | text::kind::NO_FONT.value() as u8);
            assert_eq!(e.kind().wrapped(), Some(text::kind::NO_FONT));
            let e = Error::from(render::Error::from(render::kind::TIMEOUT));
            assert_eq!(e.category(), category::RENDER);
            assert_eq!(e.kind().value() >> 4, 3);
            assert_eq!(ErrorKind::from_value(e.kind().value()), Some(e.kind()));

            // a kind of the own category is accepted, and one of the hole
            // is rejected
            assert_eq!(ErrorKind::from_value(1), Some(kind::TIMEOUT));
            assert_eq!(ErrorKind::from_value(1 << 4 | 1), None);
        }
    }
}
