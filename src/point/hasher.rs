use crate::gnosis::gets::HashId;
use crate::gnosis::hash::sugar::Hashable;
use crate::point::gets::syntax::{LidrArena, Range, StrId, PathId, SecretId, VerId};
use crate::point::gets::constants::*;
use crate::point::gets::data::DataStorage;
use crate::gnosis::hash::{DefaultHasher, HashDigest, HashEngine};


#[inline(always)]
pub fn dispatch_hash_update<'bump, 'a, S: DataStorage<'a>>(
    arena: &LidrArena<'bump, 'a, S>,
    tag: u8,
    idx: usize,
    hasher: &mut DefaultHasher,
) {
    
    if tag < 0x40 {
        return h_primitive(arena, idx, hasher);
    }

    match tag {
        TAG_STR | TAG_ENV | TAG_HASH => h_str(arena, idx, hasher),
        TAG_VER => h_ver(arena, idx, hasher),
        TAG_PATH => h_path(arena, idx, hasher),
        TAG_SECRET => h_secret(arena, idx, hasher),
        TAG_REF => h_ref(arena, idx, hasher),
        
        TAG_BLOCK => h_block(arena, idx, hasher),
        TAG_LIST => h_list(arena, idx, hasher),
        TAG_COMP => h_comp(arena, idx, hasher),
        TAG_MACRO_CALL => h_macro_call(arena, idx, hasher),
        
        STMT_DEF => h_def(arena, idx, hasher),
        STMT_LIST => h_list_stmt(arena, idx, hasher),
        STMT_REL => h_rel(arena, idx, hasher),
        STMT_MACRO => h_macro_def(arena, idx, hasher),
        
        _ => h_noop(arena, idx, hasher),
    }
}



fn h_noop<'bump, 'a, S: DataStorage<'a>>(_: &LidrArena<'bump, 'a, S>, _: usize, _: &mut DefaultHasher) {}

fn h_primitive<'bump, 'a, S: DataStorage<'a>>(arena: &LidrArena<'bump, 'a, S>, idx: usize, h: &mut DefaultHasher) {
    let tag = arena.val_tags[idx];
    let data = arena.val_data[idx];
    tag.hash(h);
    data.hash(h);
}

fn h_str<'bump, 'a, S: DataStorage<'a>>(arena: &LidrArena<'bump, 'a, S>, idx: usize, h: &mut DefaultHasher) {
    h.update(&[arena.val_tags[idx]]);
    let data = arena.val_data[idx] as u32;
    if let Some(bytes) = arena.get_bytes(StrId(data)) {
        h.update(bytes);
    }
}

fn h_ver<'bump, 'a, S: DataStorage<'a>>(arena: &LidrArena<'bump, 'a, S>, idx: usize, h: &mut DefaultHasher) {
    arena.val_tags[idx].hash(h);
    let data = arena.val_data[idx] as u32;
    if let Some(v) = arena.get_version(VerId(data)) {
        v.to_string().hash(h);
    }
}

fn h_path<'bump, 'a, S: DataStorage<'a>>(arena: &LidrArena<'bump, 'a, S>, idx: usize, h: &mut DefaultHasher) {
    arena.val_tags[idx].hash(h);
    let data = arena.val_data[idx] as u32;
    if let Some(p) = arena.get_path(PathId(data)) {
        p.to_string().hash(h);
    }
}

fn h_secret<'bump, 'a, S: DataStorage<'a>>(arena: &LidrArena<'bump, 'a, S>, idx: usize, h: &mut DefaultHasher) {
    arena.val_tags[idx].hash(h);
    let data = arena.val_data[idx] as u32;
    if let Some(s) = arena.get_secret(SecretId(data)) {
        s.expose().hash(h);
    }
}

fn h_ref<'bump, 'a, S: DataStorage<'a>>(arena: &LidrArena<'bump, 'a, S>, idx: usize, h: &mut DefaultHasher) {
    h.update(&[arena.val_tags[idx]]);
    let data = arena.val_data[idx] as usize;
    if let Some(&Range{start, len}) = arena.ref_ranges.get(data) {
        for k in 0..len {
            let str_id = unsafe { *arena.ref_data.get_unchecked((start + k) as usize) };
            if let Some(bytes) = arena.get_bytes(str_id) {
                h.update(bytes);
            }
            h.update(PFX_REF_SEP);
        }
    }
}

fn h_block<'bump, 'a, S: DataStorage<'a>>(arena: &LidrArena<'bump, 'a, S>, idx: usize, h: &mut DefaultHasher) {
    h.update(PFX_BLOCK);
    let data = arena.val_data[idx] as usize;
    if let Some(&Range{start, len}) = arena.block_ranges.get(data) {
        for k in 0..len {
             let stmt_id = arena.block_data[(start + k) as usize];
             let (kind, r_idx_u32) = arena.get_stmt_info(stmt_id);
             let r_idx = r_idx_u32 as usize;
             
             let child_hash_id = match kind {
                 STMT_DEF => *arena.def_hashes.get(r_idx).unwrap_or(&HashId(0)),
                 STMT_LIST => *arena.list_hashes.get(r_idx).unwrap_or(&HashId(0)),
                 STMT_REL => *arena.rel_hashes.get(r_idx).unwrap_or(&HashId(0)),
                 STMT_MACRO => *arena.macro_hashes.get(r_idx).unwrap_or(&HashId(0)),
                 _ => HashId(0)
             };
             if let Some(d) = arena.resolve_hash(child_hash_id) {
                 h.update(d.as_bytes());
             } else {
                 h.update(&[BYTE_MISSING]);
             }
        }
    }
}

fn h_def<'bump, 'a, S: DataStorage<'a>>(arena: &LidrArena<'bump, 'a, S>, idx: usize, h: &mut DefaultHasher) {
    h.update(PFX_DEF);
    if let Some(s) = arena.get_bytes(arena.def_keys[idx]) { h.update(s); }
    
    let t_idx = arena.def_types[idx];
    if t_idx.0 != 0 { 
        if let Some(s) = arena.get_bytes(t_idx) { h.update(s); } 
    }
    
    arena.def_flags[idx].hash(h); 
    
    let body_val = arena.def_bodies[idx];
    let v_idx = body_val.0 as usize;
    let tag = arena.val_tags[v_idx];
    let data = arena.val_data[v_idx];

    h.update(&[tag]);
    match tag {
        TAG_BLOCK => {
            let b_idx = data as usize;
            if let Some(bh) = arena.resolve_hash(arena.block_hashes[b_idx]) { h.update(bh.as_bytes()); }
        },
        TAG_LIST => {
            let l_idx = data as usize;
            if let Some(lh) = arena.resolve_hash(arena.list_hashes[l_idx]) { h.update(lh.as_bytes()); }
        },
        TAG_COMP | TAG_MACRO_CALL | TAG_REF => { 
            let mut temp = DefaultHasher::default();
            dispatch_hash_update(arena, tag, v_idx, &mut temp);
            h.update(temp.finalize_reset().as_bytes());
        }, 
        TAG_STR | TAG_ENV | TAG_HASH => { 
            if let Some(s) = arena.get_bytes(StrId(data as u32)) { h.update(s); } 
        },
        TAG_PATH => { 
            if let Some(p) = arena.get_path(PathId(data as u32)) { p.to_string().hash(h); } 
        },
        TAG_VER => { 
            if let Some(v) = arena.get_version(VerId(data as u32)) { v.to_string().hash(h); } 
        },
        TAG_SECRET => {
            if let Some(s) = arena.get_secret(SecretId(data as u32)) {
                s.expose().hash(h);
            }
        },
        _ => data.hash(h),
    }
}

fn h_comp<'bump, 'a, S: DataStorage<'a>>(arena: &LidrArena<'bump, 'a, S>, idx: usize, h: &mut DefaultHasher) {
    h.update(PFX_COMP);
    let comp_idx = arena.val_data[idx] as usize; 
    if let Some(&Range{start, len}) = arena.comp_ranges.get(comp_idx) {
        let ops_start = start - comp_idx as u32;
        for k in 0..len {
            let term_id = arena.comp_terms_data[(start + k) as usize];
            let t_idx = term_id.0 as usize;
            let tag = arena.val_tags[t_idx];
            
            let mut temp = DefaultHasher::default();
            dispatch_hash_update(arena, tag, t_idx, &mut temp);
            h.update(temp.finalize_reset().as_bytes());

            if k > 0 {
                let op_idx = (ops_start + k - 1) as usize;
                if let Some(op) = arena.comp_ops_data.get(op_idx) { h.update(&[op.0]); }
                else { h.update(&[BYTE_MISSING]); }
            }
        }
    }
}

fn h_list_stmt<'bump, 'a, S: DataStorage<'a>>(arena: &LidrArena<'bump, 'a, S>, idx: usize, h: &mut DefaultHasher) {
    h.update(PFX_LIST_STMT);
    let key_idx = arena.list_keys[idx];
    if let Some(s) = arena.get_bytes(key_idx) { h.update(s); }
    let Range{start, len} = arena.list_ranges[idx];
    for k in 0..len {
        let item_id = arena.list_data[(start + k) as usize];
        let i_idx = item_id.0 as usize;
        let tag = arena.val_tags[i_idx];
        let d = arena.val_data[i_idx];
        h.update(&[tag]);
        match tag {
            TAG_STR => { if let Some(s) = arena.get_bytes(StrId(d as u32)) { h.update(s); } },
            TAG_BLOCK => { if let Some(bh) = arena.resolve_hash(arena.block_hashes[d as usize]) { h.update(bh.as_bytes()); } },
            _ => d.hash(h), 
        }
    }
}

fn h_macro_call<'bump, 'a, S: DataStorage<'a>>(arena: &LidrArena<'bump, 'a, S>, idx: usize, h: &mut DefaultHasher) {
    h.update(PFX_CALL);
    let data_idx = arena.val_data[idx] as usize;
    
    if data_idx < arena.call_names.len() {
        let name_idx = arena.call_names[data_idx];
        if let Some(s) = arena.get_bytes(name_idx) { h.update(s); }
        
        let Range{start, len} = arena.call_ranges[data_idx];
        
        for k in 0..len {
            let arg_id = arena.call_args_data[(start + k) as usize];
            let a_idx = arg_id.0 as usize;
            let mut temp = DefaultHasher::default();
            dispatch_hash_update(arena, arena.val_tags[a_idx], a_idx, &mut temp);
            h.update(temp.finalize_reset().as_bytes());
        }
    }
}

fn h_list<'bump, 'a, S: DataStorage<'a>>(arena: &LidrArena<'bump, 'a, S>, idx: usize, h: &mut DefaultHasher) {
    h.update(PFX_LIST_VAL);
    let data = arena.val_data[idx] as usize;
    if let Some(&Range{start, len}) = arena.list_ranges.get(data) {
        for k in 0..len {
            let item_id = arena.list_data[(start + k) as usize];
            let i_idx = item_id.0 as usize;
            
            let mut temp = DefaultHasher::default();
            dispatch_hash_update(arena, arena.val_tags[i_idx], i_idx, &mut temp);
            h.update(temp.finalize_reset().as_bytes());
        }
    }
}

fn h_rel<'bump, 'a, S: DataStorage<'a>>(arena: &LidrArena<'bump, 'a, S>, idx: usize, h: &mut DefaultHasher) {
    h.update(PFX_REL);
    let l_id = arena.rel_lefts[idx];
    let r_id = arena.rel_rights[idx];
    let op = arena.rel_ops[idx];
    
    let mut temp = DefaultHasher::default();
    dispatch_hash_update(arena, arena.val_tags[l_id.0 as usize], l_id.0 as usize, &mut temp);
    h.update(temp.finalize_reset().as_bytes());

    op.hash(h);

    temp.reset();
    dispatch_hash_update(arena, arena.val_tags[r_id.0 as usize], r_id.0 as usize, &mut temp);
    h.update(temp.finalize_reset().as_bytes());
}

fn h_macro_def<'bump, 'a, S: DataStorage<'a>>(arena: &LidrArena<'bump, 'a, S>, idx: usize, h: &mut DefaultHasher) {
    h.update(PFX_MACRO);
    let name_idx = arena.macro_names[idx];
    if let Some(s) = arena.get_bytes(name_idx) { h.update(s); }
    
    let Range{start, len} = arena.macro_args_ranges[idx];
    for k in 0..len {
        let (aname, atype) = arena.macro_args_data[(start + k) as usize];
        if let Some(s) = arena.get_bytes(aname) { h.update(s); }
        if atype != StrId::NONE {
            if let Some(s) = arena.get_bytes(atype) { h.update(s); }
        }
    }
    
    let ret_type_id = arena.macro_ret_types[idx];
    if ret_type_id != StrId::NONE {
        h.update(PFX_ARROW); 
        if let Some(s) = arena.get_bytes(ret_type_id) { h.update(s); } 
    } else {
        h.update(&[BYTE_NULL]); 
    }
    
    let body_id = arena.macro_bodies[idx];
    if let Some(bh) = arena.resolve_hash(arena.block_hashes[body_id.0 as usize]) {
        h.update(bh.as_bytes());
    }
}




#[inline(always)]
pub fn dispatch_hash<'bump, 'a, S: DataStorage<'a>>(
    arena: &LidrArena<'bump, 'a, S>,
    tag: u8,
    idx: usize,
    hasher_stack: &mut Vec<DefaultHasher> 
) -> HashDigest {
    
    let mut temp_hasher = hasher_stack.pop().unwrap_or_default();
    dispatch_hash_update(arena, tag, idx, &mut temp_hasher);
    let digest = temp_hasher.finalize_reset();
    hasher_stack.push(temp_hasher); 
    digest
}
