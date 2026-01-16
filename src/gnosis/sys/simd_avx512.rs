

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
use std::arch::x86_64::*;






#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "avx512bw")] 
pub unsafe fn find_quote_end_avx512(ptr: *const u8, len: usize) -> Option<usize> { unsafe {
    let v_quote = _mm512_set1_epi8(b'"' as i8);
    let v_slash = _mm512_set1_epi8(b'\\' as i8);

    let mut i = 0;
    while i + 64 <= len {
        let v_data = _mm512_loadu_si512(ptr.add(i) as *const _);

        
        let mask_quote = _mm512_cmpeq_epi8_mask(v_data, v_quote);

        if mask_quote == 0 {
            i += 64;
            continue;
        }

        
        let mask_slash = _mm512_cmpeq_epi8_mask(v_data, v_slash);

        
        if mask_slash == 0 {
            let offset = mask_quote.trailing_zeros() as usize;
            return Some(i + offset);
        }

        
        let slice = std::slice::from_raw_parts(ptr.add(i), 64);
        let mut in_escape = false;
        
        for (idx, &b) in slice.iter().enumerate() {
            if in_escape {
                in_escape = false;
            } else if b == b'\\' {
                in_escape = true;
            } else if b == b'"' {
                return Some(i + idx);
            }
        }
        
        i += 64;
    }

    None
}}


#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
pub unsafe fn find_quote_end_avx512(_ptr: *const u8, _len: usize) -> Option<usize> {
    None
}
