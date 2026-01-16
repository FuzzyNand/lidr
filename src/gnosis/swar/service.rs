use crate::gnosis::sys::ptr::read_unaligned;

pub const LO_MAGIC: u64 = 0x0101010101010101;
pub const HI_MAGIC: u64 = 0x8080808080808080;

#[inline(always)]
pub const fn broadcast(b: u8) -> u64 {
    (b as u64).wrapping_mul(LO_MAGIC)
}

#[inline(always)]
pub unsafe fn load_u64(ptr: *const u8) -> u64 { unsafe {
    u64::from_le(read_unaligned(ptr as *const u64))
}}

#[inline(always)]
pub fn zero_byte_mask(v: u64) -> u64 {
    (v.wrapping_sub(LO_MAGIC)) & (!v) & HI_MAGIC
}

#[inline(always)]
pub fn mask_to_index(mask: u64) -> usize {
    if mask != 0 {
        (mask.trailing_zeros() >> 3) as usize
    } else {
        8
    }
}
