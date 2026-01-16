use crate::gnosis::sys::arch::x86_64::*;
use crate::gnosis::gets::*;
use crate::gnosis::scan::types::ScannerAlgo;

#[derive(Clone)]
pub struct Avx512Algo;

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
impl ScannerAlgo for Avx512Algo {
    fn name(&self) -> &'static str { "AVX-512BW" }
    fn lane_width(&self) -> usize { 64 }

    #[target_feature(enable = "avx512bw")]
    unsafe fn skip_ws(&self, mut ptr: *const u8, end: *const u8) -> *const u8 { unsafe {
        let v_space = _mm512_set1_epi8(TOK_SPACE as i8);
        let v_tab   = _mm512_set1_epi8(TOK_TAB as i8);
        let v_cr    = _mm512_set1_epi8(TOK_CR as i8);
        let v_nl    = _mm512_set1_epi8(TOK_LF as i8);
        let v_slash = _mm512_set1_epi8(TOK_SLASH as i8); 

        while (end as usize).wrapping_sub(ptr as usize) >= 64 {
            let chunk = _mm512_loadu_si512(ptr as *const _);

            let m_space = _mm512_cmpeq_epi8_mask(chunk, v_space);
            let m_tab   = _mm512_cmpeq_epi8_mask(chunk, v_tab);
            let m_cr    = _mm512_cmpeq_epi8_mask(chunk, v_cr);
            let m_nl    = _mm512_cmpeq_epi8_mask(chunk, v_nl);
            
            
            let mask_ws = m_space | m_tab | m_cr | m_nl;
            
            
            let mask_useful = !mask_ws;

            
            if mask_useful == 0 {
                ptr = ptr.add(64);
                continue;
            }

            
            let offset = mask_useful.trailing_zeros() as usize;
            
            
            
            
            
            
            return ptr.add(offset);
        }
        
        ptr
    }}

    #[target_feature(enable = "avx512bw")]
    unsafe fn scan_identifier(&self, mut ptr: *const u8, end: *const u8) -> *const u8 { unsafe {
        let v_a = _mm512_set1_epi8(b'a' as i8);
        let v_z = _mm512_set1_epi8(b'z' as i8);
        let v_A = _mm512_set1_epi8(b'A' as i8);
        let v_Z = _mm512_set1_epi8(b'Z' as i8);
        let v_0 = _mm512_set1_epi8(b'0' as i8);
        let v_9 = _mm512_set1_epi8(b'9' as i8);
        let v_us = _mm512_set1_epi8(b'_' as i8);

        while (end as usize).wrapping_sub(ptr as usize) >= 64 {
            let chunk = _mm512_loadu_si512(ptr as *const _);
            let check_az = _mm512_cmple_epu8_mask(_mm512_sub_epi8(chunk, v_a), _mm512_sub_epi8(v_z, v_a));
            let check_AZ = _mm512_cmple_epu8_mask(_mm512_sub_epi8(chunk, v_A), _mm512_sub_epi8(v_Z, v_A));
            let check_09 = _mm512_cmple_epu8_mask(_mm512_sub_epi8(chunk, v_0), _mm512_sub_epi8(v_9, v_0));
            let check_us = _mm512_cmpeq_epi8_mask(chunk, v_us);

            let mask_valid = check_az | check_AZ | check_09 | check_us;
            let mask_invalid = !mask_valid; 

            if mask_invalid != 0 {
                let offset = mask_invalid.trailing_zeros() as usize;
                return ptr.add(offset);
            }

            ptr = ptr.add(64);
        }
        ptr
    }}

    #[target_feature(enable = "avx512bw")]
    unsafe fn find_byte(&self, mut ptr: *const u8, end: *const u8, needle: u8) -> *const u8 { unsafe {
        let v_needle = _mm512_set1_epi8(needle as i8);
        while (end as usize).wrapping_sub(ptr as usize) >= 64 {
            let chunk = _mm512_loadu_si512(ptr as *const _);
            let mask = _mm512_cmpeq_epi8_mask(chunk, v_needle);
            if mask != 0 {
                return ptr.add(mask.trailing_zeros() as usize);
            }
            ptr = ptr.add(64);
        }
        ptr
    }}
}
