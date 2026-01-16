use memmap2::{Mmap, MmapOptions};
use std::fs::File;
 
use crate::gnosis::prelude::*;

pub struct FastLoader;

impl FastLoader {
    
    pub fn load(path: &std::path::Path) -> Result<Mmap> {
        let file = File::open(path).into_diagnostic()?;
        let meta = file.metadata().into_diagnostic()?;
        let len = meta.len();

        if len == 0 {
            bail!("File is empty");
        }

        unsafe {
            
            
            
            
            let mmap = MmapOptions::new()
                
                .map(&file)
                .into_diagnostic()?;

            
            #[cfg(unix)]
            {
                let ptr = mmap.as_ptr() as *mut libc::c_void;
                let size = mmap.len();

                
                libc::madvise(ptr, size, libc::MADV_SEQUENTIAL);
                
                
                libc::madvise(ptr, size, libc::MADV_WILLNEED);

                
                if size > 2 * 1024 * 1024 {
                    libc::madvise(ptr, size, libc::MADV_HUGEPAGE);
                }
            }

            Ok(mmap)
        }
    }
}
