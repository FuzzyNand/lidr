use cache_size::{cache_line_size, l2_cache_size, l3_cache_size, CacheType};

pub fn simd_parser_threshold() -> usize {
    l3_cache_size().unwrap_or(32 * 1024 * 1024)
}

pub fn get_l3_size_bytes() -> usize {
    l3_cache_size().unwrap_or(32 * 1024 * 1024)
}

pub fn get_optimal_batch_size() -> usize {
    let l3 = get_l3_size_bytes();
    (l3 as f64 * 0.4) as usize
}

pub fn get_actual_cache_line() -> usize {
    
    
    cache_line_size(1, CacheType::Data).unwrap_or(64)
}

pub fn calculate_chunk_size(total_len: usize, n_threads: usize) -> usize {
    
    let l2_raw = l2_cache_size().unwrap_or(512 * 1024);
    
    
    let l2_limit = (l2_raw as f64 * 0.9) as usize; 

    
    let default_chunk = total_len / n_threads;

    
    
    
    
    
    let optimal_size = default_chunk.min(l2_limit);

    
    
    optimal_size.max(1024 * 1024)
}

pub fn get_target_arena_size(multiplier: usize) -> usize {
    let l3_bytes = l3_cache_size().unwrap_or(64 * 1024 * 1024);
    let total = l3_bytes * multiplier;
    
    
    let page_size = 4096;
    let aligned = (total + page_size - 1) & !(page_size - 1);

    aligned
}

pub fn get_hot_chunk_size() -> usize {
    let l3 = l3_cache_size().unwrap_or(32 * 1024 * 1024); 
    let num_threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    
    
    
    
    
    
    
    
    
    l3 
}


pub fn get_write_buffer_size() -> usize {
    
    64 * 1024
}
