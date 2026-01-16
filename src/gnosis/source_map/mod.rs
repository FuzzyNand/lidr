

use crate::gnosis::prelude::*;
use crate::gnosis::memchr::memchr_iter; 

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceMap {
    
    line_starts: Vec<u32>,
    total_len: u32,
}

impl SourceMap {
    pub fn new(src: &str) -> Self {
        let mut line_starts = vec![0];
        
        for pos in memchr_iter(b'\n', src.as_bytes()) {
            line_starts.push((pos + 1) as u32);
        }
        Self {
            line_starts,
            total_len: src.len() as u32,
        }
    }

    
    pub fn lookup(&self, offset: u32) -> (u32, u32) {
        let offset = offset.min(self.total_len);
        
        
        match self.line_starts.binary_search(&offset) {
            Ok(idx) => (idx as u32 + 1, 1), 
            Err(idx) => {
                let line_idx = idx - 1;
                let line_start = self.line_starts[line_idx];
                let col = offset - line_start + 1;
                (line_idx as u32 + 1, col)
            }
        }
    }
}
