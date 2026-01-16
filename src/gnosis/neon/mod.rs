#[cfg(target_arch = "aarch64")]
use crate::gnosis::sys::arch::aarch64::*;

#[derive(Clone)]
pub struct NeonAlgo;

#[cfg(target_arch = "aarch64")]
impl ScannerAlgo for NeonAlgo {
    fn name(&self) -> &'static str { "ARM NEON (128-bit)" }
    fn lane_width(&self) -> usize { 16 }

    #[target_feature(enable = "neon")]
    unsafe fn skip_ws(&self, mut ptr: *const u8, end: *const u8) -> *const u8 {
        let v_space = vdupq_n_u8(b' ');
        let v_tab   = vdupq_n_u8(b'\t');
        let v_cr    = vdupq_n_u8(b'\r');
        let v_nl    = vdupq_n_u8(b'\n');
        let v_slash = vdupq_n_u8(b'/');

        
        while (end as usize).wrapping_sub(ptr as usize) >= 16 {
            let chunk = vld1q_u8(ptr);

            
            let eq_space = vceqq_u8(chunk, v_space);
            let eq_tab   = vceqq_u8(chunk, v_tab);
            let eq_cr    = vceqq_u8(chunk, v_cr);
            let eq_nl    = vceqq_u8(chunk, v_nl);

            
            let mask_ws = vorrq_u8(
                vorrq_u8(eq_space, eq_tab),
                vorrq_u8(eq_cr, eq_nl)
            );

            
            let mask_useful = vmvnq_u8(mask_ws);

            
            
            
            if vmaxvq_u8(mask_useful) == 0 {
                ptr = ptr.add(16);
                continue;
            }

            
            
            
            let chunk_u64 = vreinterpretq_u64_u8(mask_useful);
            let low = vgetq_lane_u64(chunk_u64, 0); 

            let offset = if low != 0 {
                (low.trailing_zeros() >> 3) as usize
            } else {
                let high = vgetq_lane_u64(chunk_u64, 1); 
                8 + (high.trailing_zeros() >> 3) as usize
            };

            
            let eq_slash = vceqq_u8(chunk, v_slash);
            let chunk_slash = vreinterpretq_u64_u8(eq_slash);
            let low_slash = vgetq_lane_u64(chunk_slash, 0);
            
            
            if low_slash != 0 || vgetq_lane_u64(chunk_slash, 1) != 0 {
                
                let slash_off = if low_slash != 0 {
                    (low_slash.trailing_zeros() >> 3) as usize
                } else {
                    let high_slash = vgetq_lane_u64(chunk_slash, 1);
                    8 + (high_slash.trailing_zeros() >> 3) as usize
                };

                
                if slash_off == offset {
                    return ptr.add(slash_off);
                }
            }

            return ptr.add(offset);
        }
        ptr
    }

    #[target_feature(enable = "neon")]
    unsafe fn scan_identifier(&self, mut ptr: *const u8, end: *const u8) -> *const u8 {
        
        
        
        let v_a = vdupq_n_u8(b'a');
        let v_z_a = vdupq_n_u8(b'z' - b'a'); 

        let v_A = vdupq_n_u8(b'A');
        let v_Z_A = vdupq_n_u8(b'Z' - b'A'); 

        let v_0 = vdupq_n_u8(b'0');
        let v_9_0 = vdupq_n_u8(b'9' - b'0'); 

        let v_us = vdupq_n_u8(b'_');

        while (end as usize).wrapping_sub(ptr as usize) >= 16 {
            let chunk = vld1q_u8(ptr);

            
            
            
            let is_az = vcleq_u8(vsubq_u8(chunk, v_a), v_z_a);
            
            
            let is_AZ = vcleq_u8(vsubq_u8(chunk, v_A), v_Z_A);
            
            
            let is_09 = vcleq_u8(vsubq_u8(chunk, v_0), v_9_0);
            
            
            let is_us = vceqq_u8(chunk, v_us);

            
            let valid_mask = vorrq_u8(
                vorrq_u8(is_az, is_AZ),
                vorrq_u8(is_09, is_us)
            );

            
            let invalid_mask = vmvnq_u8(valid_mask);

            
            if vmaxvq_u8(invalid_mask) != 0 {
                let chunk_u64 = vreinterpretq_u64_u8(invalid_mask);
                let low = vgetq_lane_u64(chunk_u64, 0);
                
                let offset = if low != 0 {
                    (low.trailing_zeros() >> 3) as usize
                } else {
                    let high = vgetq_lane_u64(chunk_u64, 1);
                    8 + (high.trailing_zeros() >> 3) as usize
                };
                
                return ptr.add(offset);
            }

            ptr = ptr.add(16);
        }
        ptr
    }

    #[target_feature(enable = "neon")]
    unsafe fn find_byte(&self, mut ptr: *const u8, end: *const u8, needle: u8) -> *const u8 {
        let v_needle = vdupq_n_u8(needle);

        while (end as usize).wrapping_sub(ptr as usize) >= 16 {
            let chunk = vld1q_u8(ptr);
            let eq = vceqq_u8(chunk, v_needle);

            if vmaxvq_u8(eq) != 0 {
                let chunk_u64 = vreinterpretq_u64_u8(eq);
                let low = vgetq_lane_u64(chunk_u64, 0);
                
                let offset = if low != 0 {
                    (low.trailing_zeros() >> 3) as usize
                } else {
                    let high = vgetq_lane_u64(chunk_u64, 1);
                    8 + (high.trailing_zeros() >> 3) as usize
                };
                return ptr.add(offset);
            }
            ptr = ptr.add(16);
        }
        ptr
    }
}
