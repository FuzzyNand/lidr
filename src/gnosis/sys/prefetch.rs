#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{_mm_prefetch, _MM_HINT_T0};

#[cfg(target_arch = "aarch64")]
use core::arch::aarch64::{_prefetch, _PREFETCH_READ, _PREFETCH_LOCAL};




#[inline(always)]
pub unsafe fn prefetch_read<T>(ptr: *const T) { unsafe {
    #[cfg(target_arch = "x86_64")]
    {
        
        _mm_prefetch(ptr as *const i8, _MM_HINT_T0);
    }

    #[cfg(target_arch = "aarch64")]
    {
        
        
        
        
    }
}}
