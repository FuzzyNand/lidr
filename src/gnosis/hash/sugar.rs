use super::traits::HashEngine;

pub trait Hashable {
    fn hash<H: HashEngine>(&self, engine: &mut H);
}



macro_rules! impl_hashable_num {
    ($($t:ty),*) => {
        $(
            impl Hashable for $t {
                #[inline(always)]
                fn hash<H: HashEngine>(&self, engine: &mut H) {
                    engine.update(&self.to_le_bytes());
                }
            }
        )*
    };
}

impl_hashable_num!(u8, u16, u32, u64, u128, i8, i16, i32, i64, i128, usize, isize, f32, f64);

impl Hashable for str {
    #[inline(always)]
    fn hash<H: HashEngine>(&self, engine: &mut H) {
        engine.update(self.as_bytes());
    }
}

impl Hashable for String {
    #[inline(always)]
    fn hash<H: HashEngine>(&self, engine: &mut H) {
        engine.update(self.as_bytes());
    }
}


impl<T: Hashable> Hashable for Option<T> {
    #[inline(always)]
    fn hash<H: HashEngine>(&self, engine: &mut H) {
        match self {
            Some(v) => {
                engine.update(&[1]); 
                v.hash(engine);
            },
            None => {
                engine.update(&[0]); 
            }
        }
    }
}
