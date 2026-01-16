use crate::gnosis::memchr::memchr;
use crate::point::gets::constants::TOK_TERMINATOR; 

#[derive(Debug, Clone, Copy)]
pub struct ChunkRange {
    pub start: usize,
    pub len: usize,
    pub id: usize, 
}

pub struct LidrSplitter<'a> {
    data: &'a [u8],
    position: usize,
    chunk_target_size: usize,
    chunk_counter: usize,
}

impl<'a> LidrSplitter<'a> {
    pub fn new(data: &'a [u8], target_size: usize) -> Self {
        Self {
            data,
            position: 0,
            chunk_target_size: target_size,
            chunk_counter: 0,
        }
    }
}

impl<'a> Iterator for LidrSplitter<'a> {
    type Item = ChunkRange;

    fn next(&mut self) -> Option<Self::Item> {
        if self.position >= self.data.len() {
            return None;
        }

        let start = self.position;
        let remaining = self.data.len() - start;
        
        
        let mut split_point = start + self.chunk_target_size;

        
        if split_point >= self.data.len() {
            
            split_point = self.data.len();
        } else {
            
            
            
            
            
            let search_window = &self.data[split_point..];
            if let Some(offset) = memchr(TOK_TERMINATOR, search_window) {
                split_point += offset + 1; 
            } else {
                
                split_point = self.data.len();
            }
        }

        let len = split_point - start;
        self.position = split_point;
        
        let chunk = ChunkRange {
            start,
            len,
            id: self.chunk_counter,
        };
        self.chunk_counter += 1;
        
        Some(chunk)
    }
}
