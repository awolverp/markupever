#![allow(unsafe_op_in_unsafe_fn)]
#![allow(stable_features)] // optimize_attribute is stable since 1.102 nightly
#![cfg_attr(feature = "nightly", feature(optimize_attribute))]

pub mod matching;
pub mod treedom;

#[pyo3::pymodule(gil_used = false)]
mod _rustlib {}
