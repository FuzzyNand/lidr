use crate::{define_bump_struct, define_id, define_index, mk_add, mk_get, mk_pool, mk_range, mk_storage_get};

use crate::gnosis::prelude::*;
use crate::gnosis::hash::{HashDigest, HashMap, HashEngine};
use crate::gnosis::path::FsPath;
use crate::gnosis::secret::SecretVal;
use crate::gnosis::version::SemVer;
use crate::gnosis::num::{IntVal, FloatVal};

use crate::point::gets::constants::*;
use crate::point::gets::data::*;
use super::reserved::*;


define_id!(RsvId);

define_id!(StmtId);
define_id!(ValId);
define_id!(BlockId);
define_id!(RefId);
define_id!(CompId); 
define_id!(CallId); 

define_id!(BlobId);
define_id!(StrId);
define_id!(SecretId);
define_id!(IntId);
define_id!(FloatId);
define_id!(HashId);
define_id!(PathId);
define_id!(VerId);
define_id!(ErrId);
define_id!(PlugId);

define_index!(LocalId,  u32);
define_index!(GlobalId, u32);

define_index!(NodeId,   u32); 
define_index!(HashIdx,  u32); 
define_index!(ChunkId,  u32); 
define_index!(EdgeIdx,  u32);
define_index!(MetaBits, u16); 

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[repr(C)]
pub struct LidrError {
    pub tag: u8,
    pub severity: u8,
    pub loc: u32,
    pub arg: u64,
    pub span: (u32, u32)
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(C)]
pub struct Range {
    pub start: u32,
    pub len: u32,
}

impl Range {
    #[inline(always)] pub fn new(start: u32, len: u32) -> Self { Self { start, len } }

    #[inline(always)] pub fn is_empty(&self) -> bool { self.len == 0 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct CompOp(pub u8);

impl CompOp {
    pub const PLUS:  Self = Self(1);
    pub const AND:   Self = Self(2);
    pub const OR:    Self = Self(3);
    pub const NOT:   Self = Self(3);
    pub const MINUS: Self = Self(10);
    pub const MUL:   Self = Self(11);
    pub const DIV:   Self = Self(12);
}

#[derive(Debug, Clone, Copy)]
pub struct GlobalError {
    pub node: NodeId,
    pub code: u8,
    pub arg: u64,
}

pub type GlobalErrorList = Vec<GlobalError>;

define_bump_struct! {
    #[derive(Debug, Serialize)]
    pub struct GlobalLedger {
        
        
        pub pool_hashes: Vec<HashDigest> = 4,

        #[serde(skip)] 
        pub lookup_hashes: HashMap<HashDigest, HashIdx> = 0,
        

        
        
        
        
        pub node_names: Vec<HashIdx> = 2, 
        
        
        
        pub node_types: Vec<HashIdx> = 2,
        
        
        pub node_locs: Vec<u64> = 4,
        
        
        pub node_meta: Vec<MetaBits> = 3,

        
        
        
        
        pub edge_offsets: Vec<u32> = 3,
        
        
        pub edge_targets: Vec<u8> = 3,
    }
}

define_index!(StmtPacked, u64);

impl StmtPacked {
    #[inline(always)]
    pub fn pack(kind: u8, idx: u32) -> Self {
        Self( ((kind as u64) << 32) | (idx as u64) )
    }
    
    #[inline(always)]
    pub fn kind(&self) -> u8 {
        (self.0 >> 32) as u8
    }
    
    #[inline(always)]
    pub fn index(&self) -> u32 {
        self.0 as u32
    }
}

define_index!(LedgerPacked, u64);

impl LedgerPacked {
    
    #[inline(always)]
    pub fn create(edge: StrId, lookup: LocalId, flags: u8) -> Self {
        let e = edge.0 as u64;
        let l = (lookup.0 & 0xFFFFFF) as u64; 
        let f = flags as u64;
        
        
        Self( (f << 56) | (l << 32) | e )
    }

    #[inline(always)]
    pub fn edge(&self) -> StrId {
        StrId((self.0 & 0xFFFFFFFF) as u32)
    }

    #[inline(always)]
    pub fn lookup(&self) -> LocalId {
        LocalId( ((self.0 >> 32) & 0xFFFFFF) as u32 )
    }

    #[inline(always)]
    pub fn flags(&self) -> u8 {
        (self.0 >> 56) as u8
    }
}



define_bump_struct! {
    #[derive(Debug, Serialize)]
    
    pub struct LidrArena <'bump, 'a, S: DataStorage<'a>> {

        
        pub check_errors:    Vec<ErrId>      = 2, 
        pub parser_errors:   Vec<ErrId>      = 2,
        pub hasher_errors:   Vec<ErrId>      = 2, 
        pub manage_errors:   Vec<ErrId>      = 2, 
        pub plguin_errors:   Vec<ErrId>      = 2, 

        
        pub head_passport_hashes:   Vec<HashId> = 1,
        pub head_passport_versions: Vec<VerId>  = 1, 

        
        pub val_tags:   Vec<u8>         = 0,
        pub val_data:   Vec<u64>        = 0,
        pub val_hashes: Vec<HashId>     = 0, 
        pub val_spans:  Vec<Range>      = 0,
        pub val_owners: Vec<PlugId>     = 3,

        
        pub def_keys:     Vec<StrId>      = 3,
        pub def_types:    Vec<StrId>      = 1,
        pub def_flags:    Vec<u8>         = 3,
        pub def_bodies:   Vec<ValId>      = 3,
        pub def_hashes:   Vec<HashId>     = 1,
        pub def_spans:    Vec<Range>      = 3,
        pub def_owners:   Vec<PlugId>     = 3,

        
        pub list_data:    Vec<ValId>      = 5,
        pub list_ranges:  Vec<Range>      = 4,
        pub list_keys:    Vec<StrId>      = 4, 
        pub list_types:   Vec<StrId>      = 1,
        pub list_hashes:  Vec<HashId>     = 3,
        pub list_spans:   Vec<Range>      = 2,
        pub list_owners:  Vec<PlugId>     = 3,

        
        pub rel_lefts:    Vec<ValId>      = 5,
        pub rel_ops:      Vec<u8>         = 5,
        pub rel_rights:   Vec<ValId>      = 5,
        pub rel_hashes:   Vec<HashId>     = 1,
        pub rel_spans:   Vec<Range>       = 2,
        pub rel_owners: Vec<PlugId>       = 3,

        
        pub block_data:   Vec<StmtId>     = 4,
        pub block_ranges: Vec<Range>      = 3,
        pub block_hashes: Vec<HashId>     = 1,
        pub block_spans:   Vec<Range>     = 2,
        pub block_owners: Vec<PlugId>     = 3,

        
        pub macro_names:     Vec<StrId>          = 1,
        pub macro_args_data: Vec<(StrId, StrId)> = 1,
        pub macro_args_ranges: Vec<Range>        = 1,
        pub macro_bodies:    Vec<BlockId>        = 1,
        pub macro_ret_types: Vec<StrId>  = 1,
        pub macro_hashes:    Vec<HashId>         = 1,
        pub macro_spans:   Vec<Range>            = 2,
        pub macro_owners: Vec<PlugId>            = 3,
        
        
        pub call_args_data:  Vec<ValId>      = 1,
        pub call_ranges:     Vec<Range>      = 1,
        pub call_names:      Vec<StrId>      = 1,
        pub call_hashes:    Vec<HashId>      = 1,
        pub call_spans:   Vec<Range>         = 2,
        pub call_owners: Vec<PlugId>         = 3,

        
        pub reserved_blocks: Vec<BlockContainer> = 3,
        pub reserved_block_names: Vec<StrId> = 3,
        pub reserved_owner:   Vec<PlugId>    = 3,
        pub reserved_hashes:    Vec<HashId>  = 1,
        pub reserved_spans:   Vec<Range>     = 2,

        
        pub ref_data:     Vec<StrId>      = 5,
        pub ref_ranges:   Vec<Range>      = 5,
        pub ref_spans:   Vec<Range>       = 2,
        
        
        pub comp_terms_data: Vec<ValId>      = 1,
        pub comp_ops_data:   Vec<CompOp>     = 1,
        pub comp_ranges:     Vec<Range>      = 1,
        pub comp_spans:   Vec<Range>         = 2,

        
        pub stmt_table: Vec<StmtPacked> = 2,

        
        pub ledger_spans: Vec<Range> = 3,
        pub ledger_data:  Vec<LedgerPacked> = 4,
    }
}

impl<'bump, 'a, S: DataStorage<'a>> LidrArena<'bump, 'a, S> {
    
    
    
    mk_pool!(put_bytes, put_bytes, &'a [u8] => StrId);
    mk_pool!(put_version, put_version, SemVer => VerId);
    mk_pool!(put_path, put_path, FsPath => PathId);
    mk_pool!(put_secret, put_secret, SecretVal => SecretId);
    mk_pool!(put_int, put_int, IntVal => IntId);
    mk_pool!(put_float, put_float, FloatVal => FloatId);
    mk_pool!(put_hash, put_hash, HashDigest => HashId);
    mk_pool!(put_error_raw, put_error, LidrError => ErrId);

    
    mk_get!(get_val_tag(ValId) -> u8, val_tags);
    mk_get!(get_val_data(ValId) -> u64, val_data);
    mk_get!(get_val_hash_id(ValId) -> HashId, val_hashes);
    
    
    mk_get!(get_def_key_idx(StmtId) -> StrId, def_keys);
    mk_get!(get_def_type_idx(StmtId) -> StrId, def_types);
    mk_get!(get_def_body(StmtId) -> ValId, def_bodies);
    mk_get!(get_def_hash_id(StmtId) -> HashId, def_hashes);
    
    mk_get!(get_def_key(StmtId) -> &'a [u8], def_keys => get_bytes);
    mk_get!(get_def_type(StmtId) -> &'a [u8], def_types => get_bytes);
    
    
    mk_get!(ref get_list_range(StmtId) -> Range, list_ranges);
    mk_get!(get_list_key(StmtId) -> &'a [u8], list_keys => get_bytes);
    mk_get!(get_list_hash_id(StmtId) -> HashId, list_hashes);
    
    
    mk_get!(ref get_block_range(BlockId) -> Range, block_ranges);
    mk_get!(get_block_hash_id(BlockId) -> HashId, block_hashes);
    
    
    mk_get!(get_rel_left(StmtId) -> ValId, rel_lefts);
    mk_get!(get_rel_right(StmtId) -> ValId, rel_rights);
    mk_get!(get_rel_op(StmtId) -> u8, rel_ops);
    mk_get!(get_rel_hash_id(StmtId) -> HashId, rel_hashes);

    
    mk_get!(resolve resolve_hash(HashId) -> HashDigest, get_hash);

    
    mk_range!(block put_block, block_data, block_ranges, block_hashes);

    
    mk_storage_get!(get_bytes,   StrId    => &'a [u8]);
    mk_storage_get!(get_path,    PathId   => &crate::gnosis::path::FsPath);
    mk_storage_get!(get_secret,  SecretId => &crate::gnosis::secret::SecretVal);
    mk_storage_get!(get_int,     IntId    => &crate::gnosis::num::IntVal);
    mk_storage_get!(get_float,   FloatId  => &crate::gnosis::num::FloatVal);
    mk_storage_get!(get_version, VerId    => &crate::gnosis::version::SemVer);
    mk_storage_get!(get_hash,    HashId   => &crate::gnosis::hash::HashDigest);
    mk_storage_get!(get_error,   ErrId    => &LidrError);

    
    
    mk_add!(val add_val(tag: u8, data: u64) -> ValId {
        val_tags   <- tag,
        val_data   <- data;
        SPAN       -> val_spans;
        HASH       -> val_hashes
    });

    
    mk_add!(stmt add_def(key: StrId, type_idx: StrId, is_const: bool, body: ValId) => STMT_DEF {
        def_keys   <- key,
        def_types  <- type_idx,
        def_flags  <- (if is_const { 1 } else { 0 }),
        def_bodies <- body;
        LEDGER(this) -> {
            let range = crate::point::ledger::LedgerCollector::collect(this, body);
            this.ledger_spans.push(range);
        }
        SPAN -> def_spans;
        HASH -> def_hashes
    });
    
    
    mk_add!(stmt add_list(key: StrId, type_idx: StrId, start: u32, len: u32) => STMT_LIST {
        list_keys   <- key,
        list_types  <- type_idx,
        list_ranges <- (start, len);
        LEDGER(this) -> {
            let s = start as usize;
            let l = len as usize;
            let items = this.list_data[s..(s + l)].to_vec();
            let range = crate::point::ledger::LedgerCollector::collect_batch(this, &items);
            this.ledger_spans.push(range);
        }
        SPAN -> list_spans;
        HASH -> list_hashes
    });

    mk_add!(stmt add_rel(left: ValId, op: u8, right: ValId) => STMT_REL {
        rel_lefts  <- left,
        rel_ops    <- op,
        rel_rights <- right;
        
        
        LEDGER(this) -> {
            let start = this.ledger_data.len() as u32;
            crate::point::ledger::LedgerCollector::scan(this, left);
            crate::point::ledger::LedgerCollector::scan(this, right);
            let end = this.ledger_data.len() as u32;
            this.ledger_spans.push(crate::point::gets::syntax::Range::new(start, end - start));
        }
        
        SPAN -> rel_spans;
        HASH -> rel_hashes
    });

    mk_add!(stmt add_macro_def(
        name: StrId, body: BlockId, 
        args_start: u32, args_len: u32, 
        ret_type: StrId
    ) => STMT_MACRO {
        macro_names       <- name,
        macro_bodies      <- body,
        macro_args_ranges <- (args_start, args_len),
        macro_ret_types   <- ret_type;
        LEDGER(this) -> {}
        SPAN -> macro_spans;
        HASH -> macro_hashes
    });

    mk_add!(raw put_macro_call(name: StrId, start: u32, len: u32) -> CallId { 
        call_names  <- name,
        call_ranges <- (start, len);
        SPAN -> call_spans
    });

    mk_add!(raw put_comp(start: u32, len: u32) -> CompId {
        comp_ranges <- (start, len);
        SPAN -> comp_spans
    });

    mk_add!(raw put_ref(start: u32, len: u32) -> RefId {
        ref_ranges <- (start, len);
        SPAN -> ref_spans
    });

    #[inline(always)]
    pub fn reserve_block(&mut self, block_name: StrId, plugin_id: PlugId) {
        self.reserved_block_names.push(block_name);
        self.reserved_owner.push(plugin_id);
    }
    
    #[inline(always)]
    pub fn register_stmt(&mut self, kind: u8, idx: StmtId) -> StmtId {
        let id = self.stmt_table.len() as u32;
        self.stmt_table.push(StmtPacked::pack(kind, idx.0));
        StmtId(id)
    }
    
    #[inline(always)]
    pub fn get_stmt_info(&self, stmt_id: StmtId) -> (u8, u32) {
        let packed = self.stmt_table[stmt_id.0 as usize];
        (packed.kind(), packed.index())
    } 

     #[inline(always)]
    pub fn get_stmt_kind(&self, id: StmtId) -> u8 {
        unsafe { self.stmt_table.get_unchecked(id.0 as usize).kind() }
    }

    #[inline(always)]
    pub fn get_stmt_index(&self, id: StmtId) -> u32 {
        unsafe { self.stmt_table.get_unchecked(id.0 as usize).index() }
    }

    #[inline(always)]
    pub fn report_error(&mut self, tag: u8, loc: u32, arg: u64, span: (u32, u32)) {
        let severity = if tag >= INFO_START { 2 } else if tag >= WARN_START { 1 } else { 0 };
        let err = LidrError { tag, severity, loc, arg, span };
        let id = self.put_error_raw(err);
        
        if tag < 0x30 { self.parser_errors.push(id); } 
        else if tag < 0x50 { self.hasher_errors.push(id); } 
        else { self.check_errors.push(id); }
    }

    #[inline(always)]
    pub fn get_str(&self, id: StrId) -> &str {
        let bytes = self.storage.get_bytes(id).unwrap_or(b"");
        unsafe { std::str::from_utf8_unchecked(bytes) }
    }
}

impl<'bump, 'a, S: DataStorage<'a>> ResolveContext for LidrArena<'bump, 'a, S> {

    #[inline(always)]
    fn resolve_str(&self, id: StrId) -> Option<&'a [u8]> {
        self.get_bytes(id)
    }

    #[inline(always)]
    fn resolve_ver(&self, id: VerId) -> Option<&SemVer> {
        self.get_version(id)
    }
    
    #[inline(always)]
    fn resolve_hash(&self, id: HashId) -> Option<&HashDigest> {
        self.get_hash(id)
    }

    #[inline(always)]
    fn resolve_path(&self, id: PathId) -> Option<&FsPath> {
        self.get_path(id)
    }

    #[inline(always)]
    fn resolve_secret(&self, id: SecretId) -> Option<&SecretVal> {
        self.get_secret(id)
    }

    #[inline(always)]
    fn resolve_int(&self, id: IntId) -> Option<&IntVal> {
        self.get_int(id)
    }

    #[inline(always)]
    fn resolve_float(&self, id: FloatId) -> Option<&FloatVal> {
        self.get_float(id)
    }
}

pub struct BuilderContext<'a, 'bump, 'data, S: DataStorage<'data>> {
    
    pub arena: &'a LidrArena<'bump, 'data, S>,
    
    
    pub ledger: &'a mut GlobalLedger<'bump>,
    
    
    
    pub scope_map: &'a HashMap<(NodeId, HashDigest), NodeId>,
    
    
    pub errors: &'a mut GlobalErrorList,

    pub new_edges: &'a mut Vec<(NodeId, NodeId)>,
}
