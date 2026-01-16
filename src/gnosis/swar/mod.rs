pub mod service;

use crate::gnosis::scan::types::ScannerAlgo;
use crate::gnosis::gets::*;
use super::swar::service::{load_u64, broadcast, zero_byte_mask, HI_MAGIC};

#[derive(Clone)]
pub struct SwarAlgo;

impl ScannerAlgo for SwarAlgo {
    fn name(&self) -> &'static str { "SWAR (Scalar 64-bit)" }
    fn lane_width(&self) -> usize { 8 }

    #[inline(always)]
    unsafe fn skip_ws(&self, mut ptr: *const u8, end: *const u8) -> *const u8 { unsafe {
        let p_space = broadcast(TOK_SPACE);
        let p_tab   = broadcast(TOK_TAB);
        let p_cr    = broadcast(TOK_CR);
        let p_nl    = broadcast(TOK_LF);

        while (end as usize).wrapping_sub(ptr as usize) >= 8 {
            let word = load_u64(ptr);
            
            
            let mask = zero_byte_mask(word ^ p_space) |
                       zero_byte_mask(word ^ p_tab)   |
                       zero_byte_mask(word ^ p_cr)    |
                       zero_byte_mask(word ^ p_nl);
            
            
            let non_ws = (!mask) & HI_MAGIC;

            if non_ws != 0 {
                return ptr.add((non_ws.trailing_zeros() >> 3) as usize);
            }
            
            ptr = ptr.add(8);
        }
        ptr
    }}

    #[inline(always)]
    unsafe fn scan_identifier(&self, mut ptr: *const u8, end: *const u8) -> *const u8 { unsafe {
        
        
        
        
        
        
        
        
        while ptr < end {
            let b = *ptr;
            
            let is_valid = (b >= b'a' && b <= b'z') || 
                           (b >= b'A' && b <= b'Z') || 
                           (b >= b'0' && b <= b'9') || 
                           b == b'_';
            if !is_valid { return ptr; }
            ptr = ptr.add(1);
        }
        ptr
    }}

    #[inline(always)]
    unsafe fn find_byte(&self, mut ptr: *const u8, end: *const u8, needle: u8) -> *const u8 { unsafe {
        let p_needle = broadcast(needle);
        while (end as usize).wrapping_sub(ptr as usize) >= 8 {
            let word = load_u64(ptr);
            let mask = zero_byte_mask(word ^ p_needle);
            if mask != 0 {
                return ptr.add((mask.trailing_zeros() >> 3) as usize);
            }
            ptr = ptr.add(8);
        }
        ptr
    }}
}
