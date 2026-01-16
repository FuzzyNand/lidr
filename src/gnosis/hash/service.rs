use blake3::Hasher;
use crate::gnosis::branchless::service::bool_to_u8;
use crate::gnosis::hash::traits::HasherAlgo;
use crate::gnosis::hash::algos::{Blake3Engine, Sha256Engine};

pub enum HashType {
    Blake3,
    Sha256,
}

pub struct HashFactory;

impl HashFactory {
    pub fn get(t: HashType) -> Box<dyn HasherAlgo> {
        match t {
            HashType::Blake3 => Box::new(Blake3Engine),
            HashType::Sha256 => Box::new(Sha256Engine),
        }
    }
    
    pub fn default() -> Box<dyn HasherAlgo> {
        Box::new(Blake3Engine)
    }
}

pub trait HashFeed {
    fn feed(&self, hasher: &mut Hasher);
}

impl HashFeed for u64 {
    #[inline(always)]
    fn feed(&self, hasher: &mut Hasher) {
        hasher.update(&self.to_le_bytes());
    }
}

impl HashFeed for str {
    #[inline(always)]
    fn feed(&self, hasher: &mut Hasher) {
        hasher.update(self.as_bytes());
    }
}

#[inline(always)]
pub fn feed_tagged_val(hasher: &mut Hasher, tag: u8, val: u64) {
    let mut buf = [0u8; 9];
    buf[0] = tag;
    buf[1..9].copy_from_slice(&val.to_le_bytes());
    hasher.update(&buf);
}

#[inline(always)]
pub fn feed_bool(hasher: &mut Hasher, val: bool) {
    let byte = bool_to_u8(val);
    hasher.update(&[byte]);
}
