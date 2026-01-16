use crate::gnosis::prelude::*;
use crate::gnosis::hash::{new_set, DefaultHasher, HashEngine, HashSet};
use crate::point::gets::syntax::{LidrArena, StmtId, ValId, StrId, PlugId};
use crate::point::gets::constants::*;
use crate::point::check::types::CheckerLocal;
use crate::point::hasher::dispatch_hash_update; 
use crate::point::gets::data::DataStorage;


const ROOT_PLUGIN_ID: u32 = 0;
const PUBLIC_OWNER: u32 = 0;

#[derive(Debug, Clone, Copy)]
pub enum LocalOp {
    Rename(StrId),
    SetType(StrId),
    SetBody(ValId),

    Claim,
    Release,
    Force,
}

#[derive(Debug, Clone)]
struct WalEntry {
    stmt_id: StmtId,
    op: LocalOp,
}

pub struct LocalManager<'bump, 'a, S: DataStorage<'a>> {
    arena: &'a mut LidrArena<'bump, 'a, S>,
    caller: PlugId,
    wal: Vec<WalEntry>,
    dirty_set: HashSet<usize>,
}

impl<'bump, 'a, S: DataStorage<'a>> LocalManager<'bump, 'a, S> {
    
    pub fn new(arena: &'a mut LidrArena<'bump, 'a, S>, caller_id: PlugId) -> Self {
        Self {
            arena,
            caller: caller_id,
            wal: Vec::with_capacity(16),
            dirty_set: new_set(16),
        }
    }

    #[inline(always)]
    pub fn stage(&mut self, stmt_id: StmtId, op: LocalOp) -> Result<()> {
        let s_idx = stmt_id.0 as usize;
        if s_idx >= self.arena.stmt_table.len() {
            bail!("Segfault prevented: StmtId #{} out of bounds", s_idx);
        }
        self.check_permissions(stmt_id, op)?;
        self.wal.push(WalEntry { stmt_id, op });
        Ok(())
    }

    pub fn commit(&mut self) -> Result<usize> {
        if self.wal.is_empty() { return Ok(0); }

        
        let ops: Vec<WalEntry> = self.wal.drain(..).collect();
        let ops_count = ops.len();
        
        
        for entry in ops {
            self.apply_single(entry.stmt_id, entry.op)?;
            let s_idx = entry.stmt_id.0 as usize;
            self.dirty_set.insert(s_idx);

            
            let op_code = match entry.op {
                LocalOp::Rename(_) => 1,
                LocalOp::SetType(_) => 2,
                LocalOp::SetBody(_) => 3,
                LocalOp::Claim => 4,
                LocalOp::Release => 5,
                LocalOp::Force => 6,
            };
            
            let audit_payload = ((self.caller.0 as u64) << 32) | (op_code as u64);
            self.arena.report_error(INFO_AUDIT, s_idx as u32, audit_payload, (0, 0));
        }

        
        let dirty_indices: Vec<usize> = self.dirty_set.iter().copied().collect();
        self.dirty_set.clear();

        for s_idx in dirty_indices {
            let (kind, r_idx_u32) = self.arena.get_stmt_info(StmtId(s_idx as u32));
            let r_idx = r_idx_u32 as usize;
            self.repair(kind, r_idx);
        }

        Ok(ops_count)
    }

    pub fn rollback(&mut self) {
        self.wal.clear();
        self.dirty_set.clear();
    }

    

    fn check_permissions(&self, stmt_id: StmtId, op: LocalOp) -> Result<()> {
        let (kind, r_idx_u32) = self.arena.get_stmt_info(stmt_id);
        let r_idx = r_idx_u32 as usize;

        let owner = match kind {
            STMT_DEF => *self.arena.def_owners.get(r_idx).unwrap_or(&PlugId(0)),
            _ => PlugId(0), 
        };

        let is_root = self.caller.0 == ROOT_PLUGIN_ID;
        let is_owner = owner == self.caller;
        let is_public = owner.0 == PUBLIC_OWNER;

        match op {
            LocalOp::Claim => {
                if !is_public && !is_root {
                    bail!("⛔ Claim Failed: Block #{} owned by #{}", stmt_id.0, owner.0);
                }
            },
            LocalOp::Force => {
                if !is_root { bail!("⛔ Force Failed: Root required"); }
            },
            LocalOp::Release => {
                if !is_owner && !is_root { bail!("⛔ Release Failed"); }
            },
            _ => {
                if !is_owner && !is_root {
                    if is_public {
                        bail!("⚠️ Block #{} is Public. Claim first.", stmt_id.0);
                    } else {
                        bail!("⛔ Access Denied for #{}", stmt_id.0);
                    }
                }
            }
        }
        Ok(())
    }

    fn apply_single(&mut self, stmt_id: StmtId, op: LocalOp) -> Result<()> {
        let (kind, r_idx_u32) = self.arena.get_stmt_info(stmt_id);
        let r_idx = r_idx_u32 as usize;

        match op {
            LocalOp::Rename(key) => match kind {
                STMT_DEF => self.arena.def_keys[r_idx] = key,
                STMT_LIST => self.arena.list_keys[r_idx] = key,
                STMT_MACRO => self.arena.macro_names[r_idx] = key,
                _ => {}, 
            },
            LocalOp::SetType(ty) => match kind {
                STMT_DEF => self.arena.def_types[r_idx] = ty,
                STMT_LIST => self.arena.list_types[r_idx] = ty,
                STMT_MACRO => self.arena.macro_ret_types[r_idx] = ty,
                _ => {},
            },
            LocalOp::SetBody(val) => match kind {
                STMT_DEF => self.arena.def_bodies[r_idx] = val,
                _ => bail!("SetBody not supported for kind {}", kind),
            },
            
            
            LocalOp::Claim | LocalOp::Force => match kind {
                STMT_DEF => {
                    if r_idx >= self.arena.def_owners.len() {
                        self.arena.def_owners.resize(r_idx + 1, PlugId(0));
                    }
                    self.arena.def_owners[r_idx] = self.caller;
                },
                _ => {},
            },
            LocalOp::Release => match kind {
                STMT_DEF => {
                    if r_idx < self.arena.def_owners.len() {
                        self.arena.def_owners[r_idx] = PlugId(0);
                    }
                },
                _ => {},
            }
        }
        Ok(())
    }

    fn repair(&mut self, kind: u8, r_idx: usize) {
        let mut hasher = DefaultHasher::default();
        
        dispatch_hash_update(self.arena, kind, r_idx, &mut hasher); 
        let new_hash = hasher.finalize_reset();

        let hash_id = match kind {
            STMT_DEF => self.arena.def_hashes.get(r_idx),
            STMT_LIST => self.arena.list_hashes.get(r_idx),
            STMT_MACRO => self.arena.macro_hashes.get(r_idx),
            _ => None,
        };

        if let Some(&h_id) = hash_id {
            
            
            
            
            
            
            let new_h_id = self.arena.put_hash(new_hash);
            
            
            match kind {
                 STMT_DEF => self.arena.def_hashes[r_idx] = new_h_id,
                 STMT_LIST => self.arena.list_hashes[r_idx] = new_h_id,
                 STMT_MACRO => self.arena.macro_hashes[r_idx] = new_h_id,
                 _ => {},
            }
        }

        CheckerLocal::check_hot(self.arena, kind, r_idx);
    }
}
