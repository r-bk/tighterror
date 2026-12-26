// Checks that the compiler reports every use of a deprecated error or
// category, with the note of its setting. It simulates a crate that denies
// uses of deprecated items and still uses the errors of a dependency that
// has deprecated them.

#![deny(deprecated)]

// Include the generated code of the module.
pub mod errors {
    include!("../../../golden/deprecated/errors.rs");
}

use errors::{category, kind, ErrorKind, NetError, ParserError};

// An error with a note, one with a version too, and one of a deprecated
// category.
fn kinds(k: ErrorKind) -> bool {
    matches!(k, kind::BAD_TOKEN | kind::QUEUE_FULL | kind::NO_ROUTE)
}

// An error of a deprecated category with a note of its own.
fn own_note() -> ErrorKind {
    kind::SLOW_HOST
}

// The constant of a deprecated category.
fn category_constant(k: ErrorKind) -> bool {
    k.category() == category::NET
}

// The variant of a deprecated error, and the type of a deprecated category.
fn category_types(e: ParserError, _: NetError) -> bool {
    matches!(e, ParserError::QueueFull)
}

// No report for the errors that aren't deprecated.
fn not_deprecated(k: ErrorKind, e: ParserError) -> bool {
    matches!(k, kind::INVALID_TOKEN | kind::TIMEOUT) || matches!(e, ParserError::InvalidToken)
}

fn main() {}
