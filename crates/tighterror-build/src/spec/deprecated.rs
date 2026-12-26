#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Deprecated {
    pub note: String,
    pub since: Option<String>,
}
