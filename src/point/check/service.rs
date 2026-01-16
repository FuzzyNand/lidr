use crate::point::gets::reserved::BlockContainer;
use crate::point::ledger::LedgerBuilder;
use crate::{check_pipeline, report, check_diagnostics};

use crate::gnosis::gets::Range;
use crate::gnosis::hash::{HashDigest, HashFactory};
use crate::gnosis::hash::HashMap;

use crate::point::check::types::*;
use crate::point::gets::constants::*;
use crate::point::gets::syntax::*;
use crate::point::gets::data::DataStorage;



check_pipeline!(loc, CheckerLocal, [
    &ReservedNameRule,
    &BlockIntegrityRule,
    &CompositionRule,
    &ListIntegrityRule,
    
    &NamingConventionRule,
    &SensitiveKeyRule,
]);

check_pipeline!(glob, CheckerGlobal, [
    &CycleRule,
    &DuplicateKeyRule,
    
    &MaxNestingDepthRule,
    &SelfRelationRule,
]);

check_pipeline!(builder, CheckerBuilder, [
    &LinkerRule,
    &SecurityRule,
    &MacroTypeRule,
    
    
]);

pub struct CheckerBuilder;



check_diagnostics!(CheckerLocal, {
    ERR_CHECKER_TYPE_MISMATCH => {
        severity: Error, code: "TYPE_MISMATCH", title: "Type Mismatch",
        msg: |arena, resolve, arg, loc| {
            let key_idx = arena.def_keys.get(arg as usize).copied().unwrap_or(StrId(0));
            let type_idx = arena.def_types.get(arg as usize).copied().unwrap_or(StrId(0));
            let actual_tag = arena.val_tags.get(loc).unwrap_or(&0);
            format!("Key '{}': expected '{}', got tag {:#x}", resolve(key_idx.0), resolve(type_idx.0), actual_tag)
        }
    },
    ERR_CHECKER_LIST_TYPE_MISMATCH => {
        severity: Error, code: "LIST_MISMATCH", title: "List Type Mismatch",
        msg: |arena, resolve, arg, loc| {
            let key_idx = arena.list_keys.get(arg as usize).copied().unwrap_or(StrId(0));
            let type_idx = arena.list_types.get(arg as usize).copied().unwrap_or(StrId(0));
            format!("List '{}' item type mismatch: expected '{}'", resolve(key_idx.0), resolve(type_idx.0))
        }
    },
    ERR_CHECKER_CONST_VIOLATION => {
        severity: Error, code: "CONST_VIOLATION", title: "Constant Violation",
        msg: |arena, resolve, _arg, loc| {
            let (_, r_idx_u32) = arena.get_stmt_info(StmtId(loc as u32));
            let r_idx = r_idx_u32 as usize;
            let key_idx = arena.def_keys.get(r_idx).copied().unwrap_or(StrId(0));
            format!("Cannot reassign constant '{}'", resolve(key_idx.0))
        }
    },
    ERR_CHECKER_NUMERIC_OVERFLOW => {
        severity: Error, code: "NUM_OVERFLOW", title: "Numeric Overflow",
        msg: |arena, resolve, arg, loc| {
            let key_idx = arena.def_keys.get(arg as usize).copied().unwrap_or(StrId(0));
            let type_idx = arena.def_types.get(arg as usize).copied().unwrap_or(StrId(0));
            
            let val_tag = *arena.val_tags.get(loc).unwrap_or(&0);
            let val_data = *arena.val_data.get(loc).unwrap_or(&0);
            
            let val_display = match val_tag {
                TAG_I64 => (val_data as i64).to_string(),
                TAG_EXTENDED_INT => {
                   let idx = val_data as usize;
                   arena.get_int(IntId(idx as u32))
                       .map(|v| v.to_string())
                       .unwrap_or_else(|| "???".to_string())
                },
                _ => val_data.to_string(),
            };

            format!("Key '{}' expects '{}', but value is {}", resolve(key_idx.0), resolve(type_idx.0), val_display)
        }
    },
    ERR_CHECKER_COMPOSITION_MISMATCH => {
        severity: Error, code: "COMP_MISMATCH", title: "Composition Error",
        msg: |_arena, _resolve, _arg, loc| {
            format!("Mixing incompatible types at Value #{}", loc)
        }
    },
    ERR_CHECKER_UNSAFE_PATH => {
        severity: Error, code: "SEC_PATH", title: "Unsafe Path",
        msg: |arena, _resolve, arg, loc| {
            let reason = match arg { 0 => "Absolute", 1 => "Traversal", 2 => "Home Alias", _ => "Unsafe" };
            let data_idx = arena.val_data.get(loc).copied().unwrap_or(0) as u32;
            let path_display = arena.get_path(PathId(data_idx)).map(|p| p.to_string()).unwrap_or("???".into());
            format!("'{}' is unsafe ({})", path_display, reason)
        }
    },
    ERR_CHECKER_RESERVED_NAME => {
        severity: Error, code: "RESERVED_KW", title: "Reserved Name",
        msg: |arena, resolve, arg, loc| {
            let key_idx = match arg {
                0 => arena.def_keys.get(loc).copied().unwrap_or(StrId(0)),
                1 => arena.list_keys.get(loc).copied().unwrap_or(StrId(0)),
                2 => arena.macro_names.get(loc).copied().unwrap_or(StrId(0)),
                _ => StrId(0),
            };
            format!("'{}' is a reserved keyword", resolve(key_idx.0))
        }
    },
    ERR_CHECKER_BAD_VERSION => {
        severity: Error, code: "BAD_VER", title: "Invalid Version",
        msg: |_arena, resolve, arg, _loc| {
            format!("'{}' is not a valid SemVer", resolve(arg as u32))
        }
    },
    ERR_CHECKER_BAD_PASSPORT => {
        severity: Error, code: "BAD_PASS", title: "Incomplete Passport",
        msg: |_arena, _resolve, _arg, _loc| {
            "Missing mandatory fields in passport".into()
        }
    },
    ERR_CHECKER_UNPROTECTED_SECRET => {
        severity: Error, code: "SEC_CLEAR_TEXT", title: "Unprotected Secret",
        msg: |arena, resolve, _arg, loc| {
            let idx = arena.def_keys.get(loc).copied().unwrap_or(StrId(0));
            format!("Variable '{}' looks sensitive. Use s\"...\" for secrets!", resolve(idx.0))
        }
    },
    ERR_PARSER_ADJACENT_LIT => {
        severity: Error, code: "SYNTAX_ADJACENT", title: "Adjacent Literals",
        msg: |_arena, _resolve, _arg, _loc| {
            "Found extra literal/quote. Did you forget a '+, &, |' or a ';' ?".into()
        }
    },
    WARN_CHECKER_DUPLICATED_VAR => {
        severity: Warning, code: "VAR_DUP", title: "Duplicate Variable",
        msg: |arena, resolve, _arg, loc| {
            let (_, r_idx_u32) = arena.get_stmt_info(StmtId(loc as u32));
            let r_idx = r_idx_u32 as usize;
            let key_idx = if let Some(k) = arena.def_keys.get(r_idx) { *k } else { StrId(0) };
            format!("Variable '{}' redefined", resolve(key_idx.0))
        }
    },
    WARN_CHECKER_BAD_NAMING => {
        severity: Warning, code: "STYLE_NAMING", title: "Bad Naming",
        msg: |arena, resolve, _arg, loc| {
            let idx = arena.def_keys.get(loc).copied().unwrap_or(StrId(0));
            format!("Key '{}' should be in snake_case", resolve(idx.0))
        }
    },
    WARN_PARSER_EXTRA_SEMI => {
        severity: Warning, code: "REDUNDANT_SEMI", title: "Extra Semicolon",
        msg: |_arena, _resolve, _arg, _loc| {
            "Redundant semicolon detected. You can remove it.".into()
        }
    },
});

check_diagnostics!(CheckerGlobal, {
    ERR_CHECKER_SECRET_LEAK => {
        severity: Error, code: "SEC_LEAK", title: "Secret Leak",
        msg: |_arena, _resolve, _arg, loc| {
            format!("Secret leaked into public context at Value #{}", loc)
        }
    },
    ERR_CHECKER_BROKEN_LINK => {
        severity: Error, code: "LINK_BROKEN", title: "Broken Reference",
        msg: |arena, resolve, arg, _loc| {
            let str_idx = arena.ref_data.get(arg as usize).copied().unwrap_or(StrId(0));
            format!("Target '{}' not found in definitions", resolve(str_idx.0))
        }
    },
    ERR_CHECKER_CYCLE_ADDICTION => {
        severity: Error, code: "CIRCULAR_DEP", title: "Circular Dependency",
        msg: |arena, resolve, arg, _loc| {
            let key_idx = arena.def_keys.get(arg as usize).copied().unwrap_or(StrId(0));
            format!("Cycle detected involving: '{}'", resolve(key_idx.0))
        }
    },
    ERR_CHECKER_MACRO_NOT_FOUND => {
        severity: Error, code: "MACRO_404", title: "Macro Not Found",
        msg: |arena, resolve, _arg, loc| {
            let data_idx = arena.val_data.get(loc).copied().unwrap_or(0) as usize;
            let name_idx = arena.call_names.get(data_idx).copied().unwrap_or(StrId(0));
            format!("Macro '!{}' is invoked but not defined", resolve(name_idx.0))
        }
    },
    ERR_CHECKER_MACRO_ARITY => {
        severity: Error, code: "MACRO_ARITY", title: "Arity Mismatch",
        msg: |arena, resolve, arg, loc| {
            let expected = (arg >> 32) as u32;
            let actual = (arg & 0xFFFFFFFF) as u32;
            let data_idx = arena.val_data.get(loc).copied().unwrap_or(0) as usize;
            let name_idx = arena.call_names.get(data_idx).copied().unwrap_or(StrId(0));
            format!("Macro '!{}' expects {} args, got {}", resolve(name_idx.0), expected, actual)
        }
    },
    ERR_CHECKER_MACRO_ARG_TYPE => {
        severity: Error, code: "MACRO_TYPE", title: "Argument Type Mismatch",
        msg: |arena, resolve, arg, _loc| {
            let call_data_idx = arena.val_data.get(arg as usize).copied().unwrap_or(0) as usize;
            let name_idx = arena.call_names.get(call_data_idx).copied().unwrap_or(StrId(0));
            format!("Macro '!{}' argument type mismatch", resolve(name_idx.0))
        }
    },
    ERR_CHECKER_MACRO_RET_MISMATCH => {
        severity: Error, code: "MACRO_RET", title: "Return Mismatch",
        msg: |arena, resolve, arg, _loc| {
            let key_idx = arena.def_keys.get(arg as usize).copied().unwrap_or(StrId(0));
            format!("Variable '{}' expects different macro return type", resolve(key_idx.0))
        }
    },
    ERR_CHECKER_PROPAGATED_SECRET => {
        severity: Error, code: "SEC_EXPORT", title: "Radioactive Export",
        msg: |arena, resolve, _arg, loc| {
            let name = if let Some(BlockContainer::Export(d)) = arena.reserved_blocks.get(loc as usize) {
                resolve(d.name.0)
            } else {
                "Unknown"
            };
            format!("Export '{}' contains derived secrets", name)
        }
    },
    ERR_CHECKER_EXPORT_COLLISION => {
        severity: Error, code: "EXP_COLLISION", title: "Export Collision",
        msg: |arena, resolve, _arg, loc| {
            let name = if let Some(BlockContainer::Export(d)) = arena.reserved_blocks.get(loc as usize) {
                resolve(d.name.0)
            } else {
                "Unknown"
            };
            format!("Export '{}' target collision", name)
        }
    },
    ERR_CHECKER_MERKLE_HEADER => {
        severity: Error, code: "HASH_HEAD", title: "Header Integrity",
        msg: |_arena, _resolve, _arg, _loc| { "Header hash mismatch".into() }
    },
    ERR_CHECKER_MERKLE_BODY => {
        severity: Error, code: "HASH_BODY", title: "Body Integrity",
        msg: |_arena, _resolve, _arg, _loc| { "Passport body hash mismatch".into() }
    },
    ERR_CHECKER_MISSING_HASH => {
        severity: Error, code: "INTEGRITY_FAIL", title: "Integrity Violation",
        msg: |arena, resolve, arg, loc| {
            let is_passport = arg == 1;
            if is_passport {
                let name = if let Some(BlockContainer::Passport(d)) = arena.reserved_blocks.get(loc as usize) {
                    resolve(d.name.0)
                } else {
                    "Unknown"
                };
                format!("Passport '{}' is missing 'bodyHash'", name)
            } else {
                "File header is missing signature".into()
            }
        }
    },
    ERR_CHECKER_MAX_DEPTH => {
        severity: Error, code: "STACK_OVER", title: "Max Depth Exceeded",
        msg: |arena, resolve, _arg, loc| {
            let key_idx = arena.def_keys.get(loc).copied().unwrap_or(StrId(0));
            format!("Definition '{}' is too deep", resolve(key_idx.0))
        }
    },
    ERR_CHECKER_SELF_RELATION => {
        severity: Error, code: "SELF_REL", title: "Self Relation",
        msg: |_arena, _resolve, _arg, _loc| { "Entity refers to itself".into() }
    },
    ERR_HASHER_MISMATCH => {
        severity: Error, code: "INTEGRITY", title: "Hash Mismatch",
        msg: |_arena, _resolve, arg, _loc| {
            let location = match arg { 0 => "File Header", 1 => "Passport Body", _ => "Block" };
            format!("Integrity check failed in {}", location)
        }
    },
});




pub struct BlockIntegrityRule;

impl CheckRuleLocal for BlockIntegrityRule {
    fn name(&self) -> &'static str { "Integrity" }

    fn check_single<'a, S: DataStorage<'a>>(&self, arena: &mut LidrArena<'_, 'a, S>, kind: u8, idx: usize) {
        if kind != STMT_DEF { return; }

        let type_idx = arena.def_types[idx];
        if type_idx.0 != 0 {
            
            let type_name = match arena.get_bytes(type_idx) {
                Some(b) => b,
                None => return,
            };

            let body_val = arena.def_bodies[idx];
            let val_idx = body_val.0 as usize;
            
            if val_idx < arena.val_tags.len() {
                let val_tag = arena.val_tags[val_idx];
                let val_data = arena.val_data[val_idx];

                if !is_compatible(type_name, val_tag) {
                    let span = arena.val_spans[val_idx];
                    report!(arena, ERR_CHECKER_TYPE_MISMATCH, val_idx as u32, idx as u64, (span.start, span.len));
                }

                if let Some(_) = check_numeric_overflow(type_name, val_tag, val_data, arena) {
                    let span = arena.val_spans[val_idx];
                    report!(arena, ERR_CHECKER_NUMERIC_OVERFLOW, val_idx as u32, idx as u64, (span.start, span.len));
                }
            }
        }
    }
}




pub struct ListIntegrityRule;

impl CheckRuleLocal for ListIntegrityRule {
    fn name(&self) -> &'static str { "ListIntegrity" }

    fn check_single<'a, S: DataStorage<'a>>(&self, arena: &mut LidrArena<'_, 'a, S>, kind: u8, idx: usize) {
        if kind != STMT_LIST { return; }

        let type_idx = arena.list_types[idx];
        if type_idx.0 == 0 { return; }

        let type_name = match arena.get_bytes(type_idx) {
             Some(b) => b,
             None => return,
        };

        let Range{start, len} = arena.list_ranges[idx];
        
        for k in 0..len {
            let val_id = arena.list_data[(start + k) as usize];
            let v_idx = val_id.0 as usize;
            
            if v_idx < arena.val_tags.len() {
                let val_tag = arena.val_tags[v_idx];
                let val_data = arena.val_data[v_idx];
                let span = arena.val_spans[v_idx];

                if !is_compatible(type_name, val_tag) {
                    report!(arena, ERR_CHECKER_LIST_TYPE_MISMATCH, v_idx as u32, idx as u64, (span.start, span.len));
                } 
                else if let Some(_) = check_numeric_overflow(type_name, val_tag, val_data, arena) {
                    report!(arena, ERR_CHECKER_NUMERIC_OVERFLOW, v_idx as u32, idx as u64, (span.start, span.len));
                }
            }
        }
    }
}





pub struct DuplicateKeyRule;

impl CheckRuleGlobal for DuplicateKeyRule {
    fn name(&self) -> &'static str { "Duplicates" }

    fn check(&self, ledger: &GlobalLedger, out: &mut GlobalErrorList) {
        let count = ledger.node_names.len();
        if count < 2 { return; }

        let mut seen = crate::gnosis::hash::new_set(count);
        
        for i in 0..count {
            let name_hash_idx = ledger.node_names[i];
            
            if !name_hash_idx.is_valid() { continue; }

            if !seen.insert(name_hash_idx) {
                out.push(GlobalError {
                    node: NodeId::new(i),
                    code: WARN_CHECKER_DUPLICATED_VAR,
                    arg: 0
                });
            }
        }
    }
}




pub struct LinkerRule;

impl CheckRuleBuilder for LinkerRule {
    fn name(&self) -> &'static str { "Linker" }

    fn check<'a, 'bump, 'data, S: DataStorage<'data>>(
        &self, 
        ctx: &mut BuilderContext<'a, 'bump, 'data, S>
    ) {
        let node_count = ctx.ledger.node_names.len();
        
        for i in 0..node_count {
            let source_node = NodeId::new(i);
            
            let loc_packed = ctx.ledger.node_locs[i];
            let (_, local) = GlobalLedger::unpack_loc(loc_packed);
            let def_idx = local.0 as usize;
            
            
            if def_idx >= ctx.arena.def_bodies.len() { continue; }
            let body_val = ctx.arena.def_bodies[def_idx];

            
            LedgerBuilder::scan_for_refs(ctx.arena, body_val, &mut |ref_data_idx| {
                
                if ref_data_idx >= ctx.arena.ref_ranges.len() { return; }
                let range = ctx.arena.ref_ranges[ref_data_idx];
                
                if range.len == 0 { return; }

                
                let root_name_id = ctx.arena.ref_data[range.start as usize];
                let root_bytes = ctx.arena.get_bytes(root_name_id).unwrap_or(b"");
                let root_hash = HashFactory::default().hash_bytes(root_bytes);
                
                let mut curr_node = match ctx.scope_map.get(&(NodeId::NONE, root_hash)) {
                    Some(&n) => n,
                    None => {
                        ctx.errors.push(GlobalError {
                            node: source_node,
                            code: ERR_CHECKER_BROKEN_LINK,
                            arg: 0, 
                        });
                        return;
                    }
                };
                
                
                for k in 1..range.len {
                    let seg_name_id = ctx.arena.ref_data[(range.start + k) as usize];
                    let seg_bytes = ctx.arena.get_bytes(seg_name_id).unwrap_or(b"");
                    let seg_hash = HashFactory::default().hash_bytes(seg_bytes);
                    
                    match ctx.scope_map.get(&(curr_node, seg_hash)) {
                        Some(&next_node) => {
                            curr_node = next_node;
                        },
                        None => {
                            ctx.errors.push(GlobalError {
                                node: source_node,
                                code: ERR_CHECKER_BROKEN_LINK,
                                arg: k as u64,
                            });
                            return;
                        }
                    }
                }
                
                
                ctx.new_edges.push((source_node, curr_node));
            });
        }
    }
}




pub struct CycleRule;

impl CheckRuleGlobal for CycleRule {
    fn name(&self) -> &'static str { "Cycles" }

    fn check(&self, ledger: &GlobalLedger, out: &mut GlobalErrorList) {
        let node_count = ledger.node_names.len();
        if node_count == 0 { return; }

        let mut colors = vec![0u8; node_count]; 
        let mut stack = Vec::new();

        for i in 0..node_count {
            if colors[i] == 0 {
                if Self::detect_cycle(i, ledger, &mut colors, &mut stack) {
                    if let Some(&cycle_node_idx) = stack.last() {
                        
                        out.push(GlobalError {
                            node: NodeId::new(cycle_node_idx),
                            code: ERR_CHECKER_CYCLE_ADDICTION,
                            arg: 0
                        });
                    }
                }
            }
        }
    }
}


impl CycleRule {
    fn detect_cycle(
        curr: usize, 
        ledger: &GlobalLedger, 
        colors: &mut [u8], 
        stack: &mut Vec<usize>
    ) -> bool {
        colors[curr] = 1; 
        stack.push(curr);

        let neighbors = ledger.neighbors(NodeId::new(curr));
        for target in neighbors {
            let t_idx = target.idx();
            if colors[t_idx] == 1 {
                return true; 
            }
            if colors[t_idx] == 0 {
                if Self::detect_cycle(t_idx, ledger, colors, stack) {
                    return true;
                }
            }
        }

        colors[curr] = 2; 
        stack.pop();
        false
    }
}




pub struct CompositionRule;

impl CompositionRule {
    fn validate_value<'a, S: DataStorage<'a>>(arena: &mut LidrArena<'_, 'a, S>, val_id: ValId) {
        let v_idx = val_id.0 as usize;
        if v_idx >= arena.val_tags.len() { return; }
        if arena.val_tags[v_idx] != TAG_COMP { return; }

        let comp_idx = arena.val_data[v_idx] as usize;
        let Range{start, len} = arena.comp_ranges[comp_idx];
        let val_span = arena.val_spans[v_idx];

        if len < 2 { return; }

        let mut has_secret = false;
        let mut has_public_str = false;
        let mut base_family = 0;

        for k in 0..len {
            let term_id = arena.comp_terms_data[(start + k) as usize];
            let t_idx = term_id.0 as usize;
            if t_idx >= arena.val_tags.len() { continue; }
            let tag = arena.val_tags[t_idx];

            if tag == TAG_SECRET { has_secret = true; } 
            else if tag == TAG_STR || tag == TAG_ENV { has_public_str = true; }

            let fam = get_type_family(tag);
            if fam != 0 {
                if base_family == 0 { base_family = fam; } 
                else if base_family != fam {
                    report!(arena, ERR_CHECKER_COMPOSITION_MISMATCH, v_idx as u32, 0, (val_span.start, val_span.len));
                    return; 
                }
            }
        }

        if has_secret && has_public_str {
            report!(arena, ERR_CHECKER_SECRET_LEAK, v_idx as u32, 0, (val_span.start, val_span.len));
        }
    }
}

impl CheckRuleLocal for CompositionRule {
    fn name(&self) -> &'static str { "Composition" }

    fn check_single<'a, S: DataStorage<'a>>(&self, arena: &mut LidrArena<'_, 'a, S>, kind: u8, idx: usize) {
        match kind {
            STMT_DEF => {
                let body = arena.def_bodies[idx]; 
                Self::validate_value(arena, body);
            },
            STMT_LIST => {
                let range = arena.list_ranges[idx]; 
                for k in 0..range.len {
                    let item_id = arena.list_data[(range.start + k) as usize];
                    Self::validate_value(arena, item_id);
                }
            },
            _ => {}
        }
    }
}






















pub struct MacroTypeRule;

impl CheckRuleBuilder for MacroTypeRule {
    fn name(&self) -> &'static str { "MacroTypes" }

    fn check<'a, 'bump, 'data, S: DataStorage<'data>>(
        &self, 
        ctx: &mut BuilderContext<'a, 'bump, 'data, S>
    ) {
        
        
        let mut macro_map = crate::gnosis::hash::HashMap::default();
        
        for (i, &name_idx) in ctx.arena.macro_names.iter().enumerate() {
            if let Some(name_bytes) = ctx.arena.get_bytes(name_idx) {
                let hash = HashFactory::default().hash_bytes(name_bytes);
                macro_map.insert(hash, i);
            }
        }

        let node_count = ctx.ledger.node_names.len();

        
        for i in 0..node_count {
            let node = NodeId::new(i);
            
            
            let loc_packed = ctx.ledger.node_locs[i];
            let (_, local) = GlobalLedger::unpack_loc(loc_packed);
            let def_idx = local.0 as usize;
            
            if def_idx >= ctx.arena.def_types.len() { continue; }
            
            let expected_type_id = ctx.arena.def_types[def_idx];
            let body_val = ctx.arena.def_bodies[def_idx];

            Self::scan_calls(ctx, node, body_val, expected_type_id, &macro_map);
        }
    }
}

impl MacroTypeRule {
    fn scan_calls<'a, 'bump, 'data, S: DataStorage<'data>>(
        ctx: &mut BuilderContext<'a, 'bump, 'data, S>,
        current_node: NodeId,
        val_id: ValId,
        parent_expected_type: StrId, 
        macro_map: &crate::gnosis::hash::HashMap<HashDigest, usize>
    ) {
        let idx = val_id.0 as usize;
        if idx >= ctx.arena.val_tags.len() { return; }

        let tag = ctx.arena.val_tags[idx];
        let data = ctx.arena.val_data[idx] as usize;

        match tag {
            TAG_MACRO_CALL => {
                
                let call_name_idx = ctx.arena.call_names[data];
                let call_name_bytes = match ctx.arena.get_bytes(call_name_idx) {
                    Some(b) => b,
                    None => return, 
                };
                
                let call_hash = HashFactory::default().hash_bytes(call_name_bytes);
                
                
                let macro_idx = match macro_map.get(&call_hash) {
                    Some(&idx) => idx,
                    None => {
                        ctx.errors.push(GlobalError {
                            node: current_node,
                            code: ERR_CHECKER_MACRO_NOT_FOUND,
                            arg: 0,
                        });
                        return;
                    }
                };

                
                
                
                
                if parent_expected_type.0 != 0 {
                    let ret_type_idx = ctx.arena.macro_ret_types[macro_idx];
                    if ret_type_idx != parent_expected_type {
                        
                        
                        
                        if ret_type_idx.0 != 0 {
                             ctx.errors.push(GlobalError {
                                node: current_node,
                                code: ERR_CHECKER_MACRO_RET_MISMATCH,
                                arg: 0,
                            });
                        }
                    }
                }

                
                let Range{start: c_start, len: c_len} = ctx.arena.call_ranges[data];
                let Range{start: d_start, len: d_len} = ctx.arena.macro_args_ranges[macro_idx];

                if c_len != d_len {
                    let info = ((d_len as u64) << 32) | (c_len as u64);
                    ctx.errors.push(GlobalError {
                        node: current_node,
                        code: ERR_CHECKER_MACRO_ARITY,
                        arg: info,
                    });
                } else {
                    
                    for k in 0..c_len {
                        let (_, type_opt_idx) = ctx.arena.macro_args_data[(d_start + k) as usize];
                        
                        
                        if type_opt_idx.0 != 0 {
                            if let Some(expected_bytes) = ctx.arena.get_bytes(type_opt_idx) {
                                let arg_val = ctx.arena.call_args_data[(c_start + k) as usize];
                                let a_idx = arg_val.0 as usize;
                                if a_idx < ctx.arena.val_tags.len() {
                                    let arg_tag = ctx.arena.val_tags[a_idx];
                                    
                                    if !is_compatible(expected_bytes, arg_tag) {
                                        ctx.errors.push(GlobalError {
                                            node: current_node,
                                            code: ERR_CHECKER_MACRO_ARG_TYPE,
                                            arg: k as u64, 
                                        });
                                    }
                                }
                            }
                        }
                    }
                }
                
                
                for k in 0..c_len {
                     Self::scan_calls(ctx, current_node, ctx.arena.call_args_data[(c_start + k) as usize], StrId(0), macro_map);
                }
            },

            
            TAG_BLOCK => {
                if let Some(&Range{start, len}) = ctx.arena.block_ranges.get(data) {
                    for k in 0..len {
                        let stmt = ctx.arena.block_data[(start + k) as usize];
                        let (kind, r_idx) = ctx.arena.get_stmt_info(stmt);
                        if kind == STMT_DEF {
                            
                            let def_type = ctx.arena.def_types[r_idx as usize];
                            Self::scan_calls(ctx, current_node, ctx.arena.def_bodies[r_idx as usize], def_type, macro_map);
                        }
                    }
                }
            },
            TAG_LIST => {
                if let Some(&Range{start, len}) = ctx.arena.list_ranges.get(data) {
                    for k in 0..len {
                        
                        Self::scan_calls(ctx, current_node, ctx.arena.list_data[(start + k) as usize], StrId(0), macro_map);
                    }
                }
            },
            TAG_COMP => {
                if let Some(&Range{start, len}) = ctx.arena.comp_ranges.get(data) {
                    for k in 0..len {
                        Self::scan_calls(ctx, current_node, ctx.arena.comp_terms_data[(start + k) as usize], StrId(0), macro_map);
                    }
                }
            },
            _ => {}
        }
    }
}




pub struct SecurityRule;

impl CheckRuleBuilder for SecurityRule {
    fn name(&self) -> &'static str { "Security" }

    fn check<'a, 'bump, 'data, S: DataStorage<'data>>(
        &self, 
        ctx: &mut BuilderContext<'a, 'bump, 'data, S>
    ) {
        let node_count = ctx.ledger.node_names.len();

        for i in 0..node_count {
            let node = NodeId::new(i);
            
            
            let loc_packed = ctx.ledger.node_locs[i];
            let (_, local) = GlobalLedger::unpack_loc(loc_packed);
            let def_idx = local.0 as usize;
            
            if def_idx >= ctx.arena.def_bodies.len() { continue; }
            let body_val = ctx.arena.def_bodies[def_idx];

            
            Self::scan_val(ctx, node, body_val);
        }
    }
}

impl SecurityRule {
    fn scan_val<'a, 'bump, 'data, S: DataStorage<'data>>(
        ctx: &mut BuilderContext<'a, 'bump, 'data, S>,
        current_node: NodeId,
        val_id: ValId
    ) {
        let idx = val_id.0 as usize;
        if idx >= ctx.arena.val_tags.len() { return; }

        let tag = ctx.arena.val_tags[idx];
        let data = ctx.arena.val_data[idx] as usize;

        match tag {
            TAG_PATH => {
                
                if let Some(path_obj) = ctx.arena.get_path(PathId(data as u32)) {
                    let path = path_obj.as_path();
                    let path_str = path.to_string_lossy();
                    
                    let mut violation_code = 0; 

                    if path.is_absolute() {
                        violation_code = 1; 
                    } else if path_str.starts_with('~') {
                        violation_code = 2; 
                    } else {
                        
                        for component in path.components() {
                            match component {
                                std::path::Component::ParentDir => {
                                    violation_code = 3; 
                                    break;
                                }
                                std::path::Component::RootDir | std::path::Component::Prefix(_) => {
                                    violation_code = 1; 
                                    break;
                                }
                                _ => {}
                            }
                        }
                    }

                    if violation_code != 0 {
                        ctx.errors.push(GlobalError {
                            node: current_node,
                            code: ERR_CHECKER_UNSAFE_PATH,
                            arg: violation_code, 
                        });
                    }
                }
            },
            
            
            TAG_BLOCK => {
                if let Some(&Range{start, len}) = ctx.arena.block_ranges.get(data) {
                    for k in 0..len {
                        let stmt = ctx.arena.block_data[(start + k) as usize];
                        let (kind, r_idx) = ctx.arena.get_stmt_info(stmt);
                        if kind == STMT_DEF {
                            Self::scan_val(ctx, current_node, ctx.arena.def_bodies[r_idx as usize]);
                        }
                    }
                }
            },
            TAG_LIST => {
                if let Some(&Range{start, len}) = ctx.arena.list_ranges.get(data) {
                    for k in 0..len {
                        Self::scan_val(ctx, current_node, ctx.arena.list_data[(start + k) as usize]);
                    }
                }
            },
            TAG_COMP => {
                if let Some(&Range{start, len}) = ctx.arena.comp_ranges.get(data) {
                    for k in 0..len {
                        Self::scan_val(ctx, current_node, ctx.arena.comp_terms_data[(start + k) as usize]);
                    }
                }
            },
            _ => {}
        }
    }
}




pub struct ReservedNameRule;

impl CheckRuleLocal for ReservedNameRule {
    fn name(&self) -> &'static str { "ReservedNames" }

    fn check_single<'a, S: DataStorage<'a>>(&self, arena: &mut LidrArena<'_, 'a, S>, kind: u8, idx: usize) {
        let (key_idx, span) = match kind {
            STMT_DEF => (arena.def_keys[idx], arena.def_spans[idx]),
            STMT_LIST => (arena.list_keys[idx], arena.list_spans[idx]),
            STMT_MACRO => (arena.macro_names[idx], arena.macro_spans[idx]),
            _ => return,
        };

        let key = match arena.get_bytes(key_idx) {
            Some(k) => k,
            None => return,
        };
        
        if is_reserved(key) {
            let context = match kind { STMT_DEF => 0, STMT_LIST => 1, _ => 2 };
            report!(arena, ERR_CHECKER_RESERVED_NAME, idx as u32, context, (span.start, span.len));
        }
    }
}





























































pub struct MaxNestingDepthRule;

impl CheckRuleGlobal for MaxNestingDepthRule {
    fn name(&self) -> &'static str { "MaxDepth" }

    fn check(&self, ledger: &GlobalLedger, out: &mut GlobalErrorList) {
        let max_depth = 32;
        let node_count = ledger.node_names.len();
        
        
        
        
        
        for i in 0..node_count {
            let node = NodeId::new(i);
            if let Err(depth) = check_depth_graph(node, ledger, 0, max_depth) {
                out.push(GlobalError {
                    node,
                    code: ERR_CHECKER_MAX_DEPTH,
                    arg: depth as u64
                });
            }
        }
    }
}

fn check_depth_graph(node: NodeId, ledger: &GlobalLedger, current: u32, limit: u32) -> Result<(), u32> {
    if current > limit { return Err(current); }
    
    for neighbor in ledger.neighbors(node) {
        
        
        
        
        check_depth_graph(neighbor, ledger, current + 1, limit)?;
    }
    Ok(())
}




pub struct SelfRelationRule;

impl CheckRuleGlobal for SelfRelationRule {
    fn name(&self) -> &'static str { "SelfRef" }

    fn check(&self, ledger: &GlobalLedger, out: &mut GlobalErrorList) {
        let count = ledger.node_names.len();
        
        for i in 0..count {
            let node = NodeId::new(i);
            let neighbors = ledger.neighbors(node);
            
            for target in neighbors {
                if target == node {
                    out.push(GlobalError {
                        node,
                        code: ERR_CHECKER_SELF_RELATION,
                        arg: 0
                    });
                }
            }
        }
    }
}






























pub struct NamingConventionRule;

impl CheckRuleLocal for NamingConventionRule {
    fn name(&self) -> &'static str { "Naming" }

    fn check_single<'a, S: DataStorage<'a>>(&self, arena: &mut LidrArena<'_, 'a, S>, kind: u8, idx: usize) {
        if kind != STMT_DEF { return; }
        
        let key_idx = arena.def_keys[idx];
        let key = match arena.get_bytes(key_idx) {
            Some(k) => k,
            None => return,
        };
        
        for &b in key {
            if b >= b'A' && b <= b'Z' {
                let span = arena.def_spans[idx];
                report!(arena, WARN_CHECKER_BAD_NAMING, idx as u32, 0, (span.start, span.len));
                break;
            }
        }
    }
}


pub struct SensitiveKeyRule;

impl CheckRuleLocal for SensitiveKeyRule {
    fn name(&self) -> &'static str { "SensitiveData" }

    fn check_single<'a, S: DataStorage<'a>>(&self, arena: &mut LidrArena<'_, 'a, S>, kind: u8, idx: usize) {
        if kind != STMT_DEF { return; }

        let body_val = arena.def_bodies[idx];
        let v_idx = body_val.0 as usize;
        let tag = arena.val_tags[v_idx];

        if tag == TAG_SECRET || tag == TAG_ENV || tag == TAG_REF { return; }

        let key_idx = arena.def_keys[idx];
        let key = match arena.get_bytes(key_idx) {
            Some(k) => k,
            None => return,
        };

        let triggers = [b"password"];
        
        for t in triggers {
            if key.windows(t.len()).any(|window| window == t) {
                let span = arena.def_spans[idx];
                report!(arena, ERR_CHECKER_UNPROTECTED_SECRET, idx as u32, 0, (span.start, span.len));
                break;
            }
        }
    }
}



#[inline(always)]
fn get_type_family(tag: u8) -> u8 {
    match tag {
        TAG_I64 | TAG_U64 | TAG_I32 | TAG_U32 | TAG_I16 | TAG_U16 | TAG_I8 | TAG_U8 |
        TAG_F64 | TAG_F32 | TAG_F16 | TAG_F128 | TAG_ISIZE | TAG_USIZE | TAG_EXTENDED_INT | TAG_EXTENDED_FLOAT => 1,
        TAG_STR | TAG_PATH | TAG_SECRET | TAG_ENV | TAG_VER | TAG_HASH => 2,
        TAG_BOOL_TRUE | TAG_BOOL_FALSE => 3,
        _ => 0, 
    }
}

#[inline(always)]
fn is_compatible(type_name: &[u8], tag: u8) -> bool {
    let b = type_name;
    if tag == TAG_I64 {
        if matches!(b, b"f32" | b"f64" | b"f16" | b"f128" | b"float") { return true; }
        return matches!(b, b"u8" | b"u16" | b"u32" | b"u64" | b"u128" | b"usize" |
            b"i8" | b"i16" | b"i32" | b"i64" | b"i128" | b"isize" | b"int");
    }
    match b {
        b"u8" => tag == TAG_U8,
        b"u16" => matches!(tag, TAG_U8 | TAG_U16), 
        b"u32" => matches!(tag, TAG_U8 | TAG_U16 | TAG_U32),
        b"u64" => matches!(tag, TAG_U8 | TAG_U16 | TAG_U32 | TAG_U64 | TAG_USIZE),
        b"u128" => matches!(tag, TAG_U8 | TAG_U16 | TAG_U32 | TAG_U64 | TAG_USIZE | TAG_U128),
        b"usize" => matches!(tag, TAG_U8 | TAG_U16 | TAG_U32 | TAG_USIZE),
        b"i8" => tag == TAG_I8,
        b"i16" => matches!(tag, TAG_I8 | TAG_I16),
        b"i32" | b"int" => matches!(tag, TAG_I8 | TAG_I16 | TAG_I32),
        b"i64" => matches!(tag, TAG_I8 | TAG_I16 | TAG_I32 | TAG_I64 | TAG_ISIZE),
        b"i128" => matches!(tag, TAG_I8 | TAG_I16 | TAG_I32 | TAG_I64 | TAG_ISIZE | TAG_I128),
        b"isize" => matches!(tag, TAG_I8 | TAG_I16 | TAG_I32 | TAG_ISIZE),
        b"f16" => tag == TAG_F16,
        b"f32" | b"float" => matches!(tag, TAG_F16 | TAG_F32),
        b"f64" => matches!(tag, TAG_F16 | TAG_F32 | TAG_F64),
        b"f128" => matches!(tag, TAG_F16 | TAG_F32 | TAG_F64 | TAG_F128),
        b"str" | b"string" => matches!(tag, TAG_STR | TAG_ENV | TAG_SECRET),
        b"bool" => matches!(tag, TAG_BOOL_TRUE | TAG_BOOL_FALSE),
        b"block" => tag == TAG_BLOCK,
        _ => true,
    }
}

struct NumBounds { min: i128, max: i128, is_unsigned: bool }
macro_rules! def_bounds { ($t:ty) => { NumBounds { min: <$t>::MIN as i128, max: <$t>::MAX as i128, is_unsigned: <$t>::MIN == 0 } }; }
fn get_bounds(type_name: &[u8]) -> Option<NumBounds> {
    match type_name {
        b"u8" => Some(def_bounds!(u8)), b"u16" => Some(def_bounds!(u16)), b"u32" => Some(def_bounds!(u32)),
        b"u64" => Some(def_bounds!(u64)), b"u128" => Some(NumBounds { min: 0, max: i128::MAX, is_unsigned: true }),
        b"usize" => Some(def_bounds!(usize)), b"i8" => Some(def_bounds!(i8)), b"i16" => Some(def_bounds!(i16)),
        b"i32" => Some(def_bounds!(i32)), b"i64" => Some(def_bounds!(i64)), b"i128" => Some(def_bounds!(i128)),
        b"isize" => Some(def_bounds!(isize)), _ => None
    }
}
fn check_numeric_overflow<'a, S: DataStorage<'a>>(type_name: &[u8], tag: u8, data: u64, arena: &LidrArena<'_, 'a, S>) -> Option<String> {
    let bounds = match get_bounds(type_name) {
        Some(b) => b,
        None => return None, 
    };
    let val: i128 = match tag {
        TAG_I64 => (data as i64) as i128, TAG_U64 => data as i128,
        TAG_EXTENDED_INT => {
            arena.get_int(IntId(data as u32))
                .and_then(|v| v.as_i64())
                .map(|v| v as i128)
                .unwrap_or(0)
        },
        _ => return None
    };
    if val < bounds.min || val > bounds.max {
        if bounds.is_unsigned && val < 0 { return Some(format!("Cannot assign negative {} to unsigned type", val)); }
        return Some(format!("Overflow: {} does not fit", val));
    }
    None
}
#[inline(always)] fn is_reserved(key: &[u8]) -> bool { RESERVED_KEYWORDS.contains(&key) }

fn is_tainted<'a, S: DataStorage<'a>>(arena: &LidrArena<'_, 'a, S>, val_id: ValId, def_map: &HashMap<&[u8], usize>, cache: &mut HashMap<usize, u8>) -> bool {
    let idx = val_id.0 as usize;
    if let Some(&status) = cache.get(&idx) { return status == 2; }
    cache.insert(idx, 1);
    if idx >= arena.val_tags.len() { return false; }
    let tag = arena.val_tags[idx];
    let data = arena.val_data[idx] as usize;
    let result = match tag {
        TAG_SECRET => true,
        TAG_REF => {
            if let Some(&Range{start, len}) = arena.ref_ranges.get(data) {
                if len > 0 {
                    let root_id = arena.ref_data[start as usize];
                    if let Some(root_name) = arena.get_bytes(root_id) {
                         if let Some(&def_idx) = def_map.get(root_name) { 
                             is_tainted(arena, arena.def_bodies[def_idx], def_map, cache) 
                         } else { false }
                    } else { false }
                } else { false }
            } else { false }
        },
        TAG_COMP => {
            let mut t = false;
            if let Some(&Range{start, len}) = arena.comp_ranges.get(data) {
                for k in 0..len { if is_tainted(arena, arena.comp_terms_data[(start + k) as usize], def_map, cache) { t = true; break; } }
            }
            t
        },
        TAG_LIST => {
            let mut t = false;
            if let Some(&Range{start, len}) = arena.list_ranges.get(data) {
                for k in 0..len { if is_tainted(arena, arena.list_data[(start + k) as usize], def_map, cache) { t = true; break; } }
            }
            t
        },
        TAG_BLOCK => {
            let mut t = false;
            if let Some(&Range{start, len}) = arena.block_ranges.get(data) {
                for k in 0..len {
                    let stmt_id = arena.block_data[(start + k) as usize];
                    
                    let (kind, r_idx) = arena.get_stmt_info(stmt_id);
                    
                    if kind == STMT_DEF {
                        if is_tainted(arena, arena.def_bodies[r_idx as usize], def_map, cache) { 
                            t = true; break; 
                        }
                    }
                }
            }
            t
        },
        TAG_MACRO_CALL => {
             let mut t = false;
             if let Some(&Range{start, len}) = arena.call_ranges.get(data) {
                for k in 0..len { if is_tainted(arena, arena.call_args_data[(start + k) as usize], def_map, cache) { t = true; break; } }
             }
             t
        },
        _ => false
    };
    cache.insert(idx, if result { 2 } else { 1 });
    result
}

fn collect_deps_recursive<'a, S: DataStorage<'a>>(arena: &LidrArena<'_, 'a, S>, val_id: ValId, key_map: &HashMap<&[u8], usize>, deps: &mut Vec<usize>) {
    let idx = val_id.0 as usize;
    if idx >= arena.val_tags.len() { return; }
    let tag = arena.val_tags[idx];
    let data = arena.val_data[idx] as usize;
    match tag {
        TAG_REF => {
            if let Some(&Range{start, len}) = arena.ref_ranges.get(data) {
                if len > 0 {
                    let root_id = arena.ref_data[start as usize];
                    if let Some(root_name) = arena.get_bytes(root_id) {
                         if let Some(&target_idx) = key_map.get(root_name) { deps.push(target_idx); }
                    }
                }
            }
        },
        TAG_COMP => {
            if let Some(&Range{start, len}) = arena.comp_ranges.get(data) {
                for i in 0..len { collect_deps_recursive(arena, arena.comp_terms_data[(start + i) as usize], key_map, deps); }
            }
        },
        TAG_MACRO_CALL => {
            if let Some(&Range{start, len}) = arena.call_ranges.get(data) {
                for i in 0..len { collect_deps_recursive(arena, arena.call_args_data[(start + i) as usize], key_map, deps); }
            }
        },
        TAG_MACRO_DEF => {
            if let Some(&body_id) = arena.macro_bodies.get(data) {
                let block_idx = body_id.0 as usize;
                if let Some(&Range{start, len}) = arena.block_ranges.get(block_idx) {
                     for i in 0..len {
                        let stmt_id = arena.block_data[(start + i) as usize];
                        
                        let (kind, r_idx) = arena.get_stmt_info(stmt_id);
                        
                        if kind == STMT_DEF {
                            collect_deps_recursive(arena, arena.def_bodies[r_idx as usize], key_map, deps);
                        }
                    }
                }
            }
        },
        TAG_LIST => {
            if let Some(&Range{start, len}) = arena.list_ranges.get(data) {
                for i in 0..len { collect_deps_recursive(arena, arena.list_data[(start + i) as usize], key_map, deps); }
            }
        },
        TAG_BLOCK => {
            if let Some(&Range{start, len}) = arena.block_ranges.get(data) {
                for i in 0..len {
                    let stmt_id = arena.block_data[(start + i) as usize];
                    
                    let (kind, r_idx) = arena.get_stmt_info(stmt_id);
                    
                    if kind == STMT_DEF {
                        collect_deps_recursive(arena, arena.def_bodies[r_idx as usize], key_map, deps);
                    }
                }
            }
        },
        _ => {}
    }
}

fn detect_cycle(curr: usize, adj: &[Vec<usize>], colors: &mut [u8], stack: &mut Vec<usize>) -> bool {
    colors[curr] = 1;
    stack.push(curr);
    for &neighbor in &adj[curr] {
        if colors[neighbor] == 1 { return true; }
        if colors[neighbor] == 0 { if detect_cycle(neighbor, adj, colors, stack) { return true; } }
    }
    colors[curr] = 2;
    stack.pop();
    false
}

fn check_depth_recursive<'a, S: DataStorage<'a>>(arena: &LidrArena<'_, 'a, S>, val_id: ValId, current: u32, limit: u32) -> std::result::Result<(), u32> {
    if current > limit { return Err(current); }
    let idx = val_id.0 as usize;
    if idx >= arena.val_tags.len() { return Ok(()); }
    let tag = arena.val_tags[idx];
    let data = arena.val_data[idx] as usize;
    match tag {
        TAG_BLOCK => {
            if let Some(&Range{start, len}) = arena.block_ranges.get(data) {
                for i in 0..len {
                    let stmt_id = arena.block_data[(start + i) as usize];
                    
                    let (kind, r_idx_u32) = arena.get_stmt_info(stmt_id);
                    let idx = r_idx_u32 as usize;

                    if kind == STMT_DEF {
                        check_depth_recursive(arena, arena.def_bodies[idx], current + 1, limit)?;
                    } else if kind == STMT_LIST {
                        let Range{start: ls, len: ll} = arena.list_ranges[idx];
                        for k in 0..ll { 
                            check_depth_recursive(arena, arena.list_data[(ls + k) as usize], current + 1, limit)?; 
                        }
                    }
                }
            }
        },
        TAG_LIST => {
            if let Some(&Range{start, len}) = arena.list_ranges.get(data) {
                for i in 0..len { check_depth_recursive(arena, arena.list_data[(start + i) as usize], current + 1, limit)?; }
            }
        },
        _ => {}
    }
    Ok(())
}

fn find_key_in_block<'a, S: DataStorage<'a>>(arena: &LidrArena<'_, 'a, S>, val_id: ValId, key_to_find: &[u8]) -> Option<ValId> {
    let idx = val_id.0 as usize;
    if idx >= arena.val_tags.len() { return None; }
    if arena.val_tags[idx] != TAG_BLOCK { return None; }
    let block_idx = arena.val_data[idx] as usize;
    if block_idx >= arena.block_ranges.len() { return None; }
    let Range{start, len} = arena.block_ranges[block_idx];
    for i in 0..len {
        let stmt_id = arena.block_data[(start + i) as usize];
        
        let (kind, r_idx) = arena.get_stmt_info(stmt_id);
        
        if kind == STMT_DEF {
            let def_idx = r_idx as usize;
            let key_idx = arena.def_keys[def_idx];
            if let Some(key) = arena.get_bytes(key_idx) {
                if key == key_to_find { return Some(arena.def_bodies[def_idx]); }
            }
        }
    }
    None
}

fn are_values_semantically_equal<'a, S: DataStorage<'a>>(arena: &LidrArena<'_, 'a, S>, v1: ValId, v2: ValId) -> bool {
    let i1 = v1.0 as usize; let i2 = v2.0 as usize;
    let tag1 = arena.val_tags[i1]; let tag2 = arena.val_tags[i2];
    if tag1 != tag2 { return false; }
    let d1 = arena.val_data[i1] as usize; let d2 = arena.val_data[i2] as usize;
    match tag1 {
        TAG_REF => {
            let Range{start: s1, len: l1} = arena.ref_ranges[d1];
            let Range{start: s2, len: l2} = arena.ref_ranges[d2];
            if l1 != l2 { return false; }
            for k in 0..l1 {
                if arena.ref_data[(s1 + k) as usize] != arena.ref_data[(s2 + k) as usize] { return false; }
            }
            true
        },
        TAG_STR | TAG_ENV => d1 == d2,
        _ => d1 == d2,
    }
}
