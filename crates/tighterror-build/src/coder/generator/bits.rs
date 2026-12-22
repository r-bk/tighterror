use crate::{
    errors::{TbError, kind::*},
    spec::{ModuleSpec, ReprType, Spec},
};

#[derive(Debug)]
pub struct Bits {
    /// number of category bits
    pub category: usize,
    /// lower bound of the number of variant bits
    pub variant_lower_bound: usize,
    /// the representation type (calculated or forced), or the narrowest one
    /// for the module's own kinds when it wraps the kinds of another crate
    pub repr_type: ReprType,
}

impl Bits {
    pub fn calculate(_spec: &Spec, module: &ModuleSpec) -> Result<Self, TbError> {
        let n_category_bits = calc_n_category_bits(module)?;
        let n_variant_bits_lower_bound = calc_n_variant_bits_lower_bound(module)?;
        assert!(n_variant_bits_lower_bound > 0);

        let n_kind_bits_lower_bound = n_category_bits + n_variant_bits_lower_bound;
        let repr_type = match module.repr {
            Some(r) if n_kind_bits_lower_bound <= r.bits() => r,
            Some(r) => {
                log::error!(
                    "module `{}`: `repr {}` holds {} bits, but its error kinds need at least {n_kind_bits_lower_bound}",
                    module.name(),
                    r.name(),
                    r.bits()
                );
                return REPR_TOO_NARROW.into();
            }
            None => ReprType::from_n_bits(n_kind_bits_lower_bound).inspect_err(|_| {
                let ltn = ReprType::largest_type_name();
                log::error!(
                    "module `{}`: `{ltn}` is the widest underlying type, but its error kinds need at least {n_kind_bits_lower_bound} bits",
                    module.name()
                );
            })?,
        };

        assert!(n_category_bits < repr_type.bits());
        assert!(n_variant_bits_lower_bound <= repr_type.bits());
        assert!(n_kind_bits_lower_bound <= repr_type.bits());

        Ok(Bits {
            category: n_category_bits,
            variant_lower_bound: n_variant_bits_lower_bound,
            repr_type,
        })
    }
}

fn calc_n_category_bits(module: &ModuleSpec) -> Result<usize, TbError> {
    if module.categories.is_empty() {
        log::error!("at least one category must be defined");
        return CATEGORY_REQUIRED.into();
    }
    match module.category_max() {
        0 => Ok(0),
        n => calc_n_bits(n + 1, "category numbers"),
    }
}

fn calc_n_variant_bits_lower_bound(module: &ModuleSpec) -> Result<usize, TbError> {
    let n = match module.error_number_max_lower_bound() {
        Some(n) => n,
        None => {
            log::error!("at least one category must be defined");
            return CATEGORY_REQUIRED.into();
        }
    };

    let needed = match n {
        0 => {
            log::error!("at least one error must be defined");
            return ERROR_REQUIRED.into();
        }
        n => calc_n_bits(n + 1, "variant numbers")?,
    };

    match module.variant_bits {
        Some(set) if needed <= set => Ok(set),
        Some(set) => {
            log::error!(
                "module `{}`: `variant-bits {set}` holds fewer bits than its largest error number {n} needs ({needed})",
                module.name()
            );
            VARIANT_BITS_TOO_NARROW.into()
        }
        None => Ok(needed),
    }
}

fn calc_n_bits(n: usize, name: &str) -> Result<usize, TbError> {
    if let Some(po2) = n.checked_next_power_of_two() {
        Ok(usize::try_from(po2.trailing_zeros()).unwrap())
    } else {
        log::error!("too many {name}: {n}");
        TOO_MANY_BITS.into()
    }
}
