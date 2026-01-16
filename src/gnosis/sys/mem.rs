

#[cfg(unix)]
use libc::{c_void, madvise, MADV_HUGEPAGE};

pub trait HugePageable {
    
    
    fn mark_huge(&mut self);
}

impl<T> HugePageable for Vec<T> {
    #[cfg(target_os = "linux")]
    fn mark_huge(&mut self) {
        if self.capacity() == 0 { return; }

        let ptr = self.as_mut_ptr() as *mut c_void;
        
        let len = self.capacity() * std::mem::size_of::<T>();

        unsafe {
            
            
            madvise(ptr, len, MADV_HUGEPAGE);
        }
    }

    #[cfg(not(target_os = "linux"))]
    fn mark_huge(&mut self) {
        
        
    }
}
