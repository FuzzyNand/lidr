use sha2::{Sha256, Digest};

use crate::gnosis::sys::fs::File;
use crate::gnosis::sys::io::{BufReader, Read};
use crate::gnosis::errors::{IntoDiagnostic, Result};
use crate::gnosis::sys::path::Path;
use crate::gnosis::hash::traits::{HasherAlgo, HashDigest};
use crate::gnosis::hash::traits::HashEngine;


pub struct Blake3Engine;

impl HasherAlgo for Blake3Engine {
    fn hash_bytes(&self, data: &[u8]) -> HashDigest {
        let hash = blake3::hash(data);
        
        HashDigest::new(*hash.as_bytes())
    }

    fn hash_file(&self, path: &Path) -> Result<HashDigest> {
        let hash = blake3::Hasher::new()
            .update_mmap(path)
            .map_err(|e| miette::miette!("Mmap failed: {}", e))?
            .finalize();
        
        
        Ok(HashDigest::new(*hash.as_bytes()))
    }

    fn name(&self) -> &'static str { "BLAKE3" }
}


pub struct Sha256Engine;

impl HasherAlgo for Sha256Engine {
    fn hash_bytes(&self, data: &[u8]) -> HashDigest {
        let mut hasher = Sha256::new();
        hasher.update(data);
        
        HashDigest::new(hasher.finalize().into())
    }

    fn hash_file(&self, path: &Path) -> Result<HashDigest> {
        let f = File::open(path).into_diagnostic()?;
        let mut reader = BufReader::new(f);
        let mut hasher = Sha256::new();
        let mut buffer = [0; 8192];

        loop {
            let count = reader.read(&mut buffer).into_diagnostic()?;
            if count == 0 { break; }
            hasher.update(&buffer[..count]);
        }

        
        Ok(HashDigest::new(hasher.finalize().into()))
    }

    fn name(&self) -> &'static str { "SHA256" }
}

#[derive(Clone)]
pub struct Blake3Stream(blake3::Hasher);

impl Default for Blake3Stream {
    fn default() -> Self {
        Self(blake3::Hasher::new())
    }
}

impl HashEngine for Blake3Stream {
    #[inline(always)]
    fn update(&mut self, data: &[u8]) {
        self.0.update(data);
    }

    #[inline(always)]
    fn finalize_reset(&mut self) -> HashDigest {
        
        let res = self.0.finalize();
        
        self.0.reset();
        HashDigest::new(*res.as_bytes())
    }

    fn reset(&mut self) { self.0.reset(); }
    
    fn name() -> &'static str { "BLAKE3" }
}

impl std::hash::Hasher for Blake3Stream {
    #[inline(always)]
    fn finish(&self) -> u64 {
        
        
        let output = self.0.finalize();
        let bytes = output.as_bytes();
        
        
        let mut buf = [0u8; 8];
        buf.copy_from_slice(&bytes[0..8]);
        u64::from_le_bytes(buf)
    }

    #[inline(always)]
    fn write(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }
}
