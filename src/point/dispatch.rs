use crate::gnosis::prelude::*;
use crate::point::custom_blocks::ExportBlockFactory;
use crate::point::parser::FastParser;
use crate::point::gets::syntax::{StmtId, ValId, StrId, Range};
use crate::point::gets::constants::*;
use crate::point::gets::data::DataStorage;
use crate::gnosis::scan::types::ScannerAlgo;
use crate::gnosis::scan::service::{
    scan_identifier_unchecked, peek_keyword, eat_bytes, skip_ws,
    peek_version, scan_version_str
};
use crate::gnosis::path::FsPath;
use crate::gnosis::secret::SecretVal;
use crate::gnosis::version::parse_version;
use crate::point::manager::MutationDriver;
use crate::{report, trace};





pub type StartHandler<'a, A, D, S, const STREAM: bool> = 
    for<'b, 'c, 'd> fn(&'b mut FastParser<'a, 'c, 'd, A, D, S, STREAM>, u32) -> Result<Option<StmtId>>;

pub type OpHandler<'a, A, D, S, const STREAM: bool> = 
    for<'b, 'c, 'd> fn(&'b mut FastParser<'a, 'c, 'd, A, D, S, STREAM>, StrId, StrId, u32) -> Result<Option<StmtId>>;

pub type TermHandler<'a, A, D, S, const STREAM: bool> = 
    for<'b, 'c, 'd> fn(&'b mut FastParser<'a, 'c, 'd, A, D, S, STREAM>) -> Result<ValId>;

pub type ListItemHandler<'a, A, D, S, const STREAM: bool> = 
    for<'b, 'c, 'd> fn(&'b mut FastParser<'a, 'c, 'd, A, D, S, STREAM>) -> Result<ValId>;

#[inline(always)]
pub fn get_span<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &FastParser<'a, '_, '_, A, D, S, STREAM>, 
    start: u32
) -> Range {
    let end = p.cursor.offset();
    Range::new(start, end - start)
}



fn handler_generic_start<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>, 
    start: u32
) -> Result<Option<StmtId>> {
    let key_str = unsafe { scan_identifier_unchecked(&mut p.cursor, &p.algo) };
    if key_str.is_empty() { return p.err_unexpected(EXP_ID); }
    let key = p.arena.put_bytes(key_str.as_bytes());
    trace!(p, "Parsed identifier: {}", key_str);
    
    skip_ws(&mut p.cursor, &p.algo);
    
    let mut type_idx = StrId(0); 
    if crate::gnosis::scan::service::fast_check_type_sep(&mut p.cursor, &p.algo) { 
        skip_ws(&mut p.cursor, &p.algo);
        let t_str = unsafe { scan_identifier_unchecked(&mut p.cursor, &p.algo) };
        if t_str.is_empty() { return p.err_unexpected(EXP_ID); }
        type_idx = p.arena.put_bytes(t_str.as_bytes());
        skip_ws(&mut p.cursor, &p.algo);
    }

    let op = p.cursor.curr_char();
    let op_handler = lookup_op_handler::<A, D, S, STREAM>(op);
    
    op_handler(p, key, type_idx, start)
}

fn handler_start_err<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>, 
    _: u32
) -> Result<Option<StmtId>> {
    p.err_unexpected(EXP_ID | EXP_MACRO_DEF)
}

fn handler_macro_def<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>, 
    start: u32
) -> Result<Option<StmtId>> {
    p.parse_named_macro_stmt(start)
}

fn handler_check_p<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>, 
    start: u32
) -> Result<Option<StmtId>> {
    if peek_keyword(&mut p.cursor, KW_PASSPORT_FULL) {
        let span = get_span(p, start);
        report!(p.arena, ERR_PARSER_ORDER_VIOLATION, 0, 0, (span.start, span.len));
        bail!("Structure: passport must be first");
    }
    handler_generic_start(p, start)
}

fn handler_check_e<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>, 
    start: u32
) -> Result<Option<StmtId>> {
    
    if peek_keyword(&mut p.cursor, KW_EXPORTS_FULL) {
        unsafe { p.cursor.advance(KW_EXPORTS_FULL.len()); }
        
        
        p.parse_reserved(ExportBlockFactory)?;
        
        
        return Ok(None);
    } 
    else if peek_keyword(&mut p.cursor, KW_EXPORT_FULL) {
        unsafe { p.cursor.advance(KW_EXPORT_FULL.len()); }
        p.parse_reserved(ExportBlockFactory)?;
        return Ok(None);
    }
    
    
    handler_generic_start(p, start)
}

fn handler_op_err<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>, 
    _: StrId, _: StrId, _: u32
) -> Result<Option<StmtId>> {
    p.err_unexpected(EXP_BLOCK | EXP_LIST_ITEM | EXP_ASSIGN | EXP_REL_OP | EXP_SEMI)
}



fn handler_block<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>, 
    key: StrId, type_idx: StrId, start: u32
) -> Result<Option<StmtId>> {
    unsafe { p.cursor.advance(1); }
    let block_id = p.parse_flat_block()?;
    let span = get_span(p, start);
    let val_id = p.arena.add_val(TAG_BLOCK, block_id.0 as u64, span);
    let span = get_span(p, start);
    Ok(Some(p.arena.add_def(key, type_idx, false, val_id, span, &mut p.driver, &mut p.hasher_stack)))
}

fn handler_list<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>, 
    key: StrId, type_idx: StrId, start: u32
) -> Result<Option<StmtId>> {
    unsafe { p.cursor.advance(1); }
    p.parse_list(key, type_idx, start)
}

fn handler_assign_var<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>, 
    key: StrId, type_idx: StrId, start: u32
) -> Result<Option<StmtId>> {
    unsafe { p.cursor.advance(1); }
    let val_id = p.parse_value()?;
    if p.arena.val_tags[val_id.0 as usize] != TAG_MACRO_DEF {
        p.err_terminator()?;
    }
    let span = get_span(p, start);
    Ok(Some(p.arena.add_def(key, type_idx, false, val_id, span, &mut p.driver, &mut p.hasher_stack)))
}

fn handler_assign_const<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>, 
    key: StrId, type_idx: StrId, start: u32
) -> Result<Option<StmtId>> {
    unsafe { p.cursor.advance(1); }
    let val_id = p.parse_value()?;
    p.err_terminator()?;
    let span = get_span(p, start);
    Ok(Some(p.arena.add_def(key, type_idx, true, val_id, span, &mut p.driver, &mut p.hasher_stack)))
}

fn handler_rel_in<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>, 
    key: StrId, _: StrId, start: u32
) -> Result<Option<StmtId>> {
    let left = p.ident_to_term_val_idx(TAG_REF, key);
    p.parse_relation(left, TOK_REL_IN, start)
}

fn handler_rel_out<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>, 
    key: StrId, _: StrId, start: u32
) -> Result<Option<StmtId>> {
    let left = p.ident_to_term_val_idx(TAG_REF, key);
    p.parse_relation(left, TOK_REL_OUT, start)
}

fn handler_term<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>, 
    key: StrId, type_idx: StrId, start: u32
) -> Result<Option<StmtId>> {
    unsafe { p.cursor.advance(1); }
    let span = get_span(p, start);
    let val_id = p.arena.add_val(TAG_NULL, 0, span);
    let span = get_span(p, start);
    Ok(Some(p.arena.add_def(key, type_idx, false, val_id, span, &mut p.driver, &mut p.hasher_stack)))
}



fn li_err<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>
) -> Result<ValId> {
    p.err_unexpected(EXP_ID | EXP_VAL | EXP_BLOCK)
}

fn li_anon_block<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>
) -> Result<ValId> {
    let start = p.cursor.offset();
    unsafe { p.cursor.advance(1); }
    let block_id = p.parse_flat_block()?;
    let end = p.cursor.offset();
    let span = Range::new(start, end - start);
    Ok(p.arena.add_val(TAG_BLOCK, block_id.0 as u64, span))
}

fn li_value<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>
) -> Result<ValId> {
    p.parse_value()
}

fn li_ident_or_named_block<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>
) -> Result<ValId> {
    let start = p.cursor.offset();
    
    
    if p.cursor.peek_bytes(&[b'p', TOK_QUOTE_D]) || p.cursor.peek_bytes(&[b'p', TOK_QUOTE_S]) { return p.parse_value(); }
    if p.cursor.peek_bytes(&[b's', TOK_QUOTE_D]) || p.cursor.peek_bytes(&[b's', TOK_QUOTE_S]) { return p.parse_value(); }
    if p.cursor.peek_bytes(&[b'b', TOK_QUOTE_D]) || p.cursor.peek_bytes(&[b'b', TOK_QUOTE_S]) { return p.parse_value(); }
    if p.cursor.peek_bytes(&[b'v', b'0']) { return p.parse_value(); }

    let key_str = unsafe { scan_identifier_unchecked(&mut p.cursor, &p.algo) };
    if key_str.is_empty() { return li_err(p); }
    
    let key_idx = p.arena.put_bytes(key_str.as_bytes());
    skip_ws(&mut p.cursor, &p.algo);
    
    let next = p.cursor.curr_char();
    if next == TOK_BLOCK {
        unsafe { p.cursor.advance(1); }
        let (start_b, len_b) = p.parse_block_body_direct()?;
        p.err_terminator()?;
        
        let inner_blk_idx = p.arena.block_ranges.len() as u32;
        p.arena.block_ranges.push(Range{start: start_b, len: len_b});
        
        let digest = crate::point::hasher::dispatch_hash(p.arena, TAG_BLOCK as u8, inner_blk_idx as usize, &mut p.hasher_stack);
        let h_id = p.arena.put_hash(digest);
        p.arena.block_hashes.push(h_id);

        p.arena.block_spans.push(Range::new(start_b, p.cursor.offset() - start_b));
        let span = Range::new(start_b, p.cursor.offset() - start_b);
        let inner_val = p.arena.add_val(TAG_BLOCK, inner_blk_idx as u64, span);
        
        let span = get_span(p, start);
        let def_id = p.arena.add_def(key_idx, StrId(0), false, inner_val, span, &mut p.driver, &mut p.hasher_stack);
        
        
        let wrap_start = p.arena.block_data.len() as u32;
        p.arena.block_data.push(def_id);
        
        let wrap_blk_idx = p.arena.block_ranges.len() as u32;
        p.arena.block_ranges.push(Range{start: wrap_start, len: 1});
        
        let digest_wrap = crate::point::hasher::dispatch_hash(p.arena, TAG_BLOCK as u8, wrap_blk_idx as usize, &mut p.hasher_stack);
        let h_id_wrap = p.arena.put_hash(digest_wrap);
        p.arena.block_hashes.push(h_id_wrap);
        p.arena.block_spans.push(get_span(p, start));

        let span = get_span(p, start);
        Ok(p.arena.add_val(TAG_BLOCK, wrap_blk_idx as u64, span))

    } else if next == TOK_ASSIGN_VAR || next == TOK_ASSIGN_CONST {
        unsafe { p.cursor.advance(1); }
        let val_id = p.parse_value()?;
        if p.cursor.curr_char() == TOK_TERMINATOR { unsafe { p.cursor.advance(1); } }
        
        let span = get_span(p, start);
        let def_id = p.arena.add_def(key_idx, StrId(0), next == TOK_ASSIGN_CONST, val_id, span, &mut p.driver, &mut p.hasher_stack);
        
        let wrap_blk = p.arena.put_block(&[def_id], &mut p.hasher_stack.last_mut().expect("Hasher stack is empty in FFI context"));
        let span = get_span(p, start);
        Ok(p.arena.add_val(TAG_BLOCK, wrap_blk.0 as u64, span))
    } else {
        p.parse_ref_chain(TAG_REF, key_idx, start)
    }
}

fn term_str<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>
) -> Result<ValId> {
    let start = p.cursor.offset();
    let s = crate::gnosis::scan::service::scan_quoted_string(&mut p.cursor)
        .map_err(|_| miette::miette!("Unclosed string"))?;
    let idx = p.arena.put_bytes(s.as_bytes());
    let span = get_span(p, start);
    Ok(p.arena.add_val(TAG_STR, idx.0 as u64, span))
}

fn term_num<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>
) -> Result<ValId> {
    p.parse_number()
}

fn term_macro_call<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>
) -> Result<ValId> {
    p.parse_macro_call()
}

fn term_hash<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>
) -> Result<ValId> {
    let start = p.cursor.offset();
    unsafe { p.cursor.advance(1); }
    let hash_str = unsafe { scan_identifier_unchecked(&mut p.cursor, &p.algo) };
    let idx = p.arena.put_bytes(hash_str.as_bytes());
    let span = get_span(p, start);
    Ok(p.arena.add_val(TAG_HASH, idx.0 as u64, span))
}

fn term_env<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>
) -> Result<ValId> {
    let start = p.cursor.offset();
    unsafe { p.cursor.advance(1); }
    let s = unsafe { scan_identifier_unchecked(&mut p.cursor, &p.algo) };
    let idx = p.arena.put_bytes(s.as_bytes());
    let span = get_span(p, start);
    Ok(p.arena.add_val(TAG_ENV, idx.0 as u64, span))
}

fn term_ident_or_pfx<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>
) -> Result<ValId> {
    let start = p.cursor.offset();

    if p.cursor.peek_bytes(&[b'p', TOK_QUOTE_D]) || p.cursor.peek_bytes(&[b'p', TOK_QUOTE_S]) {
        unsafe { p.cursor.advance(1); }
        let s = crate::gnosis::scan::service::scan_quoted_string(&mut p.cursor)?;
        let idx = p.arena.put_path(FsPath::new(s));
        return Ok(p.arena.add_val(TAG_PATH, idx.0 as u64, get_span(p, start)));
    }
    
    if p.cursor.peek_bytes(&[b's', TOK_QUOTE_D]) || p.cursor.peek_bytes(&[b's', TOK_QUOTE_S]) {
        unsafe { p.cursor.advance(1); }
        let s = crate::gnosis::scan::service::scan_quoted_string(&mut p.cursor)?;
        let idx = p.arena.put_secret(SecretVal::new(s.to_string()));
        return Ok(p.arena.add_val(TAG_SECRET, idx.0 as u64, get_span(p, start)));
    }

    if p.cursor.curr_char() == b'v' && peek_version(&mut p.cursor, &TOK_VERSION) {
         let v_str = scan_version_str(&mut p.cursor).map_err(|_| miette::miette!("Bad version"))?;
         let ver = parse_version(v_str)?; 
         let idx = p.arena.put_version(ver);
         return Ok(p.arena.add_val(TAG_VER, idx.0 as u64, get_span(p, start)));
    }

    if peek_keyword(&mut p.cursor, KW_TRUE) { unsafe { p.cursor.advance(KW_TRUE.len()); } return Ok(p.arena.add_val(TAG_BOOL_TRUE, 0, get_span(p, start))); }
    if peek_keyword(&mut p.cursor, KW_FALSE) { unsafe { p.cursor.advance(KW_FALSE.len()); } return Ok(p.arena.add_val(TAG_BOOL_FALSE, 0, get_span(p, start))); }
    if peek_keyword(&mut p.cursor, KW_NULL) { unsafe { p.cursor.advance(KW_NULL.len()); } return Ok(p.arena.add_val(TAG_NULL, 0, get_span(p, start))); }

    let ref_start_idx = p.arena.ref_data.len() as u32;
    let mut len = 0;
    
    loop {
        let id_str = unsafe { scan_identifier_unchecked(&mut p.cursor, &p.algo) };
        if id_str.is_empty() { return term_err(p); }
        let id_idx = p.arena.put_bytes(id_str.as_bytes());
        p.arena.ref_data.push(id_idx);
        len += 1;
        if !eat_bytes(&mut p.cursor, TOK_POINTER) { break; }
    }
    
    let ref_span = get_span(p, start);
    let ref_id = p.arena.put_ref(ref_start_idx, len, ref_span);
    Ok(p.arena.add_val(TAG_REF, ref_id.0 as u64, ref_span))
}

fn term_err<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>
) -> Result<ValId> {
    p.err_unexpected(EXP_VAL | EXP_ID | EXP_PAREN_L)
}

fn term_macro_def<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(
    p: &mut FastParser<'a, '_, '_, A, D, S, STREAM>
) -> Result<ValId> {
    let start = p.cursor.offset();
    unsafe { p.cursor.advance(1); }
    skip_ws(&mut p.cursor, &p.algo);
    p.parse_macro_def_body(None, start)
}



#[inline(always)]
pub fn lookup_start_handler<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(c: u8) -> StartHandler<'a, A, D, S, STREAM> {
    match c {
        TOK_KW_PASS => handler_check_p,
        TOK_KW_EXP => handler_check_e,
        b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_' => handler_generic_start,
        TOK_MACRO_DEF => handler_macro_def,
        _ => handler_start_err,
    }
}

#[inline(always)]
pub fn lookup_op_handler<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(c: u8) -> OpHandler<'a, A, D, S, STREAM> {
    match c {
        TOK_BLOCK => handler_block,
        TOK_LIST => handler_list,
        TOK_ASSIGN_VAR => handler_assign_var,
        TOK_ASSIGN_CONST => handler_assign_const,
        TOK_REL_IN => handler_rel_in,
        TOK_REL_OUT => handler_rel_out,
        TOK_TERMINATOR => handler_term,
        _ => handler_op_err,
    }
}

#[inline(always)]
pub fn lookup_list_handler<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(c: u8) -> ListItemHandler<'a, A, D, S, STREAM> {
    match c {
        TOK_QUOTE_D | TOK_QUOTE_S | TOK_MACRO_CALL | TOK_ENV | TOK_HASH | b'-' | b'+' | b'.' | b'0'..=b'9' => li_value,
        b'^' => li_anon_block,
        b'a'..=b'z' | b'A'..=b'Z' | b'_' => li_ident_or_named_block,
        _ => li_err,
    }
}

#[inline(always)]
pub fn lookup_term_handler<'a, A: ScannerAlgo, D: MutationDriver<'a, S>, S: DataStorage<'a>, const STREAM: bool>(c: u8) -> TermHandler<'a, A, D, S, STREAM> {
    match c {
        TOK_QUOTE_D | TOK_QUOTE_S => term_str,
        TOK_MACRO_CALL => term_macro_call,
        TOK_HASH => term_hash,
        TOK_ENV => term_env,
        TOK_MACRO_DEF => term_macro_def,
        b'0'..=b'9' | b'-' | b'+' => term_num,
        b'a'..=b'z' | b'A'..=b'Z' | b'_' => term_ident_or_pfx,
        _ => term_err,
    }
}


pub static LIST_ACTIONS: [u8; 256] = {
    let mut table = [ACT_LST_ERR; 256];
    table[TOK_ITEM as usize] = ACT_LST_ITEM;
    table[TOK_TERMINATOR as usize] = ACT_LST_END;
    table
};

pub static VALUE_NEXT_DISPATCH: [u8; 256] = {
    let mut table = [ACT_VAL_END; 256];
    table[TOK_OP_PLUS as usize] = ACT_VAL_OP;
    table[TOK_OP_MINUS as usize] = ACT_VAL_OP;
    table[TOK_OP_MUL as usize] = ACT_VAL_OP;
    table[TOK_OP_DIV as usize] = ACT_VAL_OP;
    table[TOK_OP_AND as usize]  = ACT_VAL_OP;
    table[TOK_OP_OR as usize]   = ACT_VAL_OP;
    table[TOK_OP_NOT as usize]   = ACT_VAL_OP;
    let mut i = 0u8;
    while i < 255 {
        if (i >= b'a' && i <= b'z') || (i >= b'A' && i <= b'Z') || (i >= b'0' && i <= b'9') || i == b'_' {
            table[i as usize] = ACT_VAL_ADJ;
        }
        i += 1;
    }
    table[TOK_QUOTE_D as usize]  = ACT_VAL_ADJ;
    table[TOK_QUOTE_S as usize]  = ACT_VAL_ADJ;
    table[TOK_ENV as usize]      = ACT_VAL_ADJ;
    table[TOK_MACRO_CALL as usize] = ACT_VAL_ADJ;
    table[TOK_MACRO_DEF as usize]  = ACT_VAL_ADJ;
    table[TOK_HASH as usize]       = ACT_VAL_ADJ;
    table[b'-' as usize]           = ACT_VAL_ADJ;
    table
};

pub static COMP_OP_LOOKUP: [u8; 256] = {
    let mut table = [0u8; 256];
    table[TOK_OP_PLUS as usize] = 1;
    table[TOK_OP_MINUS as usize] = 2;
    table[TOK_OP_MUL as usize] = 3;
    table[TOK_OP_DIV as usize] = 4;
    table[TOK_OP_AND as usize]  = 10;
    table[TOK_OP_OR as usize]   = 11;
    table[TOK_OP_NOT as usize]   = 12;
    table
};
