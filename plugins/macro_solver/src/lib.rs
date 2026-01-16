
const TAG_STR: u32 = 0x40;
const TAG_MACRO_CALL: u32 = 0x62;

#[link(wasm_import_module = "lidr_env")]
unsafe extern "C" {
    fn get_arena_size() -> u32;
    fn get_tag(id: u32) -> u32;
    fn get_data(id: u32) -> u64;
    
    
    fn get_call_info(call_idx: u32, out_count_ptr: u32) -> u64; 
    fn get_call_arg(call_idx: u32, arg_idx: u32) -> u32;
    
    
    fn get_str_len(pool_idx: u32) -> u32;
    fn read_str(pool_idx: u32, ptr: u32);
    fn create_str(ptr: u32, len: u32) -> u64;
    
    
    fn set_val(id: u32, tag: u32, data: u64);
    fn log(ptr: u32, len: u32);
}


fn console_log(s: &str) {
    unsafe { log(s.as_ptr() as u32, s.len() as u32) };
}

fn get_string_content(pool_idx: u32) -> Vec<u8> {
    unsafe {
        let len = get_str_len(pool_idx);
        let mut buf = vec![0u8; len as usize];
        read_str(pool_idx, buf.as_mut_ptr() as u32);
        buf
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn transform() {
    let size = unsafe { get_arena_size() };
    console_log(&format!("[MACRO] Scanning {} nodes...", size));

    for id in 0..size {
        let tag = unsafe { get_tag(id) };
        
        if tag == TAG_MACRO_CALL {
            let call_idx = unsafe { get_data(id) } as u32;
            
            let mut arg_count: u32 = 0;
            
            let name_str_idx = unsafe { 
                get_call_info(call_idx, &mut arg_count as *mut u32 as u32) 
            };
            
            let name_bytes = get_string_content(name_str_idx as u32);
            
            
            
            if name_bytes == b"build_connection_string" || name_bytes == b"concat" {
                
                
                
                let mut result = String::new();
                let mut valid = true;

                for i in 0..arg_count {
                    let val_id = unsafe { get_call_arg(call_idx, i) };
                    let val_tag = unsafe { get_tag(val_id) };
                    
                    if val_tag == TAG_STR {
                        let str_pool_idx = unsafe { get_data(val_id) } as u32;
                        let bytes = get_string_content(str_pool_idx);
                        if let Ok(s) = std::str::from_utf8(&bytes) {
                            result.push_str(s);
                        }
                    } else {
                        
                        
                        valid = false;
                        break;
                    }
                }

                if valid {
                    
                    let new_str_idx = unsafe { 
                        create_str(result.as_ptr() as u32, result.len() as u32) 
                    };

                    
                    
                    unsafe { set_val(id, TAG_STR, new_str_idx) };
                    
                    console_log(&format!("[MACRO] Expanded to: '{}'", result));
                }
            }
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn validate() {}
