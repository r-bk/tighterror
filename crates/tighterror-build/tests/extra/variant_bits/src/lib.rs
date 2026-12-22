//! This is a test crate to check `tighterror.kdl`
//! with modules that set their variant bits.

#![deny(missing_docs)]
#![deny(warnings)]

/// Crate errors.
pub mod errors {
    tighterror::include_errors!(errors);

    #[cfg(test)]
    mod layout_tests {
        use super::*;

        // Checks the layout of a module that sets more variant bits than its
        // errors need: the category moves up to the set bits. It pins the
        // values that the generated code holds for this spec.
        #[test]
        fn test_layout() {
            // the set bits, not the two that the errors need
            assert_eq!(_p::CAT_BITS, 1);
            assert_eq!(_p::VAR_BITS, 4);
            assert_eq!(_p::KIND_BITS, 5);

            // the kinds of the second category start above the set bits
            let value: u8 = kind::BAD_TOKEN.value();
            assert_eq!(value, 0b0_0001);
            assert_eq!(kind::QUEUE_FULL.value(), 0b0_0010);
            assert_eq!(kind::NOT_FOUND.value(), 0b1_0001);

            // the unused variants up to the set bits are rejected
            assert_eq!(ErrorKind::from_value(0b0_0011), None);
            assert_eq!(ErrorKind::from_value(0b0_1111), None);
            assert_eq!(ErrorKind::from_value(0b1_0010), None);
        }
    }
}

/// Errors that relay the errors of another crate.
pub mod relay {
    tighterror::include_errors!(relay);

    #[cfg(test)]
    mod layout_tests {
        use super::*;
        use test_wrap_text::errors as text;

        // Checks the layout of a module that wraps kinds of 3 bits and sets
        // 8 variant bits: the set bits hold the wrapped kinds, and the own
        // category starts above them.
        #[test]
        fn test_layout() {
            // the set bits, not the 3 of the wrapped kinds
            assert_eq!(_p::CAT_BITS, 1);
            assert_eq!(_p::VAR_BITS, 8);
            assert_eq!(_p::KIND_BITS, 9);

            // the own kind, above the set bits, in a u16
            let value: u16 = kind::NOT_FOUND.value();
            assert_eq!(value, 0b1_0000_0001);

            // a wrapped kind keeps its value as the variant
            let e = Error::from(text::Error::from(text::kind::NO_FONT));
            assert_eq!(e.kind().value(), text::kind::NO_FONT.value() as u16);
            assert_eq!(e.kind().wrapped(), Some(text::kind::NO_FONT));
            assert_eq!(e.to_string(), "Font is missing.");
        }
    }
}
