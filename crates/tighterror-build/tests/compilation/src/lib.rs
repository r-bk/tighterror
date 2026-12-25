#![deny(warnings)]

pub mod errors {
    tighterror::include_errors!(errors);
}

pub mod wide {
    tighterror::include_errors!(wide);
}
