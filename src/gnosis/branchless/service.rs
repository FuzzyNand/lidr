use crate::impl_selectable;

#[inline(always)]
pub fn in_range(val: u8, min: u8, max: u8) -> bool {
    val.wrapping_sub(min) <= (max.wrapping_sub(min))
}

#[inline(always)]
pub fn in_range_u32(val: u32, min: u32, max: u32) -> bool {
    val.wrapping_sub(min) <= (max.wrapping_sub(min))
}

#[inline(always)]
pub fn bool_to_u8(cond: bool) -> u8 {
    cond as u8
}

#[inline(always)]
pub fn to_lower_ascii(c: u8) -> u8 {
    let is_upper = in_range(c, b'A', b'Z');
    c | (bool_to_u8(is_upper) << 5)
}

#[inline(always)]
pub fn hex_to_nibble(c: u8) -> u8 {
    let c = c as i8;
    let digit = c.wrapping_sub(b'0' as i8);
    let letter = (c | 0x20).wrapping_sub(b'a' as i8).wrapping_add(10); 
    
    let is_digit = (digit as u8) <= 9;
    let is_letter = (letter as u8) >= 10 && (letter as u8) <= 15;
    
    if is_digit {
        digit as u8
    } else if is_letter {
        letter as u8
    } else {
        0xFF 
    }
}

#[inline(always)]
pub fn abs_i32(x: i32) -> i32 {
    let mask = x >> 31; 
    (x ^ mask).wrapping_sub(mask) 
}

#[inline(always)]
pub fn min_usize(a: usize, b: usize) -> usize {
    let diff = (a as isize).wrapping_sub(b as isize);
    let mask = (diff >> (usize::BITS - 1)) as usize; 
    b.wrapping_add((a.wrapping_sub(b)) & mask)
}

#[inline(always)]
pub fn max_usize(a: usize, b: usize) -> usize {
    let diff = (a as isize).wrapping_sub(b as isize);
    let mask = (diff >> (usize::BITS - 1)) as usize;
    a.wrapping_sub((a.wrapping_sub(b)) & mask)
}



#[inline(always)]
pub fn mask_u64(cond: bool) -> u64 {
    (cond as u64).wrapping_neg()
}



#[inline(always)]
pub fn priority_select_3_u64(
    c1: bool, v1: u64, 
    c2: bool, v2: u64, 
    def: u64
) -> u64 {
    let m1 = mask_u64(c1);
    
    let m2 = mask_u64(c2) & !m1; 
    
    let m_def = !(m1 | m2);

    (v1 & m1) | (v2 & m2) | (def & m_def)
}



#[inline(always)]
pub fn priority_select_4_u64(
    c1: bool, v1: u64, 
    c2: bool, v2: u64, 
    c3: bool, v3: u64,
    def: u64
) -> u64 {
    let m1 = mask_u64(c1);
    let m2 = mask_u64(c2) & !m1;
    let m3 = mask_u64(c3) & !m1 & !m2;
    let m_def = !(m1 | m2 | m3);

    (v1 & m1) | (v2 & m2) | (v3 & m3) | (def & m_def)
}



#[inline(always)]
pub fn eq_u8_mask(a: u8, b: u8) -> u64 {
    mask_u64(a == b)
}

#[inline(always)]
pub fn ne_u8_mask(a: u8, b: u8) -> u64 {
    mask_u64(a != b)
}

#[inline(always)]
pub fn gt_u8_mask(a: u8, b: u8) -> u64 {
    mask_u64(a > b)
}

#[inline(always)]
pub fn lt_u8_mask(a: u8, b: u8) -> u64 {
    mask_u64(a < b)
}


#[inline(always)]
pub fn eq_slice(a: &[u8], b: &[u8]) -> u64 {
    
    let len_mask = (a.len() == b.len()) as u64;
    
    
    let mut xor_sum = 0u8;
    let len = a.len();
    let mut i = 0;
    
    while i < len {
        
        unsafe {
            xor_sum |= *a.get_unchecked(i) ^ *b.get_unchecked(i);
        }
        i += 1;
    }
    
    
    
    let content_mask = (xor_sum as u64).wrapping_sub(1) >> 63; 
    
    len_mask & content_mask
}






#[inline(always)]
pub fn select_from_slice_u64(index: usize, options: &[u64]) -> u64 {
    let mut result = 0;
    let len = options.len();
    
    
    for i in 0..len {
        let is_target = mask_u64(i == index);
        
        let val = options[i]; 
        result |= val & is_target;
    }
    result
}

#[inline(always)]
pub fn select_first_match(conds: &[bool], values: &[u64], default: u64) -> u64 {
    let len = conds.len().min(values.len());
    let mut result = 0;
    let mut taken = 0;

    
    for i in 0..len {
        let mask = mask_u64(conds[i]);
        let effective = mask & !taken;
        
        result |= values[i] & effective;
        taken |= effective;
    }

    result | (default & !taken)
}

pub trait Selectable: Copy {
    fn select(cond: bool, a: Self, b: Self) -> Self;
}

impl_selectable!(u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize);
