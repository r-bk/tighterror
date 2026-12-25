//! This is a test crate to check that the generated code names the items of
//! `core` and `std` by their full paths, and takes none of them from the
//! module that includes it.
//!
//! It compiles the code of every test crate in modules without a prelude,
//! where a name without its full path is a build error. The built-in macros
//! and derives stay in scope there, so the crate shadows them.

#![deny(warnings)]

// The names that a module provides: the crate `tighterror`, which a module
// can import under this name, and the types that the specifications use.
mod names {
    pub use ::{test_wrap_render, test_wrap_text, tighterror};
    pub use ::std::string::String;
}

// Derives under the names of other derives. A short name in the generated
// code is then ambiguous, which is a build error.
#[allow(unused_imports)]
#[rustfmt::skip]
mod derives {
    pub use ::core::cmp::{
        Eq as Clone, Eq as Copy, Eq as Debug, Eq as Default, Eq as Hash,
        Eq as Ord, Eq as PartialEq, Eq as PartialOrd,
    };
    pub use ::core::marker::Copy as Eq;
}

// Defines macros that accept no arguments, so that a short name in the
// generated code is a build error.
macro_rules! shadow {
    ($($name:ident)*) => {
        $(
            #[allow(unused_macros)]
            macro_rules! $name {
                () => {};
            }
        )*
    };
}

shadow!(
    assert cfg column compile_error concat env file format_args include
    include_bytes include_str line module_path option_env stringify
);

::core::include!(::core::concat!(::core::env!("OUT_DIR"), "/modules.rs"));
