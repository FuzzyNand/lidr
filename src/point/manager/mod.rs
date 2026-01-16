pub mod local;
pub mod global;
pub mod wasm;

use crate::gnosis::hash::DefaultHasher;
use crate::point::gets::syntax::{LidrArena, StmtId};
use crate::point::gets::data::DataStorage;
pub use crate::point::manager::wasm::PluginManager;




pub trait MutationDriver<'a, S: DataStorage<'a>> {
    fn on_stmt_added<'bump>(
        &mut self, 
        arena: &mut LidrArena<'bump, 'a, S>, 
        hasher_stack: &mut Vec<DefaultHasher>,
        stmt_id: StmtId
    );
}


pub struct NoOpDriver;


impl<'a, S: DataStorage<'a>> MutationDriver<'a, S> for NoOpDriver {
    #[inline(always)]
    fn on_stmt_added<'bump>(
        &mut self, 
        _arena: &mut LidrArena<'bump, 'a, S>, 
         _hasher_stack: &mut Vec<DefaultHasher>,
        _stmt_id: StmtId
    ) {
        
    }
}


impl<'a, S: DataStorage<'a> + 'static> MutationDriver<'a, S> for PluginManager<'a, S> {
    #[inline(always)]
    fn on_stmt_added<'bump>(
        &mut self, 
        arena: &mut LidrArena<'bump, 'a, S>, 
        hasher_stack: &mut Vec<DefaultHasher>,
        stmt_id: StmtId
    ) {
        
        if let Err(e) = self.run_transform_single(arena, hasher_stack, stmt_id) {
            crate::gnosis::telemetry::error!("Plugin hook error: {}", e);
        }
    }
}
