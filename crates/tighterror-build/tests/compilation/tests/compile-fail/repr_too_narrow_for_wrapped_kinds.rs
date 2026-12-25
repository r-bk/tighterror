// Checks that a module with a `repr` fails to compile when the kinds that it
// wraps leave too few bits for its categories. It simulates a module of
// `repr u8` that wraps 7-bit kinds and has three categories, which need two
// bits more.

// Include the generated code of the module.
pub mod narrow_repr {
    include!("../../../golden/compilation/narrow_repr.rs");
}

fn main() {}
