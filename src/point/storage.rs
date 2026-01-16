use crate::gnosis::prelude::*;
use crate::gnosis::path::FsPath;
use crate::gnosis::secret::SecretVal;
use crate::gnosis::num::{IntVal, FloatVal};
use crate::gnosis::version::SemVer;
use crate::gnosis::hash::HashDigest;
use crate::impl_vec_access;
use crate::point::gets::syntax::{LidrError, StrId, PathId, SecretId, IntId, FloatId, VerId, ErrId, HashId};
use crate::point::gets::data::DataStorage;
use crate::gnosis::sys::fs::File;
use crate::gnosis::bump::{BumpVec, Bump};

use crate::gnosis::mmap::{Mmap, MmapOptions};


#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct RamStorage<'a> {
    
    #[serde(borrow)]
    pub bytes: Vec<&'a [u8]>,
    
    
    pub paths: Vec<FsPath>,
    pub secrets: Vec<SecretVal>,
    pub ints: Vec<IntVal>,
    pub floats: Vec<FloatVal>,
    pub versions: Vec<SemVer>,
    pub hashes: Vec<HashDigest>,
    pub errors: Vec<LidrError>,
}

impl<'a> RamStorage<'a> {
    pub fn new(file_size: usize) -> Self {
        let base_cap = if file_size < 1024 { 128 } else { file_size >> 4 }; 

        Self {
            
            bytes: Vec::with_capacity(base_cap),
            
            
            ints: Vec::with_capacity(base_cap >> 2),
            
            
            floats: Vec::with_capacity(base_cap >> 5),
            hashes: Vec::with_capacity(base_cap >> 5),
            
            
            paths: Vec::with_capacity(base_cap >> 8),
            secrets: Vec::with_capacity(base_cap >> 8),
            versions: Vec::with_capacity(base_cap >> 8),
            errors: Vec::with_capacity(base_cap >> 8),
        }
    }
}



impl<'a> DataStorage<'a> for RamStorage<'a> {
    
    #[inline(always)]
    fn put_bytes(&mut self, bytes: &'a [u8]) -> StrId {
        let idx = self.bytes.len() as u32;
        self.bytes.push(bytes);
        StrId(idx)
    }

    #[inline(always)]
    fn get_bytes(&self, id: StrId) -> Option<&'a [u8]> {
        
        self.bytes.get(id.0 as usize).copied()
    }

    
    impl_vec_access!(put_path, get_path, paths, FsPath, PathId);
    impl_vec_access!(put_secret, get_secret, secrets, SecretVal, SecretId);
    impl_vec_access!(put_int, get_int, ints, IntVal, IntId);
    impl_vec_access!(put_float, get_float, floats, FloatVal, FloatId);
    impl_vec_access!(put_version, get_version, versions, SemVer, VerId);
    impl_vec_access!(put_hash, get_hash, hashes, HashDigest, HashId);
    impl_vec_access!(put_error, get_error, errors, LidrError, ErrId);

    fn clear(&mut self) {
        self.bytes.clear();
        self.paths.clear();
        self.secrets.clear();
        self.ints.clear();
        self.floats.clear();
        self.versions.clear();
        self.hashes.clear();
        self.errors.clear();
    }
}



#[derive(Debug, Default, Serialize, Deserialize)]
pub struct MmapStorage<'a> {
    
    #[serde(skip)]
    pub bytes: Vec<&'a [u8]>,
    
    
    pub paths: Vec<FsPath>,
    pub secrets: Vec<SecretVal>,
    pub ints: Vec<IntVal>,
    pub floats: Vec<FloatVal>,
    pub versions: Vec<SemVer>,
    pub hashes: Vec<HashDigest>,
    pub errors: Vec<LidrError>,
}

impl<'a> MmapStorage<'a> {
    
    pub fn new_prealloc(size: usize) -> Self {
        
        let cap = if size < 1024 { 128 } else { size >> 4 };
        
        Self {
            bytes: Vec::with_capacity(cap),
            
            ints: Vec::with_capacity(cap >> 3),
            floats: Vec::with_capacity(cap >> 5),
            hashes: Vec::with_capacity(cap >> 5),
            paths: Vec::with_capacity(cap >> 6),
            secrets: Vec::with_capacity(cap >> 6),
            versions: Vec::with_capacity(cap >> 6),
            errors: Vec::with_capacity(cap >> 6),
        }
    }
}




pub struct MmapLoader {
    mmap: Mmap,
}

impl MmapLoader {
    
    pub fn load_aggressive(path: &std::path::Path) -> Result<Self> {
        let file = File::open(path).into_diagnostic()?;
        let meta = file.metadata().into_diagnostic()?;
        let len = meta.len();

        if len == 0 {
            bail!("File is empty");
        }

        unsafe {
            
            let mmap = MmapOptions::new()
                .populate() 
                .map(&file)
                .into_diagnostic()?;

            
            #[cfg(unix)]
            {
                let ptr = mmap.as_ptr() as *mut libc::c_void;
                let size = mmap.len();

                
                libc::madvise(ptr, size, libc::MADV_SEQUENTIAL);
                
                
                libc::madvise(ptr, size, libc::MADV_WILLNEED);

                
                
                
                libc::madvise(ptr, size, libc::MADV_HUGEPAGE);

                
                
                
                if libc::mlock(ptr, size) != 0 {
                    
                }
            }

            Ok(Self { mmap })
        }
    }

    
    
    pub fn get_slice<'a>(&'a self) -> &'a [u8] {
        &self.mmap[..]
    }
    
    pub fn len(&self) -> usize {
        self.mmap.len()
    }
}


impl<'a> DataStorage<'a> for MmapStorage<'a> {
    
    
    
    #[inline(always)]
    fn put_bytes(&mut self, bytes: &'a [u8]) -> StrId {
        let idx = self.bytes.len() as u32;
        self.bytes.push(bytes);
        StrId(idx)
    }

    #[inline(always)]
    fn get_bytes(&self, id: StrId) -> Option<&'a [u8]> {
        
        
        self.bytes.get(id.0 as usize).copied()
    }

    
    impl_vec_access!(put_path, get_path, paths, FsPath, PathId);
    impl_vec_access!(put_secret, get_secret, secrets, SecretVal, SecretId);
    impl_vec_access!(put_int, get_int, ints, IntVal, IntId);
    impl_vec_access!(put_float, get_float, floats, FloatVal, FloatId);
    impl_vec_access!(put_version, get_version, versions, SemVer, VerId);
    impl_vec_access!(put_hash, get_hash, hashes, HashDigest, HashId);
    impl_vec_access!(put_error, get_error, errors, LidrError, ErrId);

    fn clear(&mut self) {
        self.bytes.clear();
        self.paths.clear();
        self.secrets.clear();
        self.ints.clear();
        self.floats.clear();
        self.versions.clear();
        self.hashes.clear();
        self.errors.clear();
    }
}


#[derive(Debug)]
pub struct BumpStorage<'bump> {
    pub bytes: BumpVec<'bump, &'bump [u8]>,
    pub paths: BumpVec<'bump, FsPath>,
    pub secrets: BumpVec<'bump, SecretVal>,
    pub ints: BumpVec<'bump, IntVal>,
    pub floats: BumpVec<'bump, FloatVal>,
    pub versions: BumpVec<'bump, SemVer>,
    pub hashes: BumpVec<'bump, HashDigest>,
    pub errors: BumpVec<'bump, LidrError>,
}

impl<'bump> BumpStorage<'bump> {
    
    pub fn new_in(bump: &'bump Bump, capacity: usize) -> Self {
        Self {
            bytes: BumpVec::with_capacity_in(capacity, bump),
            ints: BumpVec::with_capacity_in(capacity / 4, bump),
            floats: BumpVec::with_capacity_in(capacity / 16, bump),
            hashes: BumpVec::with_capacity_in(capacity / 8, bump),
            paths: BumpVec::with_capacity_in(capacity / 32, bump),
            secrets: BumpVec::with_capacity_in(capacity / 32, bump),
            versions: BumpVec::with_capacity_in(capacity / 32, bump),
            errors: BumpVec::with_capacity_in(capacity / 16, bump),
        }
    }
}

impl<'bump> DataStorage<'bump> for BumpStorage<'bump> {
    #[inline(always)]
    fn put_bytes(&mut self, bytes: &'bump [u8]) -> StrId {
        let idx = self.bytes.len() as u32;
        self.bytes.push(bytes);
        StrId(idx)
    }

    #[inline(always)]
    fn get_bytes(&self, id: StrId) -> Option<&'bump [u8]> {
        self.bytes.get(id.0 as usize).copied()
    }

    
    impl_vec_access!(put_path, get_path, paths, FsPath, PathId);
    impl_vec_access!(put_secret, get_secret, secrets, SecretVal, SecretId);
    impl_vec_access!(put_int, get_int, ints, IntVal, IntId);
    impl_vec_access!(put_float, get_float, floats, FloatVal, FloatId);
    impl_vec_access!(put_version, get_version, versions, SemVer, VerId);
    impl_vec_access!(put_hash, get_hash, hashes, HashDigest, HashId);
    impl_vec_access!(put_error, get_error, errors, LidrError, ErrId);

    fn clear(&mut self) {
        self.bytes.clear();
        self.paths.clear();
        self.secrets.clear();
        self.ints.clear();
        self.floats.clear();
        self.versions.clear();
        self.hashes.clear();
        self.errors.clear();
    }
}
