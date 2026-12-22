use super::bits::Bits;
use crate::{
    errors::kind::{REPR_TOO_NARROW, TOO_MANY_BITS, VARIANT_BITS_TOO_NARROW},
    spec::{CategorySpec, ErrorSpec, ModuleSpec, ReprType, Spec, WrappedSpec},
};

// A module with a category per entry of `sizes`, each with that many errors,
// and with the given `repr`.
fn module(sizes: &[usize], repr: Option<ReprType>) -> ModuleSpec {
    let categories = sizes
        .iter()
        .enumerate()
        .map(|(c, &n)| CategorySpec {
            name: format!("C{c}"),
            errors: (0..n)
                .map(|i| ErrorSpec {
                    name: format!("C{c}_E{i}"),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        })
        .collect();
    ModuleSpec {
        name: "errors".into(),
        repr,
        categories,
        ..Default::default()
    }
}

// A module of `n` categories that all wrap the errors of other crates.
fn wrapping_module(n: usize, repr: Option<ReprType>) -> ModuleSpec {
    let mut m = module(&vec![0; n], repr);
    for c in &mut m.categories {
        c.wrapped = Some(WrappedSpec {
            error_type: format!("{}Error", c.name),
            kind_type: format!("{}Kind", c.name),
        });
    }
    m
}

fn bits(sizes: &[usize], repr: Option<ReprType>) -> Bits {
    Bits::calculate(&Spec::default(), &module(sizes, repr)).expect("bits are calculated")
}

fn repr_type(sizes: &[usize], repr: Option<ReprType>) -> ReprType {
    bits(sizes, repr).repr_type
}

// Checks the number of variant bits on both sides of every edge up to the
// one between a u16 and a u32. It simulates a single category of 2^k - 1
// errors, which fill k bits together with the unused variant 0, and one of
// 2^k errors.
#[test]
fn test_variant_bits() {
    for k in 1..=16 {
        // the errors and the unused variant 0 fill k bits
        assert_eq!(bits(&[(1 << k) - 1], None).variant_lower_bound, k);

        // one error more needs one bit more
        assert_eq!(bits(&[1 << k], None).variant_lower_bound, k + 1);
    }
}

// Checks the underlying type of a module: without `repr` the smallest type
// that holds the kinds, with `repr` the set type whenever the kinds fit.
#[test]
fn test_repr_type() {
    // 255 kinds fit a u8, and 256 need a u16 because the value 0 is not used
    assert_eq!(repr_type(&[255], None), ReprType::U8);
    assert_eq!(repr_type(&[256], None), ReprType::U16);

    // 65535 kinds fit a u16, and 65536 need a u32
    assert_eq!(repr_type(&[65535], None), ReprType::U16);
    assert_eq!(repr_type(&[65536], None), ReprType::U32);

    // a set type wider than the kinds need is kept
    assert_eq!(repr_type(&[2], Some(ReprType::U64)), ReprType::U64);

    // a set type whose every bit the kinds need is kept
    assert_eq!(repr_type(&[255], Some(ReprType::U8)), ReprType::U8);
}

// Checks that every category takes one variant more, for the unused
// variant 0. It simulates modules whose first or last category is the
// largest one.
#[test]
fn test_full_category() {
    // a full first category needs one variant bit more
    assert_eq!(repr_type(&[128, 1], None), ReprType::U16);

    // a full last category needs one variant bit more
    assert_eq!(repr_type(&[1, 128], None), ReprType::U16);

    // categories one short of full keep the variant bits
    assert_eq!(repr_type(&[127, 127], None), ReprType::U8);
}

// Checks that a `repr` with too few bits for the kinds fails the
// generation. It simulates a module that outgrew its `repr u8`.
#[test]
fn test_repr_too_narrow() {
    let module = module(&[256], Some(ReprType::U8));
    let err = Bits::calculate(&Spec::default(), &module).unwrap_err();
    assert_eq!(err.kind(), REPR_TOO_NARROW);
}

// Checks that a module that only wraps the errors of other crates counts one
// variant bit, the fewest that a wrapped kind takes. It simulates a module of
// two such categories, and one of 129, whose category bits alone fill a u8.
#[test]
fn test_wrapping_module() {
    let spec = Spec::default();

    // two categories take one bit, next to the variant bit
    let bits = Bits::calculate(&spec, &wrapping_module(2, None)).expect("bits are calculated");
    assert_eq!(bits.category, 1);
    assert_eq!(bits.variant_lower_bound, 1);
    assert_eq!(bits.repr_type, ReprType::U8);

    // 129 categories take 8 bits, so the variant bit needs a u16
    let bits = Bits::calculate(&spec, &wrapping_module(129, None)).expect("bits are calculated");
    assert_eq!(bits.category, 8);
    assert_eq!(bits.variant_lower_bound, 1);
    assert_eq!(bits.repr_type, ReprType::U16);

    // a set u8 has no bit left for the variants
    let err = Bits::calculate(&spec, &wrapping_module(129, Some(ReprType::U8))).unwrap_err();
    assert_eq!(err.kind(), REPR_TOO_NARROW);
}

// Checks that the bits follow the largest numbers, not the counts. It
// simulates a module whose only category is numbered 4 and whose only error
// is numbered 8, a module that only wraps, from a category numbered 200 on,
// and a module whose only category is numbered 0.
#[test]
fn test_bits_of_numbers() {
    let mut m = module(&[1], None);
    m.categories[0].number = Some(4);
    m.categories[0].errors[0].number = Some(8);
    let bits = Bits::calculate(&Spec::default(), &m).expect("bits are calculated");

    // the largest numbers, not the counts, give the bits
    assert_eq!(bits.category, 3);
    assert_eq!(bits.variant_lower_bound, 4);
    assert_eq!(bits.repr_type, ReprType::U8);

    // two categories that only wrap, the first numbered 200, need a u16 for
    // the variant bit next to their 8 category bits
    let mut m = wrapping_module(2, None);
    m.categories[0].number = Some(200);
    let bits = Bits::calculate(&Spec::default(), &m).expect("bits are calculated");
    assert_eq!(bits.category, 8);
    assert_eq!(bits.variant_lower_bound, 1);
    assert_eq!(bits.repr_type, ReprType::U16);

    // a category numbered 0 alone takes no category bits
    let mut m = module(&[1], None);
    m.categories[0].errors[0].number = Some(255);
    let bits = Bits::calculate(&Spec::default(), &m).expect("bits are calculated");
    assert_eq!(bits.category, 0);
    assert_eq!(bits.variant_lower_bound, 8);
    assert_eq!(bits.repr_type, ReprType::U8);
}

// Checks `variant-bits`: it gives the variant bits when the largest error
// number fits them, more than that number needs too, and fails the
// generation when it doesn't fit. It simulates two categories of three
// errors, which need two variant bits.
#[test]
fn test_set_variant_bits() {
    let with_bits = |bits| ModuleSpec {
        variant_bits: Some(bits),
        ..module(&[3, 3], None)
    };

    // the set bits win, also above what the errors need
    for set in [2, 5, 63] {
        let bits = Bits::calculate(&Spec::default(), &with_bits(set)).expect("bits are calculated");
        assert_eq!(bits.variant_lower_bound, set);
        assert_eq!(bits.category, 1);
    }

    // fewer bits than the largest number needs fail the generation
    let err = Bits::calculate(&Spec::default(), &with_bits(1)).unwrap_err();
    assert_eq!(err.kind(), VARIANT_BITS_TOO_NARROW);

    // the set bits and the category bits must fit the widest type
    let err = Bits::calculate(&Spec::default(), &with_bits(64)).unwrap_err();
    assert_eq!(err.kind(), TOO_MANY_BITS);
}
