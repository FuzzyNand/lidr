pub mod traits;
pub mod algos;
pub mod service;
pub mod sugar;


pub use traits::{HashDigest, HashEngine};
pub use service::{HashFactory, HashType};

pub type DefaultHasher = algos::Blake3Stream;

pub use rustc_hash::{FxHashMap, FxHashSet};


pub type HashMap<K, V> = FxHashMap<K, V>;
pub type HashSet<T> = FxHashSet<T>;



#[inline(always)]
pub fn new_map<K, V>(capacity: usize) -> HashMap<K, V> {
    
    HashMap::with_capacity_and_hasher(capacity, Default::default())
}

#[inline(always)]
pub fn new_set<T>(capacity: usize) -> HashSet<T> {
    HashSet::with_capacity_and_hasher(capacity, Default::default())
}
