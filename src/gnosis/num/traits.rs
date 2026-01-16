use crate::gnosis::sys::fmt::Debug;
use crate::gnosis::serialize::{Serialize, DeserializeOwned};

pub trait ComputeBackend {
    const LANE_WIDTH: usize;
}

pub trait Numeric: 
    Copy + Clone + Debug + PartialEq + PartialOrd + Send + Sync + 
    Serialize + DeserializeOwned + 'static 
{
    
    fn to_f64_lossy(&self) -> f64;
}
