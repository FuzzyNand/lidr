use crate::gnosis::gets::ValId;
use crate::gnosis::prelude::*;
use crate::gnosis::path::FsPath;
use crate::gnosis::secret::SecretVal;
use crate::gnosis::num::{IntVal, FloatVal};
use crate::gnosis::version::SemVer;
use crate::gnosis::hash::HashDigest;
use crate::point::gets::syntax::LidrError;
use crate::point::gets::syntax::{StrId, PathId, SecretId, IntId, FloatId, VerId, ErrId, HashId, Range, RsvId};



pub trait DataStorage<'a>: Sized {
    
    fn put_bytes(&mut self, bytes: &'a [u8]) -> StrId;
    fn get_bytes(&self, id: StrId) -> Option<&'a [u8]>;

    
    fn put_path(&mut self, v: FsPath) -> PathId;
    fn get_path(&self, id: PathId) -> Option<&FsPath>;

    fn put_secret(&mut self, v: SecretVal) -> SecretId;
    fn get_secret(&self, id: SecretId) -> Option<&SecretVal>;

    fn put_int(&mut self, v: IntVal) -> IntId;
    fn get_int(&self, id: IntId) -> Option<&IntVal>;

    fn put_float(&mut self, v: FloatVal) -> FloatId;
    fn get_float(&self, id: FloatId) -> Option<&FloatVal>;

    fn put_version(&mut self, v: SemVer) -> VerId;
    fn get_version(&self, id: VerId) -> Option<&SemVer>;

    fn put_hash(&mut self, v: HashDigest) -> HashId;
    fn get_hash(&self, id: HashId) -> Option<&HashDigest>; 

    fn put_error(&mut self, v: LidrError) -> ErrId;
    fn get_error(&self, id: ErrId) -> Option<&LidrError>;
    
    
    fn clear(&mut self);
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ExportData {
    pub id: RsvId,
    pub name: StrId,
    pub format: StrId,
    pub output: StrId,
    pub source: StrId,
    pub hash: HashId,
    pub span: Range,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct PassportData {
    pub id: RsvId,
    pub name: StrId,
    pub author: StrId,
    pub description: StrId,
    pub version_lidr: VerId,
    pub version_compiler: VerId,
    pub body_hash: HashId,
    pub aliases: Vec<StrId>, 
    pub hash: HashId,
    pub span: Range,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct EngineData {
    pub id: RsvId,
    
    
    pub constraint: StrId, 
    
    
    
    pub plugins: ValId,    
    pub listen: ValId,
    pub performance: ValId,
    pub logging: ValId,

    pub hash: HashId,
    pub span: Range,
}
