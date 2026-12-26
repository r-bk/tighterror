use crate::coder::idents;
use std::path::PathBuf;

mod error;
pub use error::*;

mod category;
pub use category::*;

pub mod definitions;

mod deprecated;
pub use deprecated::*;

mod io_error;
pub use io_error::*;

mod main;
pub use main::*;

mod module;
pub use module::*;

mod repr_type;
pub use repr_type::*;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Spec {
    /// The specification file path
    pub path: PathBuf,
    /// The main spec
    pub main: MainSpec,
    /// A list of tighterror module specs
    pub modules: Vec<ModuleSpec>,
}
