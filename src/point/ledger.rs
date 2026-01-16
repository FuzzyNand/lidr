use crate::gnosis::gets::*;
use crate::gnosis::hash::{HashDigest, HashFactory, HashMap};
use crate::point::check::service::CheckerBuilder;
use crate::point::gets::syntax::{LidrArena, ValId, NodeId, HashIdx, Range, GlobalLedger, ChunkId, LocalId};
use crate::point::gets::data::DataStorage;


impl<'bump> GlobalLedger<'bump> {
    
    
    
    pub fn intern_hash(&mut self, hash: HashDigest) -> HashIdx {
        if let Some(&idx) = self.lookup_hashes.get(&hash) {
            return idx;
        }
        
        let idx = HashIdx::new(self.pool_hashes.len());
        self.pool_hashes.push(hash);
        self.lookup_hashes.insert(hash, idx);
        
        idx
    }

    
    
    pub fn add_node(
        &mut self,
        name: HashDigest,
        type_hash: Option<HashDigest>,
        chunk: ChunkId,
        local: LocalId,
        kind: u8,
        flags: u8
    ) -> NodeId {
        let name_idx = self.intern_hash(name);
        
        let type_idx = match type_hash {
            Some(h) => self.intern_hash(h),
            None => HashIdx::NONE,
        };

        let node_id = NodeId::new(self.node_names.len());

        self.node_names.push(name_idx);
        self.node_types.push(type_idx);
        
        
        self.node_locs.push(Self::pack_loc(chunk, local));
        self.node_meta.push(Self::pack_meta(kind, flags));
        
        
        
        
        if self.edge_offsets.is_empty() {
             self.edge_offsets.push(0);
        }
        let current_offset = self.edge_targets.len() as u32;
        self.edge_offsets.push(current_offset);

        node_id
    }

    
    
    
    pub fn add_edge_to_last(&mut self, target_id: NodeId) {
        
        
        
        
        
        encode_varint(target_id.0, &mut self.edge_targets);
        
        
        let last_idx = self.edge_offsets.len() - 1;
        self.edge_offsets[last_idx] = self.edge_targets.len() as u32;
    }

    

    #[inline(always)]
    fn pack_loc(chunk: ChunkId, local: LocalId) -> u64 {
        ((chunk.0 as u64) << 32) | (local.0 as u64)
    }

    #[inline(always)]
    pub fn unpack_loc(packed: u64) -> (ChunkId, LocalId) {
        let chunk = (packed >> 32) as u32;
        let local = (packed & 0xFFFFFFFF) as u32;
        (ChunkId(chunk), LocalId(local))
    }

    #[inline(always)]
    fn pack_meta(kind: u8, flags: u8) -> MetaBits {
        MetaBits(((kind as u16) << 8) | (flags as u16))
    }

    #[inline(always)]
    pub fn unpack_meta(packed: MetaBits) -> (u8, u8) {
        let val = packed.0;
        let kind = (val >> 8) as u8;
        let flags = (val & 0xFF) as u8;
        (kind, flags)
    }
    
    
    
    
    pub fn neighbors(&self, node: NodeId) -> NeighborsIter {
        let idx = node.idx();
        if idx + 1 >= self.edge_offsets.len() {
            return NeighborsIter { data: &[], pos: 0, end: 0 };
        }
        
        let start = self.edge_offsets[idx] as usize;
        let end = self.edge_offsets[idx+1] as usize;
        
        NeighborsIter {
            data: &self.edge_targets,
            pos: start,
            end,
        }
    }
}



#[inline(always)]
fn encode_varint(mut n: u32, out: &mut crate::gnosis::bump::BumpVec<u8>) {
    while n >= 0x80 {
        out.push((n as u8) | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}

#[inline(always)]
fn decode_varint(data: &[u8], pos: &mut usize) -> u32 {
    let mut n = 0;
    let mut shift = 0;
    loop {
        if *pos >= data.len() { return 0; } 
        let b = data[*pos];
        *pos += 1;
        if b < 0x80 {
            return n | ((b as u32) << shift);
        }
        n |= ((b & 0x7f) as u32) << shift;
        shift += 7;
    }
}



pub struct NeighborsIter<'a> {
    data: &'a [u8],
    pos: usize,
    end: usize,
}

impl<'a> Iterator for NeighborsIter<'a> {
    type Item = NodeId;

    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        if self.pos >= self.end {
            return None;
        }
        let val = decode_varint(self.data, &mut self.pos);
        Some(NodeId(val))
    }
}

pub struct LedgerCollector;

impl LedgerCollector {
    #[inline(always)]
    pub fn collect<'bump, 'a, S: DataStorage<'a>>(
        arena: &mut LidrArena<'bump, 'a, S>, 
        root: ValId
    ) -> Range {
        
        let start = arena.ledger_data.len() as u32;
        Self::scan(arena, root);
        let end = arena.ledger_data.len() as u32;
        Range::new(start, end - start)
    }

    #[inline(always)]
    pub fn collect_batch<'bump, 'a, S: DataStorage<'a>>(
        arena: &mut LidrArena<'bump, 'a, S>, 
        items: &[ValId]
    ) -> Range {
        let start = arena.ledger_data.len() as u32;
        for &item in items {
            Self::scan(arena, item);
        }
        let end = arena.ledger_data.len() as u32;
        Range::new(start, end - start)
    }

    pub fn scan<'bump, 'a, S: DataStorage<'a>>(
        arena: &mut LidrArena<'bump, 'a, S>, 
        val_id: ValId
    ) {
        let idx = val_id.0 as usize;
        if idx >= arena.val_tags.len() { return; }

        let tag = unsafe { *arena.val_tags.get_unchecked(idx) };
        let data = unsafe { *arena.val_data.get_unchecked(idx) as usize };

        match tag {
            TAG_REF => l_ref(arena, data),
            TAG_BLOCK => l_block(arena, data),
            TAG_LIST => l_list(arena, data),
            TAG_COMP => l_comp(arena, data),
            TAG_MACRO_CALL => l_call(arena, data),
            _ => {}
        }
    }
}



#[inline(always)]
fn l_ref<'bump, 'a, S: DataStorage<'a>>(arena: &mut LidrArena<'bump, 'a, S>, data: usize) {
    if let Some(&Range{start, len}) = arena.ref_ranges.get(data) {
        if len > 0 {
            if let Some(&target_str_id) = arena.ref_data.get(start as usize) {
                
                
                let packed = LedgerPacked::create(target_str_id, LocalId::NONE, 0);
                arena.ledger_data.push(packed);
            }
        }
    }
}




#[inline(always)]
fn l_list<'bump, 'a, S: DataStorage<'a>>(arena: &mut LidrArena<'bump, 'a, S>, data: usize) {
    if let Some(&Range{start, len}) = arena.list_ranges.get(data) {
        let end = start + len;
        let items = arena.list_data[start as usize..end as usize].to_vec();
        for item in items { LedgerCollector::scan(arena, item); }
    }
}

#[inline(always)]
fn l_comp<'bump, 'a, S: DataStorage<'a>>(arena: &mut LidrArena<'bump, 'a, S>, data: usize) {
    if let Some(&Range{start, len}) = arena.comp_ranges.get(data) {
        let end = start + len;
        let terms = arena.comp_terms_data[start as usize..end as usize].to_vec();
        for term in terms { LedgerCollector::scan(arena, term); }
    }
}

#[inline(always)]
fn l_call<'bump, 'a, S: DataStorage<'a>>(arena: &mut LidrArena<'bump, 'a, S>, data: usize) {
    if let Some(&Range{start, len}) = arena.call_ranges.get(data) {
        let end = start + len;
        let args = arena.call_args_data[start as usize..end as usize].to_vec();
        for arg in args { LedgerCollector::scan(arena, arg); }
    }
}

#[inline(always)]
fn l_block<'bump, 'a, S: DataStorage<'a>>(arena: &mut LidrArena<'bump, 'a, S>, data: usize) {
    if let Some(&Range{start, len}) = arena.block_ranges.get(data) {
        let end = start + len;
        let stmts = arena.block_data[start as usize..end as usize].to_vec();
        for stmt_id in stmts { process_stmt(arena, stmt_id); }
    }
}

#[inline(always)]
fn process_stmt<'bump, 'a, S: DataStorage<'a>>(arena: &mut LidrArena<'bump, 'a, S>, stmt_id: StmtId) {
    let s_idx = stmt_id.0 as usize;
    if s_idx >= arena.stmt_table.len() { return; }
    
    let info = arena.stmt_table[s_idx];
    let kind = info.kind();
    let r_idx = info.index() as usize;

    if kind == STMT_DEF {
        let body = arena.def_bodies[r_idx];
        LedgerCollector::scan(arena, body);
    } else if kind == STMT_LIST {
        if let Some(&Range{start, len}) = arena.list_ranges.get(r_idx) {
            let end = start + len;
            let items = arena.list_data[start as usize..end as usize].to_vec();
            for item in items { LedgerCollector::scan(arena, item); }
        }
    }
}


pub struct LedgerBuilder;

impl LedgerBuilder {
    
    pub fn build_dependency_graph<'bump, 'a, S: DataStorage<'a>, const STREAM: bool>(
        arena: &LidrArena<'bump, 'a, S>,
        ledger: &mut GlobalLedger<'bump>
    ) -> Vec<GlobalError> {
        if STREAM {
            Self::build_stream(arena, ledger)
        } else {
            Self::build_batch_ram(arena, ledger)
        }
    }

    fn build_batch_ram<'bump, 'a, S: DataStorage<'a>>(
        arena: &LidrArena<'bump, 'a, S>,
        ledger: &mut GlobalLedger<'bump>
    ) -> Vec<GlobalError> {
        
        ledger.node_names.clear();
        ledger.node_types.clear();
        ledger.node_locs.clear();
        ledger.node_meta.clear();
        ledger.edge_offsets.clear();
        ledger.edge_targets.clear();
        
        let mut errors = Vec::new(); 
        let def_count = arena.def_keys.len();

        
        ledger.node_names.reserve(def_count);
        ledger.edge_offsets.reserve(def_count + 1);
        
        
        
        let mut scope_lookup = crate::gnosis::hash::new_map(def_count);

        
        ledger.edge_offsets.push(0); 

        for i in 0..def_count {
            let key_idx = unsafe { *arena.def_keys.get_unchecked(i) };
            let hash_id = unsafe { *arena.def_hashes.get_unchecked(i) };
            let flags = unsafe { *arena.def_flags.get_unchecked(i) };

            ledger.node_names.push(HashIdx::new(hash_id.0 as usize));
            ledger.node_types.push(HashIdx::NONE);
            ledger.node_locs.push((i as u64) & 0xFFFFFFFF); 
            ledger.node_meta.push(GlobalLedger::pack_meta(STMT_DEF, flags));

            
            scope_lookup.insert(key_idx, i as u32);
        }

        
        for i in 0..def_count {
            let body_val = unsafe { *arena.def_bodies.get_unchecked(i) };
            
            Self::scan_for_refs_fast(
                arena,
                body_val,
                &scope_lookup, 
                &mut ledger.edge_targets,
                &mut errors,
                i
            );
            
            ledger.edge_offsets.push(ledger.edge_targets.len() as u32);
        }

        errors
    } 
    #[inline(always)]
    fn scan_for_refs_fast<'bump, 'a, S: DataStorage<'a>>(
        arena: &LidrArena<'bump, 'a, S>,
        body_val: ValId, 
        lookup: &crate::gnosis::hash::HashMap<StrId, u32>,
        out: &mut crate::gnosis::bump::BumpVec<'bump, u8>,
        errors: &mut Vec<GlobalError>,
        current_node_idx: usize,
    ) {
        
        let mut worklist = vec![body_val];
        
        let mut seen = crate::gnosis::hash::new_set(16);

        while let Some(val_id) = worklist.pop() {
            let idx = val_id.0 as usize;
            
            
            if !seen.insert(idx) {
                continue;
            }

            let tag = unsafe { *arena.val_tags.get_unchecked(idx) };
            let data = unsafe { *arena.val_data.get_unchecked(idx) as usize };

            match tag {
                TAG_REF => {
                if let Some(&range) = arena.ref_ranges.get(data) {
                    if range.len > 0 {
                        let root_str_id = unsafe { *arena.ref_data.get_unchecked(range.start as usize) };
                        
                        
                        if let Some(&target_node_idx) = lookup.get(&root_str_id) {
                            encode_varint(target_node_idx, out);
                        } else {
                            errors.push(GlobalError {
                                node: NodeId::new(current_node_idx),
                                code: ERR_CHECKER_BROKEN_LINK,
                                arg: root_str_id.0 as u64, 
                            });
                        }
                    }
                }
            },

                
                
                TAG_LIST => {
                    if let Some(&range) = arena.list_ranges.get(data) {
                        let items = &arena.list_data[range.start as usize..(range.start + range.len) as usize];
                        worklist.extend_from_slice(items);
                    }
                },
                
                TAG_COMP => {
                    if let Some(&range) = arena.comp_ranges.get(data) {
                        let terms = &arena.comp_terms_data[range.start as usize..(range.start + range.len) as usize];
                        worklist.extend_from_slice(terms);
                    }
                },
                
                TAG_MACRO_CALL => {
                    if let Some(&range) = arena.call_ranges.get(data) {
                        let args = &arena.call_args_data[range.start as usize..(range.start + range.len) as usize];
                        worklist.extend_from_slice(args);
                    }
                },
                
                TAG_BLOCK => {
                    if let Some(&range) = arena.block_ranges.get(data) {
                        for i in 0..range.len {
                            let stmt_id = unsafe { *arena.block_data.get_unchecked((range.start + i) as usize) };
                            let (kind, r_idx) = arena.get_stmt_info(stmt_id);
                            if kind == STMT_DEF {
                                let body = unsafe { *arena.def_bodies.get_unchecked(r_idx as usize) };
                                worklist.push(body);
                            }
                        }
                    }
                },
                
                _ => {} 
            }
        }
    } 
    
    pub fn build_stream<'bump, 'a, S: DataStorage<'a>>(
        arena: &LidrArena<'bump, 'a, S>,
        ledger: &mut GlobalLedger<'bump>
    ) -> Vec<GlobalError> {
        ledger.clear();
        let mut errors = Vec::new();

        
        let mut scope_map = HashMap::default();
        let def_count = arena.def_keys.len();

        for i in 0..def_count {
            let key_idx = arena.def_keys[i];
            
            
            if let Some(key_bytes) = arena.get_bytes(key_idx) {
                let name_hash = HashFactory::default().hash_bytes(key_bytes);
                
                
                let node_id = ledger.add_node(
                    name_hash, 
                    None, 
                    ChunkId(0), 
                    LocalId(i as u32), 
                    STMT_DEF, 
                    arena.def_flags[i]
                );
                
                
                
                scope_map.insert((NodeId::NONE, name_hash), node_id);
            }
        }

        
        
        let mut new_edges: Vec<(NodeId, NodeId)> = Vec::with_capacity(def_count * 2);
        
        {
            let mut ctx = BuilderContext {
                arena,
                ledger,
                scope_map: &scope_map,
                errors: &mut errors,
                new_edges: &mut new_edges,
            };
            
            
            CheckerBuilder::run_checks(&mut ctx);
        }

        
        
        new_edges.sort_unstable_by_key(|(src, _)| *src);

        ledger.edge_offsets.clear();
        ledger.edge_targets.clear();
        
        
        ledger.edge_offsets.push(0);

        let node_count = ledger.node_names.len();
        let mut edge_iter = new_edges.into_iter().peekable();

        for i in 0..node_count {
            let current_node = NodeId::new(i);
            
            
            while let Some(&(src, target)) = edge_iter.peek() {
                if src != current_node { break; }
                
                
                encode_varint(target.0, &mut ledger.edge_targets);
                edge_iter.next();
            }
            
            
            ledger.edge_offsets.push(ledger.edge_targets.len() as u32);
        }

        errors
    }

    pub fn scan_for_refs<'bump, 'a, S: DataStorage<'a>, F>(
        arena: &LidrArena<'bump, 'a, S>,
        val_id: ValId,
        callback: &mut F
    ) 
    where F: FnMut(usize) 
    {
        let idx = val_id.0 as usize;
        if idx >= arena.val_tags.len() { return; }
        
        let tag = arena.val_tags[idx];
        let data = arena.val_data[idx] as usize;

        match tag {
            TAG_REF => {
                
                callback(data);
            },
            TAG_BLOCK => {
                if let Some(&Range{start, len}) = arena.block_ranges.get(data) {
                    for k in 0..len {
                        let stmt = arena.block_data[(start + k) as usize];
                        let (kind, r_idx) = arena.get_stmt_info(stmt);
                        
                        if kind == STMT_DEF {
                            Self::scan_for_refs(arena, arena.def_bodies[r_idx as usize], callback);
                        }
                    }
                }
            },
            TAG_LIST => {
                if let Some(&Range{start, len}) = arena.list_ranges.get(data) {
                    for k in 0..len {
                        Self::scan_for_refs(arena, arena.list_data[(start + k) as usize], callback);
                    }
                }
            },
            TAG_COMP => {
                if let Some(&Range{start, len}) = arena.comp_ranges.get(data) {
                    for k in 0..len {
                        Self::scan_for_refs(arena, arena.comp_terms_data[(start + k) as usize], callback);
                    }
                }
            },
            _ => {}
        }
    }
}
