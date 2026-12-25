//! This is a test crate to check `tighterror.kdl`
//! with categories and errors that are named after every letter.

#![deny(warnings)]

/// Errors with flat kinds.
pub mod flat {
    tighterror::include_errors!(flat);
}

/// Errors with a module of kinds per category.
pub mod nested {
    tighterror::include_errors!(nested);
}

#[cfg(test)]
mod tests {
    use super::*;

    // Checks that a category and an error may have the names that the
    // generated code used for its own items before: `A`, `C` and `EK`. The
    // specification has the other letters too, so that a new one-letter name
    // in the generated code fails the build of this crate.
    #[test]
    fn test_names() {
        // flat kinds
        assert_eq!(flat::kind::A.name(), "A");
        assert_eq!(flat::kind::A.category(), flat::category::A);
        assert_eq!(flat::kind::C.category().name(), "C");
        assert_eq!(flat::kind::EK.name(), "EK");

        // a module of kinds per category
        assert_eq!(nested::kind::a::A.name(), "A");
        assert_eq!(nested::kind::a::A.category(), nested::category::A);
        assert_eq!(nested::kind::c::C.category().name(), "C");
        assert_eq!(nested::kind::ek::EK.name(), "EK");
    }
}
