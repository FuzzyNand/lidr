use crate::gnosis::bump::{Bump, BumpVec};
use std::hash::{Hash, Hasher};
use crate::gnosis::hash::DefaultHasher; 

#[derive(Debug)]
pub struct BumpMap<'b, K, V> {
    
    
    
    table: BumpVec<'b, Option<(K, V)>>,
    len: usize,
}

impl<'b, K: Clone + Eq + Hash, V: Clone> BumpMap<'b, K, V> {
    pub fn with_capacity_in(capacity: usize, bump: &'b Bump) -> Self {
        
        let cap = capacity.next_power_of_two().max(16);
        let mut table = BumpVec::with_capacity_in(cap, bump);
        
        
        for _ in 0..cap {
            table.push(None);
        }

        Self { table, len: 0 }
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if self.len >= self.table.len() / 2 {
            
            
            
            
            panic!("BumpMap full! Allocate more initial capacity.");
        }

        let mut idx = self.hash_idx(&key);
        let cap = self.table.len();

        
        loop {
            match &mut self.table[idx] {
                Some((k, v)) => {
                    if *k == key {
                        let old = v.clone();
                        *v = value;
                        return Some(old);
                    }
                },
                None => {
                    self.table[idx] = Some((key, value));
                    self.len += 1;
                    return None;
                }
            }
            idx = (idx + 1) & (cap - 1);
        }
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        let mut idx = self.hash_idx(key);
        let cap = self.table.len();

        loop {
            match &self.table[idx] {
                Some((k, v)) => {
                    if k == key { return Some(v); }
                },
                None => return None,
            }
            idx = (idx + 1) & (cap - 1);
        }
    }

    fn hash_idx(&self, key: &K) -> usize {
        let mut hasher = DefaultHasher::default(); 
        key.hash(&mut hasher);
        
        (hasher.finish() as usize) & (self.table.len() - 1)
    }

    pub fn len(&self) -> usize { self.len }
    pub fn clear(&mut self) {
        for slot in self.table.iter_mut() {
            *slot = None;
        }
        self.len = 0;
    }
}


use serde::{Serialize, Serializer};
impl<'b, K: Serialize, V: Serialize> Serialize for BumpMap<'b, K, V> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where S: Serializer {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(Some(self.len))?;
        for slot in self.table.iter() {
            if let Some((k, v)) = slot {
                map.serialize_entry(k, v)?;
            }
        }
        map.end()
    }
}
