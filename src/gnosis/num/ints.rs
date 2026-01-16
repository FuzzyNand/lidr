use crate::gnosis::{prelude::*, sys::fmt};


macro_rules! define_int_enum {
    ($($variant:ident($type:ty)),* $(,)?) => {
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        #[serde(untagged)]
        pub enum IntVal {
            $($variant($type),)*
        }

        impl IntVal {
            #[inline(always)]
            pub fn as_i64(&self) -> Option<i64> {
                match self {
                    $(IntVal::$variant(v) => (*v).try_into().ok(),)*
                }
            }
        }

        impl fmt::Display for IntVal {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                match self {
                    $(IntVal::$variant(v) => write!(f, "{}", v),)*
                }
            }
        }
    };
}


define_int_enum!(
    Isize(isize), Usize(usize),
    I64(i64), U64(u64),
    I32(i32), U32(u32),
    I128(i128), U128(u128),
    I16(i16), U16(u16),
    I8(i8), U8(u8)
);
