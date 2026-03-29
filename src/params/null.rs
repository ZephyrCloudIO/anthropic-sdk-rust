use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::opt::Opt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Null;

pub type NullMap<V> = BTreeMap<String, Opt<V>>;
pub type NullSlice<T> = Vec<Opt<T>>;

pub const fn null() -> Null {
    Null
}
