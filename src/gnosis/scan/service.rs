use crate::gnosis::branchless::service::eq_slice;
use crate::gnosis::hash::HashDigest;
use crate::gnosis::prelude::*;
use crate::gnosis::scan::types::{Cursor, ScannerAlgo};
use crate::gnosis::num::{IntVal, FloatVal, F128, F8, F8Kind, ParsedNumber, f16};
use crate::gnosis::memchr::memchr;
use crate::gnosis::sys::{slice, marker::PhantomData};
use crate::{mk_getter, select}; 

#[cfg(target_arch = "aarch64")]
use crate::gnosis::neon::NeonAlgo;
#[cfg(target_arch = "x86_64")]
use crate::gnosis::{avx2::Avx2Algo, avx512::Avx512Algo};
use crate::gnosis::swar::SwarAlgo;

use crate::point::gets::constants::*;
use crate::point::gets::syntax::{LidrArena, ValId, Range, StrId};
use crate::point::gets::data::DataStorage;

static DIGIT_LUT: [u8; 256] = {
    let mut table = [0xFF; 256];
    let mut i = b'0'; 
    while i <= b'9' { table[i as usize] = i - b'0'; i += 1; }
    let mut i = b'a'; 
    while i <= b'f' { table[i as usize] = i - b'a' + 10; i += 1; }
    let mut i = b'A'; 
    while i <= b'F' { table[i as usize] = i - b'A' + 10; i += 1; }
    table[b'_' as usize] = 0xFE;
    table
};

#[derive(Clone)]
pub enum AlgoImpl {
    #[cfg(target_arch = "x86_64")]
    Avx512(Avx512Algo),
    #[cfg(target_arch = "x86_64")]
    Avx2(Avx2Algo),
    #[cfg(target_arch = "aarch64")]
    Neon(NeonAlgo),
    Swar(SwarAlgo),
}

impl AlgoImpl {
    pub fn detect() -> Self {
        #[cfg(target_arch = "x86_64")]
        {
            if std::is_x86_feature_detected!("avx512bw") { return Self::Avx512(Avx512Algo); }
            if std::is_x86_feature_detected!("avx2") { return Self::Avx2(Avx2Algo); }
        }
        #[cfg(target_arch = "aarch64")]
        {
            if std::arch::is_aarch64_feature_detected!("neon") { return Self::Neon(NeonAlgo); }
        }
        Self::Swar(SwarAlgo)
    }
}

impl ScannerAlgo for AlgoImpl {
    fn name(&self) -> &'static str {
        match self {
            #[cfg(target_arch = "x86_64")]
            Self::Avx512(a) => a.name(),
            #[cfg(target_arch = "x86_64")]
            Self::Avx2(a) => a.name(),
            #[cfg(target_arch = "aarch64")]
            Self::Neon(a) => a.name(),
            Self::Swar(a) => a.name(),
        }
    }

    fn lane_width(&self) -> usize {
        match self {
            #[cfg(target_arch = "x86_64")]
            Self::Avx512(a) => a.lane_width(),
            #[cfg(target_arch = "x86_64")]
            Self::Avx2(a) => a.lane_width(),
            #[cfg(target_arch = "aarch64")]
            Self::Neon(a) => a.lane_width(),
            Self::Swar(a) => a.lane_width(),
        }
    }

    unsafe fn skip_ws(&self, ptr: *const u8, end: *const u8) -> *const u8 { unsafe {
        match self {
            #[cfg(target_arch = "x86_64")]
            Self::Avx512(a) => a.skip_ws(ptr, end),
            #[cfg(target_arch = "x86_64")]
            Self::Avx2(a) => a.skip_ws(ptr, end),
            #[cfg(target_arch = "aarch64")]
            Self::Neon(a) => a.skip_ws(ptr, end),
            Self::Swar(a) => a.skip_ws(ptr, end),
        }
    }}

    unsafe fn scan_identifier(&self, ptr: *const u8, end: *const u8) -> *const u8 { unsafe {
        match self {
            #[cfg(target_arch = "x86_64")]
            Self::Avx512(a) => a.scan_identifier(ptr, end),
            #[cfg(target_arch = "x86_64")]
            Self::Avx2(a) => a.scan_identifier(ptr, end),
            #[cfg(target_arch = "aarch64")]
            Self::Neon(a) => a.scan_identifier(ptr, end),
            Self::Swar(a) => a.scan_identifier(ptr, end),
        }
    }}

    unsafe fn find_byte(&self, ptr: *const u8, end: *const u8, needle: u8) -> *const u8 { unsafe {
        match self {
            #[cfg(target_arch = "x86_64")]
            Self::Avx512(a) => a.find_byte(ptr, end, needle),
            #[cfg(target_arch = "x86_64")]
            Self::Avx2(a) => a.find_byte(ptr, end, needle),
            #[cfg(target_arch = "aarch64")]
            Self::Neon(a) => a.find_byte(ptr, end, needle),
            Self::Swar(a) => a.find_byte(ptr, end, needle),
        }
    }}
}

impl<'a> Cursor<'a> {
    #[inline(always)]
    pub fn new(slice: &'a [u8]) -> Self {
        let ptr = slice.as_ptr();
        unsafe {
            Self {
                ptr,
                start_ptr: ptr,
                end: ptr.add(slice.len()),
                _marker: PhantomData,
            }
        }
    }

    #[inline(always)]
    pub fn is_eof(&self) -> bool {
        self.ptr >= self.end
    }

    #[inline(always)]
    pub unsafe fn curr_unchecked(&self) -> u8 { unsafe {
        *self.ptr
    }}

    #[inline(always)]
    pub fn curr(&self) -> Option<u8> {
        if self.is_eof() { None } else { unsafe { Some(*self.ptr) } }
    }

    #[inline(always)]
    pub fn curr_char(&self) -> u8 {
        if self.ptr < self.end {
            unsafe { *self.ptr }
        } else {
            0 
        }
    }

    #[inline(always)]
    pub unsafe fn advance(&mut self, n: usize) { unsafe {
        self.ptr = self.ptr.add(n);
    }}

    #[inline(always)]
    pub fn peek_bytes(&self, needle: &[u8]) -> bool {
        let len = needle.len();
        if self.remaining() < len { return false; }
        unsafe { slice::from_raw_parts(self.ptr, len) == needle }
    }    

    #[inline(always)]
    pub fn peek_and_advance_bytes(&mut self, con: &[u8]) -> bool {
        let matches = self.peek_bytes(con);
        let step = select!(matches, con.len(), 0);
        unsafe { self.advance(step); }
        matches
    }

    #[inline(always)]
    pub fn remaining(&self) -> usize {
        unsafe { self.end.offset_from(self.ptr) as usize }
    }
    
    #[inline(always)]
    pub fn as_slice(&self) -> &'a [u8] {
        unsafe { slice::from_raw_parts(self.ptr, self.remaining()) }
    }

    #[inline(always)]
    pub fn slice_from(&self, start: Cursor<'a>) -> &'a str {
        unsafe {
            let len = self.ptr.offset_from(start.ptr) as usize;
            std::str::from_utf8_unchecked(slice::from_raw_parts(start.ptr, len))
        }
    }

    #[inline(always)]
    pub fn offset(&self) -> u32 {
        unsafe { self.ptr.offset_from(self.start_ptr) as u32 }
    }
    
    #[inline(always)]
    pub fn span_from(&self, start_offset: u32) -> (u32, u32) {
        (start_offset, self.offset() - start_offset)
    }
}

#[inline(always)]
pub fn is_ident_part(b: u8) -> bool { 
    unsafe { *CHAR_PROPS.get_unchecked(b as usize) & T_ID_PART != 0 }
}

#[inline(always)]
pub unsafe fn scan_identifier_unchecked<'a, A: ScannerAlgo>(cursor: &mut Cursor<'a>, algo: &A) -> &'a str { unsafe {
    let start = cursor.ptr;
    let end = cursor.end;
    
    let mut ptr = algo.scan_identifier(start, end);
    
    while ptr < end {
        let b = *ptr;
        if unsafe { *CHAR_PROPS.get_unchecked(b as usize) & T_ID_PART == 0 } { break; }
        ptr = ptr.add(1);
    }
    
    cursor.ptr = ptr;
    let len = ptr.offset_from(start) as usize;
    std::str::from_utf8_unchecked(slice::from_raw_parts(start, len))
}}

#[inline(always)]
pub fn scan_quoted_string<'a>(cursor: &mut Cursor<'a>) -> Result<&'a str> {
    if cursor.is_eof() { bail!("EOF string"); }
    let quote = unsafe { cursor.curr_unchecked() };
    
    if quote != TOK_QUOTE_D && quote != TOK_QUOTE_S { bail!("Exp quote"); }

    unsafe { cursor.advance(1); }
    
    let content_start = *cursor;
    let rest_slice = cursor.as_slice();

    match memchr(quote, rest_slice) {
        Some(off) => {
            unsafe { cursor.advance(off); }
            let s = cursor.slice_from(content_start);
            unsafe { cursor.advance(1); }
            Ok(s)
        },
        None => bail!("Unclosed string")
    }
}

static NUM_LUT: [u8; 256] = {
    let mut t = [0x7F; 256]; 
    let mut i = 0u8;
    while i < 128 {
        t[i as usize] = 0x7F; 
        if i >= b'0' && i <= b'9' { t[i as usize] = i - b'0'; }
        if i >= b'a' && i <= b'f' { t[i as usize] = i - b'a' + 10; }
        if i >= b'A' && i <= b'F' { t[i as usize] = i - b'A' + 10; }
        i += 1;
    }
    
    t[b'.' as usize] = 0x10;
    t[b'e' as usize] = 0x20; t[b'E' as usize] = 0x20;
    t[b'+' as usize] = 0x40; t[b'-' as usize] = 0x40;
    t[b'x' as usize] = 0x80; t[b'X' as usize] = 0x80;
    t[b'b' as usize] = 0x80; t[b'B' as usize] = 0x80;
    t[b'o' as usize] = 0x80; t[b'O' as usize] = 0x80;
    t[b'_' as usize] = 0xFE; 
    t
};

#[inline(always)]
fn sel_f64(cond: bool, a: f64, b: f64) -> f64 {
    let res = select!(cond, a.to_bits(), b.to_bits());
    f64::from_bits(res)
}

#[inline(always)]
pub fn scan_number(cursor: &mut Cursor) -> Result<ParsedNumber> {
    unsafe {
        let start = cursor.ptr;
        let mut ptr = start;
        let end = cursor.end;

        
        let c0 = if ptr < end { *ptr } else { 0 };
        let lut0 = *NUM_LUT.get_unchecked(c0 as usize);
        
        let is_neg = (c0 == TOK_OP_MINUS) as u64;
        let is_sign = ((lut0 & 0x40) != 0) as usize;
        ptr = ptr.add(is_sign); 

        
        let c_r1 = if ptr < end { *ptr } else { 0 };
        let c_r2 = if ptr.add(1) < end { *ptr.add(1) } else { 0 };
        let is_zero_start = (c_r1 == b'0') as u64;
        let lut_r2 = *NUM_LUT.get_unchecked(c_r2 as usize);
        let is_pfx_char = ((lut_r2 & 0x80) != 0) as u64; 
        
        let has_prefix = is_zero_start & is_pfx_char;
        
        let is_hex = has_prefix & ((c_r2 | 0x20) == b'x') as u64;
        let is_bin = has_prefix & ((c_r2 | 0x20) == b'b') as u64;
        let is_oct = has_prefix & ((c_r2 | 0x20) == b'o') as u64;
        
        let radix = 10 
            ^ (select!(is_hex != 0, 10 ^ 16, 0))
            ^ (select!(is_bin != 0, 10 ^ 2, 0))
            ^ (select!(is_oct != 0, 10 ^ 8, 0)); 

        ptr = ptr.add((has_prefix as usize) * 2);

        
        let mut int_acc: u128 = 0;
        let mut float_acc: f64 = 0.0;
        let mut float_div: f64 = 1.0;
        
        let mut is_float = 0u64;
        let mut in_fraction = 0u64;
        let mut in_exp = 0u64;
        let mut exp_neg = 0u64;
        let mut exp_val: i32 = 0;
        
        loop {
            if ptr >= end { break; }
            let c = *ptr;
            let lut = *NUM_LUT.get_unchecked(c as usize);
            
            let digit = lut as u64;
            let is_digit = (digit < radix as u64) as u64;
            let is_sep = (lut == 0xFE) as u64;
            
            let is_dot = ((lut == 0x10) as u64) & (radix == 10) as u64 & !is_float;
            let is_e = ((lut == 0x20) as u64) & (radix == 10) as u64 & !in_exp;
            
            let is_exp_sign = in_exp & ((lut & 0x40) != 0) as u64; 

            let is_valid_char = is_digit | is_sep | is_dot | is_e | is_exp_sign;
            if is_valid_char == 0 { break; }

            let update_int = is_digit & !is_float & !in_exp;
            int_acc = select!(update_int != 0, int_acc.wrapping_mul(radix as u128).wrapping_add(digit as u128), int_acc);
            
            let next_float_int = (float_acc * 10.0) + (digit as f64);
            float_acc = sel_f64(update_int != 0, next_float_int, float_acc);

            let update_frac = is_digit & in_fraction & !in_exp;
            let next_div = float_div * 10.0;
            float_div = sel_f64(update_frac != 0, next_div, float_div);
            
            let next_float_frac = float_acc + (digit as f64 / float_div);
            float_acc = sel_f64(update_frac != 0, next_float_frac, float_acc);

            let update_exp = is_digit & in_exp;
            exp_val = select!(update_exp != 0, exp_val * 10 + digit as i32, exp_val);
            
            exp_neg |= is_exp_sign & (c == TOK_OP_MINUS) as u64;

            in_fraction |= is_dot;
            in_exp |= is_e;
            is_float |= is_dot | is_e;

            ptr = ptr.add(1);
        }
        
        let final_exp = select!(exp_neg != 0, (exp_val as i32).wrapping_neg() as u32, exp_val as u32) as i32;
        let pow = (10.0f64).powi(final_exp);
        float_acc *= pow;
        
        let final_float = select!(is_neg != 0, (-float_acc).to_bits(), float_acc.to_bits());
        
        let final_int = if is_neg != 0 {
             (int_acc as i64).wrapping_neg() as u64 
        } else {
             int_acc as u64
        };

        cursor.ptr = ptr;

        
        let suffix = scan_identifier_unchecked(cursor, &SwarAlgo);
        let s_bytes = suffix.as_bytes();
        
        
        let m_u8   = eq_slice(s_bytes, SUFFIX_U8);
        let m_u16  = eq_slice(s_bytes, SUFFIX_U16);
        let m_u32  = eq_slice(s_bytes, SUFFIX_U32);
        let m_u64  = eq_slice(s_bytes, SUFFIX_U64);
        let m_u128 = eq_slice(s_bytes, SUFFIX_U128);
        let m_us   = eq_slice(s_bytes, SUFFIX_USIZE);
        
        let m_i8   = eq_slice(s_bytes, SUFFIX_I8);
        let m_i16  = eq_slice(s_bytes, SUFFIX_I16);
        let m_i32  = eq_slice(s_bytes, SUFFIX_I32);
        let m_i64  = eq_slice(s_bytes, SUFFIX_I64);
        let m_i128 = eq_slice(s_bytes, SUFFIX_I128);
        let m_is   = eq_slice(s_bytes, SUFFIX_ISIZE);
        
        let m_f32  = eq_slice(s_bytes, SUFFIX_F32);
        let m_f64  = eq_slice(s_bytes, SUFFIX_F64);
        let m_f16  = eq_slice(s_bytes, SUFFIX_F16);
        let m_f128 = eq_slice(s_bytes, SUFFIX_F128);
        
        let m_e4 = eq_slice(s_bytes, b"e4m3");
        let m_e5 = eq_slice(s_bytes, b"e5m2");

        let force_float = m_f32 | m_f64 | m_f16 | m_f128 | m_e4 | m_e5;
        let effective_is_float = is_float | force_float;

        if effective_is_float != 0 {
            let val_f64 = f64::from_bits(final_float);
            
            if m_f32 != 0 { return Ok(ParsedNumber::Float(FloatVal::F32(val_f64 as f32))); }
            if m_f16 != 0 { return Ok(ParsedNumber::Float(FloatVal::F16(f16::from_f64(val_f64)))); }
            if m_f128 != 0 { return Ok(ParsedNumber::Float(FloatVal::F128(F128::from_f64(val_f64)))); }
            if m_e4 != 0 { return Ok(ParsedNumber::Float(FloatVal::F8(F8::from_f32(val_f64 as f32, F8Kind::E4M3)))); }
            if m_e5 != 0 { return Ok(ParsedNumber::Float(FloatVal::F8(F8::from_f32(val_f64 as f32, F8Kind::E5M2)))); }
            
            return Ok(ParsedNumber::Float(FloatVal::F64(val_f64)));
        } else {
            let signed_val = final_int as i64;
            
            if m_u8 != 0 { return Ok(ParsedNumber::Int(IntVal::U8(final_int as u8))); }
            if m_u16 != 0 { return Ok(ParsedNumber::Int(IntVal::U16(final_int as u16))); }
            if m_u32 != 0 { return Ok(ParsedNumber::Int(IntVal::U32(final_int as u32))); }
            if m_u64 != 0 { return Ok(ParsedNumber::Int(IntVal::U64(final_int))); }
            if m_u128 != 0 { return Ok(ParsedNumber::Int(IntVal::U128(int_acc))); }
            
            if m_i8 != 0 { return Ok(ParsedNumber::Int(IntVal::I8(signed_val as i8))); }
            if m_i16 != 0 { return Ok(ParsedNumber::Int(IntVal::I16(signed_val as i16))); }
            if m_i32 != 0 { return Ok(ParsedNumber::Int(IntVal::I32(signed_val as i32))); }
            if m_i64 != 0 { return Ok(ParsedNumber::Int(IntVal::I64(signed_val))); }
            if m_i128 != 0 { 
                let s_128 = if is_neg != 0 { -(int_acc as i128) } else { int_acc as i128 };
                return Ok(ParsedNumber::Int(IntVal::I128(s_128))); 
            }
            
            if m_us != 0 { return Ok(ParsedNumber::Int(IntVal::Usize(final_int as usize))); }
            if m_is != 0 { return Ok(ParsedNumber::Int(IntVal::Isize(signed_val as isize))); }

            if is_neg != 0 {
                if int_acc <= (i64::MAX as u128).wrapping_add(1) {
                     return Ok(ParsedNumber::Int(IntVal::I64(signed_val)));
                }
                return Ok(ParsedNumber::Int(IntVal::I128(-(int_acc as i128))));
            } else {
                if int_acc <= i64::MAX as u128 { return Ok(ParsedNumber::Int(IntVal::I64(int_acc as i64))); }
                if int_acc <= u64::MAX as u128 { return Ok(ParsedNumber::Int(IntVal::U64(int_acc as u64))); }
                return Ok(ParsedNumber::Int(IntVal::U128(int_acc)));
            }
        }
    }
}

#[inline(always)]
pub fn skip_ws<A: ScannerAlgo>(cursor: &mut Cursor, algo: &A) {
    unsafe {
        let mut ptr = cursor.ptr;
        let end = cursor.end;

        if ptr < end {
            let b = *ptr;
            if b > 32 && b != b'#' && b != b'`' && b != b'/' { return; }
        }

        while ptr < end {
            let b = *ptr;
            if unsafe { *CHAR_PROPS.get_unchecked(b as usize) & T_WS != 0 } {
                ptr = ptr.add(1);
            } else {
                break;
            }
        }
        
        cursor.ptr = ptr;
        
        if ptr >= end { return; }
        let b = *ptr;
        if b != TOK_COMMENT && b != TOK_COMMENT_MULTI && b != TOK_SLASH { return; }

        slow_skip_ws(cursor, algo);
    }
}

#[cold]
fn slow_skip_ws<A: ScannerAlgo>(cursor: &mut Cursor, algo: &A) {
    unsafe {
        let mut curr_ptr = cursor.ptr;
        let end_ptr = cursor.end;
        
        loop {
            curr_ptr = algo.skip_ws(curr_ptr, end_ptr);
            
            while curr_ptr < end_ptr {
                let b = *curr_ptr;
                if unsafe { *CHAR_PROPS.get_unchecked(b as usize) & T_WS != 0 } {
                    curr_ptr = curr_ptr.add(1);
                } else {
                    break;
                }
            }

            if curr_ptr >= end_ptr {
                cursor.ptr = end_ptr;
                return;
            }

            let b = *curr_ptr;

            if b == TOK_COMMENT { 
                if let Some(idx) = memchr(TOK_LF, slice::from_raw_parts(curr_ptr, end_ptr.offset_from(curr_ptr) as usize)) {
                    curr_ptr = curr_ptr.add(idx + 1);
                    continue; 
                } else {
                    cursor.ptr = end_ptr;
                    return;
                }
            } else if b == TOK_COMMENT_MULTI { 
                 let search_start = curr_ptr.add(1);
                 if search_start >= end_ptr { cursor.ptr = end_ptr; return; }
                 
                 if let Some(idx) = memchr(TOK_COMMENT_MULTI, slice::from_raw_parts(search_start, end_ptr.offset_from(search_start) as usize)) {
                     curr_ptr = search_start.add(idx + 1);
                     continue;
                 } else {
                     cursor.ptr = end_ptr;
                     return;
                 }
            } else if b == b'/' {
                if curr_ptr.add(1) < end_ptr && *curr_ptr.add(1) == b'/' {
                     if let Some(idx) = memchr(TOK_LF, slice::from_raw_parts(curr_ptr, end_ptr.offset_from(curr_ptr) as usize)) {
                        curr_ptr = curr_ptr.add(idx + 1);
                        continue; 
                    } else {
                        cursor.ptr = end_ptr;
                        return;
                    }
                } else if curr_ptr.add(1) < end_ptr && *curr_ptr.add(1) == b'*' {
                    let search_start = curr_ptr.add(2);
                    let mut found = false;
                    let mut p = search_start;
                    while p < end_ptr.sub(1) {
                        if *p == b'*' && *p.add(1) == b'/' {
                            curr_ptr = p.add(2);
                            found = true;
                            break;
                        }
                        p = p.add(1);
                    }
                    if found { continue; } else { cursor.ptr = end_ptr; return; }
                }
            }
            
            cursor.ptr = curr_ptr;
            return;
        }
    }
}

#[inline(always)]
pub fn eat_bytes(cursor: &mut Cursor, bytes: &[u8]) -> bool {
    if cursor.peek_bytes(bytes) {
        unsafe { cursor.advance(bytes.len()); }
        true
    } else { false }
}

#[inline(always)]
pub fn eat_byte(cursor: &mut Cursor, b: u8) -> bool {
    if cursor.curr_char() == b {
        unsafe { cursor.advance(1); }
        true
    } else { false }
}

#[inline]
pub fn peek_keyword(cursor: &mut Cursor, kw: &[u8]) -> bool {
    if !cursor.peek_bytes(kw) { return false; }
    let rest = cursor.as_slice();
    if rest.len() > kw.len() {
        let next_b = rest[kw.len()];
        !is_ident_part(next_b)
    } else {
        true
    }
}

pub fn peek_version(cursor: &mut Cursor, _tok: &u8) -> bool {
    let slice = cursor.as_slice();
    slice.get(1).map(|b| (unsafe { *DIGIT_LUT.get_unchecked(*b as usize) } != 0xFF)).unwrap_or(false)
}

pub fn eat_terminator<A: ScannerAlgo>(cursor: &mut Cursor, tok: u8, algo: &A) -> Result<()> {
    skip_ws(cursor, algo);
    if eat_byte(cursor, tok) { Ok(()) } else { bail!("Exp term") }
}

#[inline(always)]
pub fn fast_check_type_sep<A: ScannerAlgo>(cursor: &mut Cursor, algo: &A) -> bool {
    unsafe {
        let mut ptr = cursor.ptr;
        let end = cursor.end;
        if ptr < end && *ptr == TOK_SPACE { ptr = ptr.add(1); }
        while ptr < end && unsafe { *CHAR_PROPS.get_unchecked(*ptr as usize) & T_WS != 0 } { ptr = ptr.add(1); }
        
        if ptr < end && *ptr == TOK_TYPE_SEP {
            cursor.ptr = ptr.add(1);
            return true;
        }
        false
    }
}



#[inline(always)]
pub fn arena_put_int_val<'bump, 'a, S: DataStorage<'a>>(arena: &mut LidrArena<'bump, 'a, S>, val: IntVal, span: Range) -> ValId {
    let (tag, data) = match val {
        IntVal::I64(v) => (TAG_I64, v as u64),
        IntVal::U64(v) => (TAG_U64, v),
        IntVal::Isize(v) => (TAG_ISIZE, v as usize as u64),
        IntVal::Usize(v) => (TAG_USIZE, v as u64),
        IntVal::I32(v) => (TAG_I32, v as u32 as u64),
        IntVal::U32(v) => (TAG_U32, v as u64),
        IntVal::I16(v) => (TAG_I16, v as u16 as u64),
        IntVal::U16(v) => (TAG_U16, v as u64),
        IntVal::I8(v)  => (TAG_I8, v as u8 as u64),
        IntVal::U8(v)  => (TAG_U8, v as u64),
        IntVal::I128(_) | IntVal::U128(_) => {
            let idx = arena.put_int(val);
            (TAG_EXTENDED_INT, idx.0 as u64)
        }
    };
    arena.add_val(tag, data, span)
}

#[inline(always)]
pub fn arena_put_float_val<'bump, 'a, S: DataStorage<'a>>(arena: &mut LidrArena<'bump, 'a, S>, val: FloatVal, span: Range) -> ValId {
    let (tag, data) = match val {
        FloatVal::F64(v) => (TAG_F64, v.to_bits()),
        FloatVal::Fsize(v) => (TAG_F64, v.to_bits()),
        FloatVal::F32(v) => (TAG_F32, v.to_bits() as u64),
        FloatVal::F16(v) => (TAG_F16, v.to_bits() as u64),
        FloatVal::F8(v)  => (TAG_F8, v.bits as u64),
        FloatVal::F128(_) => {
            let idx = arena.put_float(val);
            (TAG_EXTENDED_FLOAT, idx.0 as u64)
        }
    };
    arena.add_val(tag, data, span)
}

#[inline(always)]
pub fn get_val_as_bytes<'bump, 'a, S: DataStorage<'a>>(arena: &LidrArena<'bump, 'a, S>, id: ValId) -> Option<&'a [u8]> {
    let idx = id.0 as usize;
    unsafe {
        if idx >= arena.val_tags.len() { return None; }
        let tag = *arena.val_tags.get_unchecked(idx);
        let data = *arena.val_data.get_unchecked(idx) as usize;

        match tag {
            TAG_STR | TAG_HASH | TAG_ENV => {
                arena.get_bytes(StrId(data as u32))
            },
            TAG_REF => {
                if data >= arena.ref_ranges.len() { return None; }
                let Range{start, len} = *arena.ref_ranges.get_unchecked(data);
                if len == 1 {
                    let s_idx = start as usize;
                    if s_idx < arena.ref_data.len() {
                        let str_id = *arena.ref_data.get_unchecked(s_idx);
                        arena.get_bytes(str_id)
                    } else { None }
                } else { None }
            },
            _ => None
        }
    }
}

#[inline(always)]
pub fn get_val_as_str_unsafe<'bump, 'a, S: DataStorage<'a>>(
    arena: &LidrArena<'bump, 'a, S>, 
    id: ValId
) -> Option<&'a str> {
    get_val_as_bytes(arena, id).map(|b| unsafe { std::str::from_utf8_unchecked(b) })
}


mk_getter! {
    fn get_val_as_ver(TAG_VER) -> crate::gnosis::version::SemVer, get_version;
    fn get_val_as_path(TAG_PATH) -> crate::gnosis::path::FsPath, get_path;
    fn get_val_as_secret(TAG_SECRET) -> crate::gnosis::secret::SecretVal, get_secret;
    fn get_val_as_raw_int(TAG_EXTENDED_INT) -> crate::gnosis::num::IntVal, get_int;
    fn get_val_as_raw_float(TAG_EXTENDED_FLOAT) -> crate::gnosis::num::FloatVal, get_float;
}


mk_getter! {
    fn get_val_as_hash(TAG_HASH) -> HashDigest, get_bytes map |s| {
        Some(HashDigest::from_slice(s))
    };
}

#[inline(always)]
pub fn is_term_start(b: u8) -> bool {
    match b {
        b'a'..=b'z' | b'A'..=b'Z' | b'_' |       
        b'0'..=b'9' |                            
        b'-' | b'+' |                            
        TOK_QUOTE_D | TOK_QUOTE_S |              
        TOK_MACRO_CALL | TOK_ENV | TOK_HASH |    
        TOK_MACRO_DEF => true,                   
        _ => false
    }
}

#[inline(always)]
pub fn is_key<'bump, 'a, S: DataStorage<'a>>(
    arena: &LidrArena<'bump, 'a, S>,
    idx: u32, 
    target: &[u8]
) -> bool {
    arena.get_bytes(StrId(idx)).map_or(false, |b| b == target)
}

#[inline(always)]
pub fn scan_version_str<'a>(cursor: &mut Cursor<'a>) -> Result<&'a str> {
    let start = *cursor;
    
    
    let c = cursor.curr_char();
    if c == b'v' || c == b'V' {
        unsafe { cursor.advance(1); }
    }

    let mut has_digits = false;
    
    unsafe {
        let mut ptr = cursor.ptr;
        let end = cursor.end;
        
        while ptr < end {
            let b = *ptr;
            
            if b >= b'0' && b <= b'9' {
                has_digits = true;
                ptr = ptr.add(1);
            } else if b == b'.' || b == b'-' || (b >= b'a' && b <= b'z') || (b >= b'A' && b <= b'Z') {
                ptr = ptr.add(1);
            } else {
                break;
            }
        }
        cursor.ptr = ptr;
    }

    if !has_digits {
        bail!("Invalid version format: missing digits");
    }

    Ok(cursor.slice_from(start))
}
