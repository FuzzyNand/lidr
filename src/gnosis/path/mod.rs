use crate::gnosis::prelude::*;
use std::path::{Path, PathBuf};
use std::fmt;

#[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)] 
pub struct FsPath(PathBuf);

impl FsPath {
    pub fn new(s: &str) -> Self {
        Self(PathBuf::from(s))
    }

    pub fn as_path(&self) -> &Path {
        self.0.as_path()
    }

    
    pub fn absolute(&self) -> Result<Self> {
        let abs = std::fs::canonicalize(&self.0).into_diagnostic()?;
        Ok(Self(abs))
    }

    
    pub fn exists(&self) -> bool {
        self.0.exists()
    }
}

impl fmt::Debug for FsPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        
        write!(f, "p{:?}", self.0)
    }
}

impl fmt::Display for FsPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.display())
    }
}
