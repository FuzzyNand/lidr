use crate::gnosis::gets::DataStorage;
use crate::point::dispatch::{
    get_span, lookup_start_handler, lookup_term_handler, lookup_list_handler,
    COMP_OP_LOOKUP, LIST_ACTIONS, VALUE_NEXT_DISPATCH
};
use crate::point::manager::MutationDriver;
use crate::{report};

use crate::gnosis::prelude::*;

use crate::gnosis::hash::{DefaultHasher, HashDigest};
use crate::point::gets::reserved::{BlockContainer, ReservedBlockFactory};
use crate::point::custom_blocks::PassportBlockFactory;
use crate::gnosis::num::ParsedNumber;
use crate::gnosis::hash::traits::HashEngine;

use crate::gnosis::version::{parse_version, scan_version_str};

use crate::gnosis::scan::types::{Cursor, ScannerAlgo};
use crate::gnosis::scan::service::{
    arena_put_float_val, arena_put_int_val, eat_byte, eat_bytes, eat_terminator, fast_check_type_sep, peek_keyword, peek_version, scan_identifier_unchecked, scan_number, skip_ws
};

use crate::point::gets::syntax::*;
use crate::point::gets::constants::*;

pub struct FastParser<'a, 'bump, 'r, A: ScannerAlgo, D:  MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool> {
    pub cursor: Cursor<'a>,
    pub arena: &'r mut LidrArena<'bump, 'a, S>,
    pub algo: A,
    pub driver: D, 
    pub loader: Option<&'r mut dyn FnMut(&mut LidrArena<'bump, 'a, S>) -> Result<()>>,
    pub hasher_stack: Vec<DefaultHasher>,
}

impl<'a, 'bump, 'r, A: ScannerAlgo, D:  MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool> FastParser<'a, 'bump, 'r, A, D, S, STREAM> {

    pub fn new(input: &'a str, arena: &'r mut LidrArena<'bump, 'a, S>, algo: A, driver: D) -> Self {
        Self {
            cursor: Cursor::new(input.as_bytes()),
            arena,
            algo,
            driver,
            loader: None,
            hasher_stack: vec![DefaultHasher::default()],
        }
    } 

    pub fn parse_fragment(&mut self) -> Result<()> {
        skip_ws(&mut self.cursor, &self.algo);
        
        
        if self.cursor.peek_and_advance_bytes(KW_LIDR_START) {
            loop {
                skip_ws(&mut self.cursor, &self.algo);
                if eat_byte(&mut self.cursor, TOK_TERMINATOR) { break; }

                let start_offset = self.cursor.offset();

                
                if eat_byte(&mut self.cursor, TOK_HASH) {
                    let hash_str = unsafe { scan_identifier_unchecked(&mut self.cursor, &self.algo) };
                    if hash_str.is_empty() { return self.err_unexpected(EXP_ID); }
                    match HashDigest::from_hex(hash_str) {
                        Ok(hash) => {
                            let hash_id = self.arena.put_hash(hash);
                            self.arena.head_passport_hashes.push(hash_id);
                        },
                        Err(_) => {
                            let span = self.cursor.span_from(start_offset);
                            report!(self.arena, ERR_PARSER_INVALID_LIT, 0, LIT_ERR_BAD_HASH, span);
                            bail!("Invalid Header Hash");
                        }
                    }
                    continue;
                }

                
                if self.cursor.curr_char() == TOK_VERSION && peek_version(&mut self.cursor, &TOK_VERSION) {
                    match scan_version_str(&mut self.cursor) {
                        Ok(ver_str) => {
                            match parse_version(ver_str) {
                                Ok(ver) => {
                                    let idx = self.arena.put_version(ver);
                                    self.arena.head_passport_versions.push(idx);
                                },
                                Err(_) => {
                                    let span = self.cursor.span_from(start_offset);
                                    report!(self.arena, ERR_PARSER_INVALID_LIT, 0, LIT_ERR_BAD_VER, span);
                                    bail!("Invalid Header Version");
                                }
                            }
                        },
                        Err(_) => {
                            let span = self.cursor.span_from(start_offset);
                            report!(self.arena, ERR_PARSER_INVALID_LIT, 0, LIT_ERR_BAD_VER, span);
                            bail!("Bad Version Syntax");
                        }
                    }
                    continue;
                }

                if self.cursor.is_eof() {
                    let span = (self.cursor.offset(), 0);
                    report!(self.arena, ERR_PARSER_EOF, 0, 0, span);
                    bail!("Unexpected EOF in Header");
                }
                return self.err_unexpected(EXP_HASH | EXP_VERSION | EXP_SEMI);
            }
        }

        
        skip_ws(&mut self.cursor, &self.algo);
        let p_start = self.cursor.offset();
        
        if peek_keyword(&mut self.cursor, KW_PASSPORT_FULL) {
            
            unsafe { self.cursor.advance(KW_PASSPORT_FULL.len()); }

            self.parse_reserved(PassportBlockFactory)?;

            
            if let Some(&header_hash_id) = self.arena.head_passport_hashes.first() {
                if header_hash_id != HashId(0) {
                    if let Some(BlockContainer::Passport(passport)) = self.arena.reserved_blocks.last() {
                        
                        let actual_hash_id = passport.body_hash;
                        
                        let expected = self.arena.resolve_hash(header_hash_id);
                        let actual = self.arena.resolve_hash(actual_hash_id);

                        if expected != actual {
                            let span = get_span(&self, p_start);
                            report!(self.arena, ERR_CHECKER_MERKLE_BODY, 0, 0, (span.start, span.len));
                            
                            let exp_str = expected.map(|h| h.to_hex()).unwrap_or("NONE".into());
                            let act_str = actual.map(|h| h.to_hex()).unwrap_or("NONE".into());

                            bail!(
                                "⛔ SECURITY ALERT: Passport Hash Mismatch!\n   Header claim: {}\n   Actual body:  {}", 
                                exp_str, act_str
                            );
                        }
                    }
                }
            }

            if let Some(h) = self.hasher_stack.first_mut() {
                h.reset(); 
            }

        } else {
            let span = (p_start, 0);
            report!(self.arena, ERR_PARSER_MISSING_MANDATORY, 0, 0, span);
            bail!("Missing mandatory 'passport^' block after header");
        }

        
        while !self.cursor.is_eof() {
            skip_ws(&mut self.cursor, &self.algo);
            if self.cursor.is_eof() { break; }

            if self.cursor.peek_and_advance_bytes(KW_LIDR_END) { 
                if self.cursor.curr_char() == TOK_TERMINATOR {
                    unsafe { self.cursor.advance(1); }
                }
                break; 
            }
            
            self.parse_stmt()?;
        }

        Ok(())
    } 

    fn parse_stmt(&mut self) -> Result<Option<StmtId>> {
        skip_ws(&mut self.cursor, &self.algo);
        if self.cursor.is_eof() { return Ok(None); }
        
        let start_offset = self.cursor.offset();
        let start_char = self.cursor.curr_char();
        
        let handler = lookup_start_handler::<A, D, S, STREAM>(start_char);
        
        handler(self, start_offset)
    } 

     pub fn parse_chunk_body(&mut self) -> Result<()> {
        
        while !self.cursor.is_eof() {
            skip_ws(&mut self.cursor, &self.algo);
            if self.cursor.is_eof() { break; }

            
            if self.cursor.peek_and_advance_bytes(KW_LIDR_END) { 
                if self.cursor.curr_char() == TOK_TERMINATOR {
                    unsafe { self.cursor.advance(1); }
                }
                break; 
            }
            
            
            
            
            
            
            match self.parse_stmt() {
                Ok(_) => {},
                Err(_) => {
                    
                    
                    
                    self.resync_to_next_stmt();
                }
            }
        }
        Ok(())
    }

    
    fn resync_to_next_stmt(&mut self) {
        unsafe {
            let start = self.cursor.ptr;
            let end = self.cursor.end;
            
            if let Some(offset) = crate::gnosis::memchr::memchr(TOK_TERMINATOR, std::slice::from_raw_parts(start, end.offset_from(start) as usize)) {
                self.cursor.advance(offset + 1);
            } else {
                
                self.cursor.ptr = end;
            }
        }
    }

    pub fn parse_reserved<F: ReservedBlockFactory>(&mut self, factory: F) -> Result<()> {
        
        
        let bump_ptr = self.arena.bump as *const crate::gnosis::bump::Bump;
        let bump_ref = unsafe { &*bump_ptr };

        let container = factory.parse(self, bump_ref)?;
        
        
        self.arena.reserved_blocks.push(container);
        Ok(())
    } 

    pub fn parse_value(&mut self) -> Result<ValId> { 
        
        skip_ws(&mut self.cursor, &self.algo);
        let lhs = self.parse_term()?; 
        
        
        if self.arena.val_tags[lhs.0 as usize] == TAG_MACRO_DEF {
            return Ok(lhs);
        }

        
        skip_ws(&mut self.cursor, &self.algo);
        let next_char = self.cursor.curr_char();
        let action = VALUE_NEXT_DISPATCH[next_char as usize];

        
        if action == ACT_VAL_END {
            return Ok(lhs);
        }

        
        if action == ACT_VAL_ADJ {
            let span = (self.cursor.offset(), 1); 
            report!(self.arena, ERR_PARSER_ADJACENT_LIT, 0, 0, span);
            bail!("Adjacent literals: expected operator or terminator");
        }

        
        let start = self.arena.comp_terms_data.len() as u32;
        self.arena.comp_terms_data.push(lhs);
        let mut len = 1;
        
        loop {
            
            let op_char = self.cursor.curr_char();
            let op_code = COMP_OP_LOOKUP[op_char as usize];
            
            unsafe { self.cursor.advance(1); } 
            
            self.arena.comp_ops_data.push(CompOp(op_code));
            
            
            skip_ws(&mut self.cursor, &self.algo);
            let rhs = self.parse_term()?;
            self.arena.comp_terms_data.push(rhs);
            len += 1;
            
            
            skip_ws(&mut self.cursor, &self.algo);
            let next = self.cursor.curr_char();
            let next_act = VALUE_NEXT_DISPATCH[next as usize];
            
            if next_act == ACT_VAL_END { break; }
            
            if next_act == ACT_VAL_ADJ {
                let span = (self.cursor.offset(), 1); 
                report!(self.arena, ERR_PARSER_ADJACENT_LIT, 0, 0, span);
                bail!("Adjacent literals in composition");
            }
            
            
        }
        
        let first_span = self.arena.val_spans[lhs.0 as usize];
        let final_end = self.cursor.offset();
        let final_span = Range::new(first_span.start, final_end - first_span.start);

        let idx = self.arena.put_comp(start, len, final_span);
        Ok(self.arena.add_val(TAG_COMP, idx.0 as u64, final_span))
    } 

    pub fn parse_relation(&mut self, left: ValId, op_char: u8, start: u32) -> Result<Option<StmtId>> {
        unsafe { self.cursor.advance(1); } 
        let op_code = if op_char == TOK_REL_IN { R_IN } else { R_OUT };
        
        skip_ws(&mut self.cursor, &self.algo);
        let right = self.parse_value()?;
        
        eat_terminator(&mut self.cursor, TOK_TERMINATOR, &self.algo)?;
        
        let end = self.cursor.offset();
        let span = Range::new(start, end - start);
        
        Ok(Some(self.arena.add_rel(left, op_code, right, span, &mut self.driver, &mut self.hasher_stack)))
    }      

    #[inline(always)]
    pub fn parse_flat_block(&mut self) -> Result<BlockId> {
        
        let mut block_hasher = self.hasher_stack.pop().unwrap_or_default();
        
        
        let (start, len) = self.parse_block_body_direct()?;
        self.err_terminator()?;
        
        let stmts_slice = unsafe {
            std::slice::from_raw_parts(self.arena.block_data.as_ptr().add(start as usize), len as usize)
        };

        
        
        
        for stmt in stmts_slice {
            let (kind, r_idx_u32) = self.arena.get_stmt_info(*stmt);
            let r_idx = r_idx_u32 as usize;
            
            
            let child_hash_id = match kind {
                 STMT_DEF => self.arena.def_hashes.get(r_idx).copied(),
                 STMT_LIST => self.arena.list_hashes.get(r_idx).copied(),
                 STMT_REL => self.arena.rel_hashes.get(r_idx).copied(),
                 STMT_MACRO => self.arena.macro_hashes.get(r_idx).copied(),
                 _ => None
            };
            
            if let Some(h_id) = child_hash_id {
                if let Some(digest) = self.arena.get_hash(h_id) {
                    block_hasher.update(digest.as_bytes());
                }
            }
        }
        
        let block_digest = block_hasher.finalize_reset();
        
        
        self.hasher_stack.push(block_hasher);
        
        let block_id = self.arena.put_block_with_hash(stmts_slice, block_digest);
        Ok(block_id)
    }
    
    #[inline(always)]
    pub fn parse_block_body_direct(&mut self) -> Result<(u32, u32)> {
        let start = self.arena.block_data.len() as u32;
        
        loop {
            skip_ws(&mut self.cursor, &self.algo);
            if self.cursor.is_eof() { break; }
            
            let char = self.cursor.curr_char();
            if char == TOK_TERMINATOR { 
                break; 
            }
            
            if char == TOK_KW_LIDR_END && self.cursor.peek_bytes(KW_LIDR_END) { 
                break; 
            } 

            if let Some(s) = self.parse_stmt()? { 
                self.arena.block_data.push(s); 
            }
        }
        
        let end = self.arena.block_data.len() as u32;
        Ok((start, end - start))
    } 
    
    pub fn parse_number(&mut self) -> Result<ValId> {
        let start = self.cursor.offset();
        let res = scan_number(&mut self.cursor)?;
        let end = self.cursor.offset();
        let span = Range::new(start, end - start);

        match res {
            ParsedNumber::Int(i) => Ok(arena_put_int_val(self.arena, i, span)),
            ParsedNumber::Float(f) => Ok(arena_put_float_val(self.arena, f, span)),
        }
    } 

    fn parse_term(&mut self) -> Result<ValId> {
        if self.cursor.is_eof() { 
            let span = (self.cursor.offset(), 0);
            report!(self.arena, ERR_PARSER_EOF, 0, 0, span);
            bail!("EOF in term"); 
        }
        
        let b = unsafe { self.cursor.curr_unchecked() };

        let handler = lookup_term_handler::<A, D, S, STREAM>(b);
        handler(self)
    } 

    pub fn parse_list(&mut self, key_idx: StrId, incoming_type_idx: StrId, start: u32) -> Result<Option<StmtId>> {
        let start_idx = self.arena.list_data.len() as u32;
        let mut count = 0;
        let mut final_type_idx = incoming_type_idx;
        
        skip_ws(&mut self.cursor, &self.algo);
        
        if fast_check_type_sep(&mut self.cursor, &self.algo) {
            skip_ws(&mut self.cursor, &self.algo);
            let type_str = unsafe { scan_identifier_unchecked(&mut self.cursor, &self.algo) };
            if type_str.is_empty() { return self.err_unexpected(EXP_ID); }
            final_type_idx = self.arena.put_bytes(type_str.as_bytes());
        }

        loop {
            skip_ws(&mut self.cursor, &self.algo);
            
            let char = self.cursor.curr_char();
            let action = LIST_ACTIONS[char as usize];

            if action == ACT_LST_END {
                unsafe { self.cursor.advance(1); } 
                break;
            } else if action != ACT_LST_ITEM {
                return self.err_unexpected(EXP_LIST_ITEM | EXP_SEMI);
            }

            unsafe { self.cursor.advance(1); } 
            skip_ws(&mut self.cursor, &self.algo);
            
            let item_start_char = self.cursor.curr_char();

            let handler = lookup_list_handler::<A, D, S, STREAM>(item_start_char);
            
            let val_id = handler(self)?;
            
            self.arena.list_data.push(val_id);
            count += 1;
        }

        let end = self.cursor.offset();
        let span = Range::new(start, end - start);
        
        Ok(Some(self.arena.add_list(key_idx, final_type_idx, start_idx, count, span, &mut self.driver, &mut self.hasher_stack)))
    }  

    pub fn parse_named_macro_stmt(&mut self, start: u32) -> Result<Option<StmtId>> {
        unsafe { self.cursor.advance(1); } 
        skip_ws(&mut self.cursor, &self.algo);

        let name = unsafe { scan_identifier_unchecked(&mut self.cursor, &self.algo) };
        if name.is_empty() { return self.err_unexpected(EXP_ID); }
        skip_ws(&mut self.cursor, &self.algo);

        let val_id = self.parse_macro_def_body(Some(name), start)?;
        let macro_idx = self.arena.val_data[val_id.0 as usize] as u32;
        
        Ok(Some(self.arena.register_stmt(STMT_MACRO, StmtId(macro_idx))))
    } 

    pub fn parse_macro_call(&mut self) -> Result<ValId> {
        let start_offset = self.cursor.offset();
        unsafe { self.cursor.advance(1); } 
        
        let name_str = unsafe { scan_identifier_unchecked(&mut self.cursor, &self.algo) };
        if name_str.is_empty() {
            return self.err_unexpected(EXP_ID);
        }
        
        let name = self.arena.put_bytes(name_str.as_bytes());
        skip_ws(&mut self.cursor, &self.algo);
        
        let start = self.arena.call_args_data.len() as u32;
        let mut len = 0;
        
        if eat_byte(&mut self.cursor, TOK_PAREN_L) { 
            loop {
                skip_ws(&mut self.cursor, &self.algo);
                
                if eat_byte(&mut self.cursor, TOK_PAREN_R) { 
                    break; 
                }
                
                let val = self.parse_value()?;
                self.arena.call_args_data.push(val);
                len += 1;
                
                skip_ws(&mut self.cursor, &self.algo);
                
                if eat_byte(&mut self.cursor, TOK_COMMA) {
                    continue;
                } else if eat_byte(&mut self.cursor, TOK_PAREN_R) {
                    break;
                } else {
                    return self.err_unexpected(EXP_COMMA | EXP_PAREN_R);
                }
            }
        }
        
        let end_offset = self.cursor.offset();
        let span = Range::new(start_offset, end_offset - start_offset);
        
        let call_id = self.arena.put_macro_call(name, start, len, span);
        let end_offset = self.cursor.offset();
        let span = Range::new(start_offset, end_offset - start_offset);
        Ok(self.arena.add_val(TAG_MACRO_CALL, call_id.0 as u64, span))
    }

    pub(crate) fn parse_macro_def_body(&mut self, name_opt: Option<&'a str>, start: u32) -> Result<ValId> {
        let args_start = self.arena.macro_args_data.len() as u32;
        let mut args_len = 0;

        skip_ws(&mut self.cursor, &self.algo);

        if eat_byte(&mut self.cursor, TOK_PAREN_L) {
            loop {
                skip_ws(&mut self.cursor, &self.algo);
                
                if self.cursor.curr_char() == TOK_PAREN_R {
                    unsafe { self.cursor.advance(1); }
                    break;
                }
                
                let aname_str = unsafe { scan_identifier_unchecked(&mut self.cursor, &self.algo) };
                if aname_str.is_empty() {
                    return self.err_unexpected(EXP_ID | EXP_PAREN_R);
                }
                let aname = self.arena.put_bytes(aname_str.as_bytes());
                
                skip_ws(&mut self.cursor, &self.algo);
                let mut atype = None;
                
                if eat_byte(&mut self.cursor, TOK_TYPE_SEP) { 
                    skip_ws(&mut self.cursor, &self.algo);
                    let atype_str = unsafe { scan_identifier_unchecked(&mut self.cursor, &self.algo) };
                    if atype_str.is_empty() {
                        return self.err_unexpected(EXP_ID);
                    }
                    atype = Some(self.arena.put_bytes(atype_str.as_bytes()));
                    skip_ws(&mut self.cursor, &self.algo);
                }
                
                self.arena.macro_args_data.push((aname, atype.unwrap_or(StrId::NONE)));
                args_len += 1;
                
                let next_char = self.cursor.curr_char();
                let action = MACRO_ARG_ACTIONS[next_char as usize];
                
                match action {
                    ACT_ARG_NEXT => {
                        unsafe { self.cursor.advance(1); } 
                        continue;
                    },
                    ACT_ARG_END => {
                        unsafe { self.cursor.advance(1); } 
                        break;
                    },
                    _ => {
                        return self.err_unexpected(EXP_COMMA | EXP_PAREN_R);
                    }
                }
            }
        }
        
        skip_ws(&mut self.cursor, &self.algo);
        let mut ret_type = None;
        
        if eat_byte(&mut self.cursor, TOK_TYPE_SEP) { 
            skip_ws(&mut self.cursor, &self.algo);
            
            let ret_str = unsafe { scan_identifier_unchecked(&mut self.cursor, &self.algo) };
            if ret_str.is_empty() {
                return self.err_unexpected(EXP_ID);
            }
            ret_type = Some(self.arena.put_bytes(ret_str.as_bytes()));
        }

        let (start, len) = self.parse_block_body_direct()?;
        
        self.err_terminator()?; 

        let slice = unsafe { 
            std::slice::from_raw_parts(self.arena.block_data.as_ptr().add(start as usize), len as usize) 
        };
        let body_block = self.arena.put_block(slice, &mut self.hasher_stack.last_mut().expect("Hasher stack is empty in FFI context"));
        
        let final_name_str = name_opt.unwrap_or(""); 
        let final_name = self.arena.put_bytes(final_name_str.as_bytes());
        
        let end = self.cursor.offset();
        let span = Range::new(start, end - start);
        
        let stmt_id = self.arena.add_macro_def(
            final_name, body_block, args_start, args_len, ret_type.unwrap_or(StrId::NONE), span, &mut self.driver, &mut self.hasher_stack
        );
        let (_, idx_u32) = self.arena.get_stmt_info(stmt_id);
        let span = get_span(self, start);
        Ok(self.arena.add_val(TAG_MACRO_DEF, idx_u32 as u64, span))
    } 

    pub fn parse_ref_chain(&mut self, tag: u8, first_key: StrId, start: u32) -> Result<ValId> {
        
        let ref_data_start = self.arena.ref_data.len() as u32;
        self.arena.ref_data.push(first_key);
        let mut len = 1;

        
        while eat_bytes(&mut self.cursor, TOK_POINTER) {
            let next_str = unsafe { scan_identifier_unchecked(&mut self.cursor, &self.algo) };
            if next_str.is_empty() { return self.err_unexpected(EXP_ID); }
            
            let next_idx = self.arena.put_bytes(next_str.as_bytes());
            self.arena.ref_data.push(next_idx);
            len += 1;
        }
        
        
        let end = self.cursor.offset();
        let span = Range::new(start, end - start);
        
        
        let idx = self.arena.put_ref(ref_data_start, len, span);
        
        Ok(self.arena.add_val(tag, idx.0 as u64, span))
    } 

    

    pub fn ident_to_term_val_idx(&mut self, tag: u8, name_idx: StrId) -> ValId {
        
        let start = self.arena.ref_data.len() as u32;
        self.arena.ref_data.push(name_idx);
        
        
        
        let span = get_span(self, start);
        let idx = self.arena.put_ref(start, 1, span);
        
        
        let span = get_span(self, start);
        self.arena.add_val(tag, idx.0 as u64, span)
    }

    #[inline(always)]
    pub fn get_val_data_id(&self, val_id: ValId, expected_tag: u8) -> Option<u32> {
        let idx = val_id.0 as usize;
        if idx >= self.arena.val_tags.len() { return None; }
        unsafe {
            let tag = *self.arena.val_tags.get_unchecked(idx);
            if tag == expected_tag {
                Some(*self.arena.val_data.get_unchecked(idx) as u32)
            } else {
                None
            }
        }
    }

    #[cold]
    pub fn with_loader(mut self, loader: &'r mut dyn FnMut(&mut LidrArena<'bump, 'a, S>) -> Result<()>) -> Self {
        self.loader = Some(loader);
        self
    }

    #[inline(always)]
    #[cold]
    pub fn err_unexpected<T>(&mut self, expected_mask: u64) -> Result<T> {
        let found_char = self.cursor.curr_char(); 
        let arg = (expected_mask << 8) | (found_char as u64);
        let span = (self.cursor.offset(), 1); 
        report!(self.arena, ERR_PARSER_UNEXPECTED, 0, arg, span);
        bail!("Syntax Error") 
    }

    #[cold]
    pub fn err_terminator(&mut self) -> Result<()>{
        if !eat_terminator(&mut self.cursor, TOK_TERMINATOR, &self.algo).is_ok() {
             let span = (self.cursor.offset(), 1);
             report!(self.arena, ERR_PARSER_NO_TERM, 0, 0, span);
             bail!("Missing terminator");
        }
        Ok(())
    }

    #[cold]
    pub fn err_tok(&mut self) -> Result<()>{
        if !eat_byte(&mut self.cursor, TOK_BLOCK) { 
            let span = (self.cursor.offset(), 1);
            report!(self.arena, ERR_PARSER_NO_BLOCK, 0, 0, span);
            bail!("Block definition needs '^'"); 
        }
        Ok(())
    }
}
