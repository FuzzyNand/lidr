pub mod floats;
pub mod ints;
pub mod traits;
pub mod lut;

pub use ints::IntVal;

pub use floats::{FloatVal, F8, F128, Fsize, F8Kind};

pub use half::f16;

use crate::gnosis::num::traits::ComputeBackend;

#[derive(Debug, Clone, PartialEq)]
pub enum ParsedNumber {
    Int(IntVal),
    Float(FloatVal),
}

pub struct ScalarBackend;
impl ComputeBackend for ScalarBackend { const LANE_WIDTH: usize = 1; }




