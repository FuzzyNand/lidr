use serde::Serialize;
use serde_json::{Map, Value};


use crate::gnosis::prelude::*;
use crate::gnosis::hash::{HashDigest, HashFactory};




pub struct Canonical;

impl Canonical {
    
    pub fn to_bytes<T: Serialize>(value: &T) -> Result<Vec<u8>> {
        
        let val = serde_json::to_value(value).into_diagnostic()?;

        
        let normalized = Self::normalize(val);

        
        serde_json::to_vec(&normalized).into_diagnostic()
    }

    
    pub fn hash<T: Serialize>(value: &T) -> Result<HashDigest> {
        let bytes = Self::to_bytes(value)?;
        
        Ok(HashFactory::default().hash_bytes(&bytes))
    }

    
    
    fn normalize(v: Value) -> Value {
        match v {
            Value::Object(map) => {
                
                
                let mut entries: Vec<(String, Value)> = map.into_iter().collect();
                entries.sort_unstable_by(|a, b| a.0.cmp(&b.0));

                let mut new_map = Map::with_capacity(entries.len());
                for (k, val) in entries {
                    new_map.insert(k, Self::normalize(val));
                }
                
                Value::Object(new_map)
            },
            Value::Array(vec) => {
                
                Value::Array(vec.into_iter().map(Self::normalize).collect())
            },
            
            other => other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;
    use std::collections::HashMap;

    #[derive(Serialize, Deserialize, Debug)]
    struct ChaosStruct {
        z_end: i32,
        a_start: i32,
        
        data: HashMap<String, String>,
    }

    #[test]
    fn test_canonical_ordering() {
        let mut map = HashMap::new();
        map.insert("bravo".into(), "2".into());
        map.insert("alpha".into(), "1".into());

        let s1 = ChaosStruct { z_end: 10, a_start: 20, data: map.clone() };
        
        
        let bytes = Canonical::to_bytes(&s1).unwrap();
        let json_str = String::from_utf8(bytes).unwrap();

        
        
        let expected = r#"{"a_start":20,"data":{"alpha":"1","bravo":"2"},"z_end":10}"#;
        
        assert_eq!(json_str, expected, "JSON keys must be sorted alphabetically!");
    }
}
