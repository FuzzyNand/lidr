use crate::gnosis::bump::Bump;
use crate::gnosis::num::FloatVal;
use crate::gnosis::num::IntVal;
use crate::gnosis::path::FsPath;
use crate::gnosis::prelude::*;
use crate::gnosis::hash::DefaultHasher;
use crate::gnosis::secret::SecretVal;
use crate::gnosis::version::SemVer;
use crate::gnosis::hash::HashDigest;
use crate::gnosis::sys::any::Any;

use crate::point::gets::syntax::*;
use crate::point::gets::data::*;

use crate::point::parser::FastParser;

pub trait ResolveContext {
    fn resolve_str(&self, id: StrId) -> Option<&[u8]>;
    fn resolve_ver(&self, id: VerId) -> Option<&SemVer>;
    fn resolve_hash(&self, id: HashId) -> Option<&HashDigest>;
    fn resolve_path(&self, id: PathId) -> Option<&FsPath>;
    fn resolve_secret(&self, id: SecretId) -> Option<&SecretVal>;
    fn resolve_int(&self, id: IntId) -> Option<&IntVal>;
    fn resolve_float(&self, id: FloatId) -> Option<&FloatVal>;
}



pub trait ReservedBlock: Send + Sync + std::fmt::Debug + Any {
    
    fn keyword(&self) -> &'static str;

    
    fn hash_bytes(&self, ctx: &dyn ResolveContext, hasher: &mut DefaultHasher);
    
    
    fn as_any(&self) -> &dyn Any;
}

#[derive(Debug, Serialize)] 
pub enum BlockContainer {
    Passport(PassportData),
    Export(ExportData),
    Engine(EngineData),
    
    
    #[serde(skip)] 
    Custom(Box<dyn ReservedBlock>), 
}

impl BlockContainer {
    pub fn keyword(&self) -> &'static str {
        match self {
            Self::Passport(_) => "passport",
            Self::Export(_) => "export",
            Self::Engine(_) => "engine",
            Self::Custom(b) => b.keyword(),
        }
    }
    pub fn hash_bytes(&self, ctx: &dyn ResolveContext, hasher: &mut DefaultHasher) {
        match self {
            Self::Passport(d) => d.compute_hash(ctx, hasher), 
            Self::Export(d) => d.compute_hash(ctx, hasher),
            Self::Engine(d) => d.compute_hash(ctx, hasher),
            Self::Custom(b) => b.hash_bytes(ctx, hasher),
        }
    }
}


pub trait ReservedBlockFactory: Send + Sync {
    
    fn keyword(&self) -> &'static str;
    
    
    
    fn parse<'a, 'bump, 'r, A, D, S, const STREAM: bool>(
        &self,
        p: &mut FastParser<'a, 'bump, 'r, A, D, S, STREAM>,
        bump: &'bump Bump,
    ) -> Result<BlockContainer>

    where
        A: crate::gnosis::scan::types::ScannerAlgo,
        D: crate::point::manager::MutationDriver<'a, S>,
        S: DataStorage<'a>;
}
