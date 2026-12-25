//! This is a test crate to check `tighterror.kdl`
//! with minimal configuration.

#![deny(warnings)]

/// Crate errors.
pub mod errors {
    // the crate depends on tighterror under another name
    use renamed_tighterror as tighterror;

    tighterror::include_errors!(errors);
}
