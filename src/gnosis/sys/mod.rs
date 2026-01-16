pub mod prefetch;
pub mod simd;
pub mod simd_avx512;
pub mod mem;

pub mod fs {
    pub use std::fs::{read, read_to_string, write, File, OpenOptions, read_dir, create_dir_all, metadata};
}
pub mod path { pub use std::path::{Path, PathBuf, Component}; }
pub mod env { pub use std::env::{var, vars, args}; }
pub mod sync { pub use std::sync::{Arc, Mutex, OnceLock, RwLock}; }
pub mod collections { pub use std::collections::{HashMap, HashSet}; }
pub mod fmt { pub use std::fmt::{self, Display, Formatter, Result, Debug}; }

pub mod ptr { pub use std::ptr::read_unaligned; }

pub mod time { pub use std::time::{Instant, Duration}; }

pub mod slice { pub use std::slice::*; }

pub mod arch { pub mod x86_64 { #[cfg(target_arch = "x86_64")] pub use std::arch::x86_64::*;} pub mod aarch64 {#[cfg(target_arch = "aarch64")] use core::arch::aarch64::*; } }

pub mod thread { pub use std::thread::*; }

pub mod marker { pub use std::marker::PhantomData; }

pub mod floating_duration { pub use floating_duration::TimeAsFloat; }

pub mod io { pub use std::io::{BufReader, Read}; }

pub mod any { pub use std::any::Any; }



#[inline(always)]
#[cold]
pub fn cold_path() {} 


#[inline(always)]
pub fn likely(b: bool) -> bool {
    
    if b { true } else { cold_path(); false }
}


#[inline(always)]
pub fn unlikely(b: bool) -> bool {
    if b { cold_path(); true } else { false }
}
