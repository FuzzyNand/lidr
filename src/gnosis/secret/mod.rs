use crate::gnosis::serialize::{Deserialize, Serialize};

use crate::gnosis::zeroize::{Zeroize, ZeroizeOnDrop};

pub const SECRET_WRITE: &str = "***SECRET***";

#[derive(Clone, PartialEq, Zeroize, ZeroizeOnDrop, Serialize, Deserialize)]
pub struct SecretVal(String);

impl std::fmt::Debug for SecretVal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", SECRET_WRITE) 
    }
}

impl SecretVal {
    pub fn new(s: String) -> Self { Self(s) }
    
    pub fn expose(&self) -> &str { &self.0 }
}
