use std::sync::Arc;
use crate::gnosis::prelude::Result;
use deadpool::managed::Pool; 
use wasmer::{Store, Instance, Memory};

#[derive(Debug, Clone, Copy)] 
pub struct WasmSlice {
    pub ptr: u32,
    pub len: u32,
}

#[derive(Clone, Debug)]
pub struct ResourceQuota {
    pub max_nodes: u64,
    pub max_alloc_bytes: u64,
}

impl Default for ResourceQuota {
    fn default() -> Self {
        Self {
            max_nodes: 50_000,
            max_alloc_bytes: 64 * 1024 * 1024,
        }
    }
}


#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ExecutionPhase {
    Transform, 
    Validate,  
}

#[derive(Clone)]
pub struct LidrHostEnv {
    pub arena_ptr: usize, 
    pub memory: Option<Memory>,
    pub hasher_stack_ptr: usize,
    
    
    pub quota: ResourceQuota,
    pub used_nodes: u64,
    pub used_bytes: u64,

    
    pub phase: ExecutionPhase, 
}

impl LidrHostEnv {
    
    #[inline(always)]
    pub fn can_mutate(&self) -> bool {
        self.phase == ExecutionPhase::Transform
    }

    #[inline(always)]
    pub fn check_node_limit(&mut self, count: u64) -> bool {
        
        if !self.can_mutate() { return false; }

        self.used_nodes = self.used_nodes.saturating_add(count);
        if self.used_nodes > self.quota.max_nodes {
            return false;
        }
        true
    }

    #[inline(always)]
    pub fn check_mem_limit(&mut self, bytes: u64) -> bool {
        if !self.can_mutate() { return false; }

        self.used_bytes = self.used_bytes.saturating_add(bytes);
        if self.used_bytes > self.quota.max_alloc_bytes {
            return false;
        }
        true
    }
}

unsafe impl Send for LidrHostEnv {}
unsafe impl Sync for LidrHostEnv {}

pub trait MemoryAccess {
    fn read_slice(&self, store: &impl wasmer::AsStoreRef, slice: WasmSlice) -> Result<Vec<u8>>;
    fn write_slice(&self, store: &mut impl wasmer::AsStoreMut, ptr: u32, data: &[u8]) -> Result<()>;
}

pub struct WasmWorker {
    pub store: Store,
    pub instance: Instance,
}

#[derive(Clone)]
pub struct HostEnv;

pub struct WasmManager {
    pub wasm_bytes: Vec<u8>,
}

pub type WasmPool = Pool<WasmManager>;

#[derive(Clone)]
pub struct WasmEngine {
    pub pool: Arc<WasmPool>,
}
