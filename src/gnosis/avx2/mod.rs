#[cfg(target_arch = "x86_64")]
use crate::gnosis::sys::arch::x86_64::*;
use crate::gnosis::scan::types::ScannerAlgo;
use crate::gnosis::gets::*;

#[derive(Clone)]
pub struct Avx2Algo;

#[cfg(target_arch = "x86_64")]
impl ScannerAlgo for Avx2Algo {
    fn name(&self) -> &'static str { "AVX2 (32-byte)" }
    fn lane_width(&self) -> usize { 32 }

    #[target_feature(enable = "avx2")]
    unsafe fn skip_ws(&self, mut ptr: *const u8, end: *const u8) -> *const u8 { unsafe {
        let v_space = _mm256_set1_epi8(TOK_SPACE as i8);
        let v_tab   = _mm256_set1_epi8(TOK_TAB as i8);
        let v_cr    = _mm256_set1_epi8(TOK_CR as i8);
        let v_nl    = _mm256_set1_epi8(TOK_LF as i8);
        
        let v_slash = _mm256_set1_epi8(TOK_SLASH as i8); 

        while (end as usize).wrapping_sub(ptr as usize) >= 32 {
            let chunk = _mm256_loadu_si256(ptr as *const __m256i);

            
            let eq_space = _mm256_cmpeq_epi8(chunk, v_space);
            let eq_tab   = _mm256_cmpeq_epi8(chunk, v_tab);
            let eq_cr    = _mm256_cmpeq_epi8(chunk, v_cr);
            let eq_nl    = _mm256_cmpeq_epi8(chunk, v_nl);
            
            
            let mask_ws = _mm256_or_si256(
                _mm256_or_si256(eq_space, eq_tab),
                _mm256_or_si256(eq_cr, eq_nl)
            );

            
            let bits_ws = _mm256_movemask_epi8(mask_ws) as u32;
            
            
            let bits_useful = !bits_ws; 

            
            if bits_useful == 0 {
                ptr = ptr.add(32);
                continue;
            }

            
            let offset = bits_useful.trailing_zeros() as usize;

            
            let eq_slash = _mm256_cmpeq_epi8(chunk, v_slash);
            let bits_slash = _mm256_movemask_epi8(eq_slash) as u32;

            if bits_slash != 0 {
                
                let slash_off = bits_slash.trailing_zeros() as usize;
                if slash_off == offset {
                    
                    return ptr.add(slash_off);
                }
            }

            
            return ptr.add(offset);
        }
        ptr
    }}

    #[target_feature(enable = "avx2")]
    unsafe fn scan_identifier(&self, mut ptr: *const u8, end: *const u8) -> *const u8 { unsafe {
        
        
        
        
        let v_a_dec = _mm256_set1_epi8((b'a' - 1) as i8);
        let v_z     = _mm256_set1_epi8(b'z' as i8);
        
        let v_A_dec = _mm256_set1_epi8((b'A' - 1) as i8);
        let v_Z     = _mm256_set1_epi8(b'Z' as i8);
        
        let v_0_dec = _mm256_set1_epi8((b'0' - 1) as i8);
        let v_9     = _mm256_set1_epi8(b'9' as i8);
        
        let v_us    = _mm256_set1_epi8(b'_' as i8);

        while (end as usize).wrapping_sub(ptr as usize) >= 32 {
            let chunk = _mm256_loadu_si256(ptr as *const __m256i);

            
            let gt_a = _mm256_cmpgt_epi8(chunk, v_a_dec); 
            let gt_z = _mm256_cmpgt_epi8(chunk, v_z);     
            let is_az = _mm256_andnot_si256(gt_z, gt_a);  

            
            let gt_A = _mm256_cmpgt_epi8(chunk, v_A_dec);
            let gt_Z = _mm256_cmpgt_epi8(chunk, v_Z);
            let is_AZ = _mm256_andnot_si256(gt_Z, gt_A);

            
            let gt_0 = _mm256_cmpgt_epi8(chunk, v_0_dec);
            let gt_9 = _mm256_cmpgt_epi8(chunk, v_9);
            let is_09 = _mm256_andnot_si256(gt_9, gt_0);

            
            let is_us = _mm256_cmpeq_epi8(chunk, v_us);

            
            let valid = _mm256_or_si256(
                _mm256_or_si256(is_az, is_AZ),
                _mm256_or_si256(is_09, is_us)
            );

            
            let mask_valid = _mm256_movemask_epi8(valid) as u32;
            let mask_invalid = !mask_valid; 

            if mask_invalid != 0 {
                
                return ptr.add(mask_invalid.trailing_zeros() as usize);
            }

            ptr = ptr.add(32);
        }
        ptr
    }}

    #[target_feature(enable = "avx2")]
    unsafe fn find_byte(&self, mut ptr: *const u8, end: *const u8, needle: u8) -> *const u8 { unsafe {
        let v_needle = _mm256_set1_epi8(needle as i8);
        while (end as usize).wrapping_sub(ptr as usize) >= 32 {
            let chunk = _mm256_loadu_si256(ptr as *const __m256i);
            let eq = _mm256_cmpeq_epi8(chunk, v_needle);
            let mask = _mm256_movemask_epi8(eq) as u32;
            if mask != 0 {
                return ptr.add(mask.trailing_zeros() as usize);
            }
            ptr = ptr.add(32);
        }
        ptr
    }}
}
