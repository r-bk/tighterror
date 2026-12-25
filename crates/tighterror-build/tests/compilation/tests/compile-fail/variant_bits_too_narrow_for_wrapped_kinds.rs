// Checks that a module with `variant-bits` fails to compile when the kinds
// that it wraps need more bits. It simulates a module of `variant-bits 6`
// that wraps 7-bit kinds.

// Include the generated code of the module.
pub mod narrow_variant_bits {
    include!("../../../golden/compilation/narrow_variant_bits.rs");
}

fn main() {}
