use crate::gnosis::prelude::*;
use crate::point::gets::syntax::{LidrArena, GlobalLedger, Range};
use crate::point::ledger::LedgerBuilder;
use crate::point::check::types::CheckerGlobal;
use crate::point::gets::data::DataStorage;
use crate::point::manager::wasm::PluginManager;
use crate::point::ledger::LedgerCollector;

pub struct GlobalManager<'bump, 'a, S: DataStorage<'a>> {
    pub arena: &'a mut LidrArena<'bump, 'a, S>,
    pub plugins: PluginManager<'a, S>,
}

impl<'bump, 'a, S: DataStorage<'a> + 'static> GlobalManager<'bump, 'a, S> {
    pub fn new(arena: &'a mut LidrArena<'bump, 'a, S>) -> Self {
        Self {
            arena,
            plugins: PluginManager::new(),
        }
    }

    pub fn run_execution_cycle(&mut self) -> Result<()> {
        info!("⚙️ Running Global Execution Cycle...");

        
        self.plugins.run_transform(self.arena)?;

        
        let ledger_cap = self.arena.def_keys.len().max(1024) * 64; 
        let mut ledger = GlobalLedger::new(self.arena.bump, ledger_cap);
        
        
        let builder_errors = LedgerBuilder::build_dependency_graph::<_, false>(self.arena, &mut ledger);

        
        
        let graph_errors = CheckerGlobal::validate(&ledger);

        
        
        for g_err in builder_errors.iter().chain(graph_errors.iter()) {
            
            if g_err.node.idx() < ledger.node_locs.len() {
                let loc_packed = ledger.node_locs[g_err.node.idx()];
                let (chunk, local_id) = GlobalLedger::unpack_loc(loc_packed);
                
                
                if chunk.0 == 0 {
                    let def_idx = local_id.0 as usize;
                    
                    
                    let span = if def_idx < self.arena.def_spans.len() {
                        self.arena.def_spans[def_idx]
                    } else {
                        Range::new(0, 0)
                    };
                    
                    
                    self.arena.report_error(g_err.code, def_idx as u32, g_err.arg, (span.start, span.len));
                }
            }
        }

        
        self.rebuild_global_ledger();

        
        self.plugins.run_validate(self.arena)?;

        Ok(())
    }

    fn rebuild_global_ledger(&mut self) {
        self.arena.ledger_data.clear();
        self.arena.ledger_spans.clear();

        let def_count = self.arena.def_keys.len();
        
        for i in 0..def_count {
            let body_val = self.arena.def_bodies[i];
            let range = LedgerCollector::collect(self.arena, body_val);
            self.arena.ledger_spans.push(range);
        }
        
        let list_count = self.arena.list_keys.len();
        for i in 0..list_count {
            let Range{start, len} = self.arena.list_ranges[i];
            let mut batch = Vec::with_capacity(len as usize);
            for k in 0..len {
                batch.push(self.arena.list_data[(start + k) as usize]);
            }
            let range = LedgerCollector::collect_batch(self.arena, &batch);
            self.arena.ledger_spans.push(range);
        }
    }
}
