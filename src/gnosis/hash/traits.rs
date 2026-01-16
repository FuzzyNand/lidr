use std::path::Path;
use serde::{Serialize, Deserialize};



#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct HashDigest(pub [u8; 32]);

impl HashDigest {
    pub fn new(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
    
    pub fn from_slice(slice: &[u8]) -> Self {
        let mut arr = [0u8; 32];
        let len = slice.len().min(32);
        arr[..len].copy_from_slice(&slice[..len]);
        Self(arr)
    }
    
    pub fn empty() -> Self {
        Self([0u8; 32])
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn to_hex(&self) -> String {
        hex::encode(&self.0)
    }

    pub fn from_hex(s: &str) -> Result<Self, hex::FromHexError> {
        let mut bytes = [0u8; 32];
        hex::decode_to_slice(s, &mut bytes)?;
        Ok(Self(bytes))
    }
}

pub trait HasherAlgo: Send + Sync {
    fn hash_bytes(&self, data: &[u8]) -> HashDigest;
    
    
    fn hash_file(&self, path: &Path) -> miette::Result<HashDigest>; 
    
    fn name(&self) -> &'static str;
}

pub trait HashEngine: Default + Clone + Send + Sync {
    fn update(&mut self, data: &[u8]);
    fn finalize_reset(&mut self) -> HashDigest;
    fn reset(&mut self);
    
    
    fn name() -> &'static str;
}
