use crate::gnosis::scan::types::ScannerAlgo;
use crate::gnosis::scan::types::{CHAR_PROPS, T_WS, T_ID_PART};

pub struct ScalarAlgo;

impl ScannerAlgo for ScalarAlgo {
    fn name(&self) -> &'static str { "Scalar (Fallback)" }
    fn lane_width(&self) -> usize { 1 }

    #[inline(always)]
    unsafe fn skip_ws(&self, mut ptr: *const u8, end: *const u8) -> *const u8 { unsafe {
        while ptr < end {
            let b = *ptr;
            
            
            if (CHAR_PROPS[b as usize] & T_WS) != 0 {
                ptr = ptr.add(1);
            } else if b == b'/' {
                
                return ptr;
            } else {
                return ptr;
            }
        }
        ptr
    }}

    #[inline(always)]
    unsafe fn scan_identifier(&self, mut ptr: *const u8, end: *const u8) -> *const u8 { unsafe {
        while ptr < end {
            let b = *ptr;
            
            if (CHAR_PROPS[b as usize] & T_ID_PART) != 0 {
                ptr = ptr.add(1);
            } else {
                return ptr;
            }
        }
        ptr
    }}

    #[inline(always)]
    unsafe fn find_byte(&self, mut ptr: *const u8, end: *const u8, needle: u8) -> *const u8 { unsafe {
        
        while ptr < end {
            if *ptr == needle {
                return ptr;
            }
            ptr = ptr.add(1);
        }
        ptr
    }}
}
