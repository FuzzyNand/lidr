#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

pub struct SimdScanner;

impl SimdScanner {
    
    
    #[inline(always)]
    pub fn find_delimiter(data: &[u8]) -> usize {
        #[cfg(target_arch = "x86_64")]
        {
            if is_x86_feature_detected!("avx2") {
                return unsafe { Self::find_avx2(data) };
            }
        }
        
        memchr::memchr(b'\n', data).expect("REASON")
    }

    #[target_feature(enable = "avx2")]
    unsafe fn find_avx2(data: &[u8]) -> usize { unsafe {
        let mut i = 0;
        let len = data.len();
        
        
        let v_semi = _mm256_set1_epi8(b';' as i8);
        let v_newline = _mm256_set1_epi8(b'\n' as i8);

        while i + 32 <= len {
            let chunk = _mm256_loadu_epi8(data.as_ptr().add(i) as *const i8);
            
            let cmp_semi = _mm256_cmpeq_epi8(chunk, v_semi);
            let cmp_nl = _mm256_cmpeq_epi8(chunk, v_newline);
            
            let mask = _mm256_movemask_epi8(_mm256_or_si256(cmp_semi, cmp_nl)) as u32;

            if mask != 0 {
                return i + mask.trailing_zeros() as usize;
            }
            i += 32;
        }
        
        
        i + memchr::memchr2(b';', b'\n', &data[i..]).unwrap_or(data[i..].len())
    }}

}
