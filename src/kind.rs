use crate::Category;
use core::{
    fmt::{Debug, Display},
    hash::Hash,
};

/// The trait of error kinds.
///
/// It is meant to be implemented by generated code. A module that
/// [wraps](crate#wrapped-errors) the error kinds of another crate relies on
/// their [`value`](Self::value): it is never 0, it fits in
/// [`BITS`](Self::BITS) bits, and [`from_value`](Self::from_value) turns it
/// back into the same error kind.
pub trait Kind: Copy + Clone + Eq + PartialEq + Ord + PartialOrd + Debug + Display + Hash {
    /// The total number of bits required for the error kind.
    ///
    /// This includes both category bits and variant bits.
    const BITS: usize;

    /// The underlying Rust type of the error kind.
    ///
    /// A concrete builtin type, e.g., `u8`.
    type R;

    /// The error category concrete type.
    type Category: Category<R = Self::R>;

    /// Returns the error category.
    fn category(&self) -> Self::Category;

    /// Returns the error kind name.
    fn name(&self) -> &'static str;

    /// Returns the error kind numerical value as the underlying Rust type.
    ///
    /// The value is never 0.
    ///
    /// This function allows embedding one instantiation of `tighterror::Error`
    /// as a single category within another instantiation of the trait.
    ///
    /// Persisting the raw values, and/or using them between different invocations
    /// of a program (possibly compiled with another version of error's origin crate)
    /// may lead to bugs because the mapping between an error kind and its
    /// underlying raw value may change, unless the origin module keeps it
    /// (see [Layout](crate#layout)).
    fn value(&self) -> Self::R;

    /// Creates an error kind from a value of the underlying Rust type.
    ///
    /// The function returns `None` if `value` doesn't denote a valid error
    /// kind **in its current definition**.
    ///
    /// This function allows embedding one instantiation of `tighterror::Error`
    /// as a single category within another instantiation of the trait.
    ///
    /// Persisting the raw values, and/or using them between different invocations
    /// of a program (possibly compiled with another version of error's origin crate)
    /// may lead to bugs because the mapping between an error kind and its
    /// underlying raw value may change, unless the origin module keeps it
    /// (see [Layout](crate#layout)).
    fn from_value(value: Self::R) -> Option<Self>;
}
