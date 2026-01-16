use crate::gnosis::prelude::*;
use crate::gnosis::num::f16;
use crate::gnosis::sys::fmt::{self, Debug};



pub type Fsize = f64; 

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum F8Kind {
    E4M3, 
    E5M2, 
}



#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[repr(C)]
pub struct F8 {
    pub bits: u8,
    pub kind: F8Kind,
}

impl F8 {
    #[inline(always)]
    pub fn new(bits: u8, kind: F8Kind) -> Self {
        Self { bits, kind }
    }

    
    
    pub fn to_f32(self) -> f32 {
        let u = self.bits;
        match self.kind {
            F8Kind::E5M2 => {
                
                
                
                let sign = (u & 0x80) as u32;
                let exp = (u & 0x7C) as u32 >> 2;
                let mant = (u & 0x03) as u32;

                
                if exp == 0 {
                    if mant == 0 { return if sign > 0 { -0.0 } else { 0.0 }; }
                    
                    return if sign > 0 { -0.0 } else { 0.0 };
                }
                if exp == 0x1F {
                    
                    return if mant == 0 {
                        if sign > 0 { f32::NEG_INFINITY } else { f32::INFINITY }
                    } else {
                        f32::NAN
                    };
                }

                
                let new_exp = exp + 112;
                
                let new_mant = mant << 21;

                let bits = (sign << 24) | (new_exp << 23) | new_mant;
                f32::from_bits(bits)
            },
            F8Kind::E4M3 => {
                
                
                
                if u == 0x7F { return f32::NAN; }
                
                let sign = (u & 0x80) as u32;
                let exp = (u & 0x78) as u32 >> 3;
                let mant = (u & 0x07) as u32;

                if exp == 0 {
                    if mant == 0 { return if sign > 0 { -0.0 } else { 0.0 }; }
                    
                    
                    
                    
                    let factor = (2.0f32).powi(-6 - 3); 
                    return (if sign > 0 { -1.0 } else { 1.0 }) * (mant as f32) * factor;
                }

                
                let new_exp = exp + 120;
                let new_mant = mant << 20; 

                let bits = (sign << 24) | (new_exp << 23) | new_mant;
                f32::from_bits(bits)
            }
        }
    }

    
    
    pub fn from_f32(val: f32, kind: F8Kind) -> Self {
        let f_bits = val.to_bits();
        let sign = (f_bits >> 31) & 1;
        let exp_f32 = (f_bits >> 23) & 0xFF;
        let mant_f32 = f_bits & 0x7FFFFF;

        
        if exp_f32 == 0xFF {
            match kind {
                F8Kind::E5M2 => { 
                    let res = (sign << 7) | 0x7C | (if mant_f32 != 0 { 0x01 } else { 0x00 }); 
                    return F8 { bits: res as u8, kind };
                }
                F8Kind::E4M3 => { 
                    return F8 { bits: 0x7F, kind }; 
                }
            }
        }

        match kind {
            F8Kind::E5M2 => {
                
                let exp_signed = (exp_f32 as i32) - 127 + 15;
                
                if exp_signed >= 31 { 
                    return F8 { bits: ((sign << 7) | 0x7C) as u8, kind }; 
                }
                if exp_signed <= 0 { 
                    return F8 { bits: (sign << 7) as u8, kind }; 
                }

                
                let mant_extracted = mant_f32 >> 21; 
                let round_bit = (mant_f32 >> 20) & 1;
                
                let mut res = ((sign as u8) << 7) | ((exp_signed as u8) << 2) | (mant_extracted as u8);
                
                
                if round_bit == 1 { res += 1; }
                
                F8 { bits: res, kind }
            },
            F8Kind::E4M3 => {
                
                let exp_signed = (exp_f32 as i32) - 127 + 7;
                
                if exp_signed >= 16 { 
                    return F8 { bits: ((sign << 7) | 0x7E) as u8, kind }; 
                }
                if exp_signed <= 0 { 
                     return F8 { bits: (sign << 7) as u8, kind };
                }

                
                let mant_extracted = mant_f32 >> 20;
                
                let round_bit = (mant_f32 >> 19) & 1;

                let mut res = ((sign as u8) << 7) | ((exp_signed as u8) << 3) | (mant_extracted as u8);
                if round_bit == 1 { res += 1; } 

                F8 { bits: res, kind }
            }
        }
    }
}

impl fmt::Debug for F8 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "F8({:?}, val={:.4})", self.kind, self.to_f32())
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[repr(C, align(16))] 
pub struct F128(pub u128); 

impl F128 {
    
    const SIGN_MASK: u128 = 1 << 127;
    const EXP_MASK: u128  = ((1 << 15) - 1) << 112;
    const MANT_MASK: u128 = (1 << 112) - 1;
    
    const F64_BIAS: i32 = 1023;
    const F128_BIAS: i32 = 16383;

    pub const ZERO: Self = Self(0);
    pub const NEG_ZERO: Self = Self(1 << 127);
    pub const INFINITY: Self = Self(Self::EXP_MASK);
    pub const NEG_INFINITY: Self = Self(Self::SIGN_MASK | Self::EXP_MASK);
    pub const NAN: Self = Self(Self::EXP_MASK | (1 << 111)); 

    
    #[inline(always)]
    pub const fn from_bits(bits: u128) -> Self {
        Self(bits)
    }

    
    #[inline(always)]
    pub const fn to_bits(self) -> u128 {
        self.0
    }

    
    
    pub fn from_f64(v: f64) -> Self {
        let bits = v.to_bits();
        
        
        let sign = (bits >> 63) & 1;
        let exp_f64 = (bits >> 52) & 0x7FF;
        let mant_f64 = bits & 0xFFFFFFFFFFFFF;

        if exp_f64 == 0x7FF {
            
            if mant_f64 == 0 {
                return if sign == 0 { Self::INFINITY } else { Self::NEG_INFINITY };
            } else {
                return Self::NAN; 
            }
        }

        if exp_f64 == 0 {
            
            if mant_f64 == 0 {
                return if sign == 0 { Self::ZERO } else { Self::NEG_ZERO };
            }
            
            
            return if sign == 0 { Self::ZERO } else { Self::NEG_ZERO };
        }

        
        
        let exp_f128 = (exp_f64 as i32 - Self::F64_BIAS + Self::F128_BIAS) as u128;
        
        
        
        let mant_f128 = (mant_f64 as u128) << 60;

        
        let result = ((sign as u128) << 127) | (exp_f128 << 112) | mant_f128;
        Self(result)
    }

    
    pub fn to_f64(self) -> f64 {
        let bits = self.0;
        let sign = (bits >> 127) & 1;
        let exp_f128 = (bits >> 112) & 0x7FFF;
        let mant_f128 = bits & Self::MANT_MASK;

        
        if exp_f128 == 0x7FFF {
            if mant_f128 == 0 {
                return if sign == 0 { f64::INFINITY } else { f64::NEG_INFINITY };
            }
            return f64::NAN;
        }
        
        if exp_f128 == 0 {
             return if sign == 0 { 0.0 } else { -0.0 };
        }

        
        let exp_signed = (exp_f128 as i32) - Self::F128_BIAS + Self::F64_BIAS;

        
        if exp_signed >= 0x7FF {
            return if sign == 0 { f64::INFINITY } else { f64::NEG_INFINITY };
        }
        if exp_signed <= 0 {
             return if sign == 0 { 0.0 } else { -0.0 }; 
        }

        
        let mant_f64 = (mant_f128 >> 60) as u64;
        
        let res_bits = ((sign as u64) << 63) | ((exp_signed as u64) << 52) | mant_f64;
        f64::from_bits(res_bits)
    }

    
    
}

impl fmt::Debug for F128 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        
        write!(f, "F128({:#034x} ~ {:.4e})", self.0, self.to_f64())
    }
}



impl PartialEq for F128 {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}



#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FloatVal {
    Fsize(Fsize), 
    F64(f64),
    F32(f32),
    F16(f16),
    F8(F8),
    F128(F128),
}

impl fmt::Display for FloatVal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FloatVal::Fsize(v) => write!(f, "{}sz", v),
            FloatVal::F64(v) => write!(f, "{}", v),
            FloatVal::F32(v) => write!(f, "{}", v),
            FloatVal::F16(v) => write!(f, "{}", v),
            FloatVal::F8(v) => write!(f, "{:.4}_f8", v.to_f32()),
            FloatVal::F128(_) => write!(f, "f128(...)"),
        }
    }
}
