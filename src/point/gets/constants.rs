
pub const APP_NAME: &str = "lidr";
pub const PARALLEL_THRESHOLD: usize = 4096; 
pub const ZERO_VERSION: &str = "0.0.0";


pub const VERSION_LIDR_DEFAULT: &str = "v1.0.0";
pub const VERSION_COMPILER: &str = "v2025.12.18";
pub const VERSION_PASSPORT_DEFAULT: &str = "v1.0.0";


pub const EXT_LIDR: &str = "lidr";
pub const EXT_LIDR_MIN: &str = "min.lidr";


pub const RESERVED_KEYWORDS: &[&[u8]] = &[
    b"LIDR", b"ELIDR", 
    b"passport", b"export", b"exports",
    b"true", b"false", b"null",
];


pub const KW_LIDR_START: &[u8] = b"LIDR";
pub const KW_LIDR_END: &[u8] = b"ELIDR";
pub const KW_COMMENT: &[u8]   = b"//";
pub const KW_COMMENT_MULTILINE_START: &[u8]   = b"/*";
pub const KW_COMMENT_MULTILINE_END: &[u8]   = b"*/";
pub const KW_TRUE: &[u8]        = b"true";
pub const KW_FALSE: &[u8]       = b"false";
pub const KW_NULL: &[u8]        = b"null";
pub const KW_PASSPORT_FULL: &[u8] = b"passport";
pub const KW_EXPORTS_FULL: &[u8]  = b"exports";
pub const KW_EXPORT_FULL: &[u8]   = b"export";


pub const CMD_SIGN: &[u8] = b"lidr sign";


pub const EXP_ID: u64        = 1 << 0; 
pub const EXP_VAL: u64       = 1 << 1; 
pub const EXP_SEMI: u64      = 1 << 2; 
pub const EXP_BLOCK: u64     = 1 << 3; 
pub const EXP_ASSIGN: u64    = 1 << 4; 
pub const EXP_LIST_ITEM: u64 = 1 << 5; 
pub const EXP_TYPE_SEP: u64  = 1 << 6; 
pub const EXP_REL_OP: u64    = 1 << 7; 
pub const EXP_MACRO_DEF: u64 = 1 << 8; 
pub const EXP_PAREN_L: u64   = 1 << 9; 
pub const EXP_PAREN_R: u64   = 1 << 10; 
pub const EXP_COMMA: u64     = 1 << 11; 
pub const EXP_HASH: u64      = 1 << 12; 
pub const EXP_VERSION: u64   = 1 << 13; 

pub const LIT_ERR_GENERIC: u64  = 0;
pub const LIT_ERR_UNCLOSED: u64 = 1; 
pub const LIT_ERR_BAD_NUM: u64  = 2;
pub const LIT_ERR_BAD_SUFFIX: u64 = 3;
pub const LIT_ERR_BAD_ESCAPE: u64 = 4;
pub const LIT_ERR_BAD_HASH: u64 = 5; 
pub const LIT_ERR_BAD_VER: u64  = 6; 


pub const ERR_START: u8                 = 0x10;
pub const ERR_PARSER_EOF: u8            = 0x11; 
pub const ERR_PARSER_INVALID_LIT: u8    = 0x12; 
pub const ERR_PARSER_BAD_ENCODING: u8   = 0x13; 
pub const ERR_PARSER_NO_BLOCK: u8       = 0x14; 
pub const ERR_PARSER_NO_TERM: u8        = 0x15; 
pub const ERR_PARSER_UNEXPECTED: u8     = 0x16; 
pub const ERR_PARSER_ADJACENT_LIT: u8 = 0x17; 
pub const ERR_PARSER_ORDER_VIOLATION: u8 = 0x18; 
pub const ERR_PARSER_DUPLICATE_BLOCK: u8 = 0x19; 
pub const ERR_PARSER_MISSING_MANDATORY: u8 = 0x1A; 


pub const ERR_HASHER_MISMATCH: u8        = 0x30;
pub const ERR_HASHER_UNKNOWN_ALGO: u8    = 0x31; 
pub const ERR_HASHER_CORRUPTED_POOL: u8  = 0x32;
pub const ERR_HASHER_ALGO_UNKNOWN: u8      = 0x33;
pub const ERR_HASHER_POOL_MISS: u8       = 0x34;

pub const ERR_CHECKER_BROKEN_LINK: u8          = 0xA0;
pub const ERR_CHECKER_TYPE_MISMATCH: u8        = 0xA1;
pub const ERR_CHECKER_LIST_TYPE_MISMATCH: u8   = 0xA2;
pub const ERR_CHECKER_CONST_VIOLATION: u8      = 0xA3;
pub const ERR_CHECKER_NUMERIC_OVERFLOW: u8     = 0xA4;
pub const ERR_CHECKER_COMPOSITION_MISMATCH: u8 = 0xA5;
pub const ERR_CHECKER_SECRET_LEAK: u8          = 0xA6;
pub const ERR_CHECKER_CYCLE_ADDICTION: u8      = 0xA7;
pub const ERR_CHECKER_MISSING_HASH: u8         = 0xA8;
pub const ERR_CHECKER_MACRO_ARITY: u8          = 0xA9;
pub const ERR_CHECKER_MACRO_ARG_TYPE: u8       = 0xAA;
pub const ERR_CHECKER_MACRO_RET_MISMATCH: u8   = 0xAB;
pub const ERR_CHECKER_MACRO_NOT_FOUND: u8      = 0xAC; 
pub const ERR_CHECKER_UNSAFE_PATH: u8          = 0xAD;
pub const ERR_CHECKER_PROPAGATED_SECRET: u8    = 0xAE;
pub const ERR_CHECKER_RESERVED_NAME: u8        = 0xAF;
pub const ERR_CHECKER_EXPORT_COLLISION: u8     = 0xB0;
pub const ERR_CHECKER_BAD_VERSION: u8          = 0xB1;
pub const ERR_CHECKER_MERKLE_HEADER: u8        = 0xB2;
pub const ERR_CHECKER_MERKLE_BODY: u8          = 0xB3;
pub const ERR_CHECKER_MAX_DEPTH: u8            = 0xB4;
pub const ERR_CHECKER_SELF_RELATION: u8        = 0xB5;
pub const ERR_CHECKER_BAD_PASSPORT: u8         = 0xB6;
pub const ERR_CHECKER_UNPROTECTED_SECRET: u8         = 0xB7;
pub const ERR_CHECKER_MISSING_MANDATORY: u8         = 0xB8;



pub const WARN_START: u8                       = 0xD0;
pub const WARN_CHECKER_DUPLICATED_VAR: u8      = 0xD1;
pub const WARN_CHECKER_BAD_NAMING: u8      = 0xD2;

pub const WARN_PARSER_EXTRA_SEMI: u8 = 0xE0; 


pub const INFO_START: u8               = 0xF0;
pub const INFO_AUDIT: u8 = 0xF1;


pub const DEFAULT_HOST: &[u8] = b"127.0.0.1";
pub const DEFAULT_PORT: u16 = 8080;
pub const DEFAULT_AUTHOR: &[u8] = b"Unknown Architect";
pub const DEFAULT_ENTRY_POINT: &[u8] = b"main.lidr";
pub const DEFAULT_APP_NAME: &[u8] = b"LIDR";


pub const HASH_ALGO: &[u8] = b"BLAKE3";


pub const TOK_BLOCK: u8         = b'^';
pub const TOK_LIST: u8          = b'?';
pub const TOK_ASSIGN_VAR: u8    = b'<';
pub const TOK_ASSIGN_CONST: u8  = b'=';
pub const TOK_TYPE_SEP: u8      = b':';
pub const TOK_MACRO_DEF: u8     = b'@';  
pub const TOK_COMMENT: u8      = b'#';
pub const TOK_COMMENT_MULTI: u8      = b'`';
pub const TOK_MACRO_CALL: u8    = b'%';  
pub const TOK_ENV: u8           = b'$';
pub const TOK_COMMA: u8         = b',';
pub const TOK_VERSION: u8       = b'v';
pub const TOK_TERMINATOR: u8    = b';';
pub const TOK_ITEM: u8          = b'\\';  
pub const TOK_DOT: u8           = b'.';
pub const TOK_UNDERSCORE: u8    = b'_';
pub const TOK_POINTER: &[u8]    = b"::";
pub const TOK_HASH: u8          = b'~';
pub const TOK_SPACE: u8 = b' ';
pub const TOK_TAB: u8 = b'\t';
pub const TOK_CR: u8 = b'\r';
pub const TOK_LF: u8 = b'\n';
pub const TOK_SLASH: u8 = b'/';
pub const TOK_REL_IN: u8  = b'{';
pub const TOK_REL_OUT: u8 = b'}';
pub const TOK_PAREN_L: u8       = b'(';
pub const TOK_PAREN_R: u8       = b')';
pub const TOK_REL_GT: u8        = b'>'; 
pub const TOK_REL_LT: u8        = b'<'; 
                                        
pub const TOK_OP_PLUS: u8       = b'+'; 
pub const TOK_OP_MINUS: u8       = b'-'; 
pub const TOK_OP_MUL: u8       = b'*'; 
pub const TOK_OP_DIV: u8       = b'/'; 
                                       
pub const TOK_OP_AND: u8        = b'&'; 
pub const TOK_OP_OR: u8         = b'|'; 
pub const TOK_OP_NOT: u8         = b'!'; 


pub const TOK_PFX_SECRET_L: u8  = b's';
pub const TOK_PFX_SECRET_U: u8  = b'S';
pub const TOK_PFX_PATH_L: u8    = b'p';
pub const TOK_PFX_PATH_U: u8    = b'P';
pub const TOK_PFX_BYTES_L: u8   = b'b';
pub const TOK_PFX_BYTES_U: u8   = b'B';




pub const TOK_QUOTE_D: u8       = b'"';
pub const TOK_QUOTE_S: u8       = b'\'';


pub const TOK_KW_TRUE: u8       = b't';
pub const TOK_KW_FALSE: u8      = b'f';
pub const TOK_KW_NULL: u8       = b'n';
pub const TOK_KW_PASS: u8       = b'p'; 
pub const TOK_KW_EXP: u8        = b'e'; 
pub const TOK_KW_PIPE: u8       = b'p'; 
pub const TOK_KW_LIDR_END: u8        = b'E'; 
pub const TOK_KW_LIDR_START: u8        = b'L'; 


pub const SUFFIX_U8: &[u8] = b"u8";
pub const SUFFIX_U16: &[u8] = b"u16";
pub const SUFFIX_U32: &[u8] = b"u32";
pub const SUFFIX_U64: &[u8] = b"u64";
pub const SUFFIX_U128: &[u8] = b"u128";
pub const SUFFIX_USIZE: &[u8] = b"usize";

pub const SUFFIX_I8: &[u8] = b"i8";
pub const SUFFIX_I16: &[u8] = b"i16";
pub const SUFFIX_I32: &[u8] = b"i32";
pub const SUFFIX_I64: &[u8] = b"i64";
pub const SUFFIX_I128: &[u8] = b"i128";
pub const SUFFIX_ISIZE: &[u8] = b"isize";

pub const SUFFIX_F8: &[u8] = b"f8";
pub const SUFFIX_F16: &[u8] = b"f16";
pub const SUFFIX_F32: &[u8] = b"f32";
pub const SUFFIX_F64: &[u8] = b"f64";
pub const SUFFIX_F128: &[u8] = b"f128";

pub const SUFFIX_PTR: &[u8] = b"ptr";
pub const SUFFIX_ID: &[u8] = b"id";



pub const TAG_NULL: u8      = 0x00;
pub const TAG_BOOL_TRUE: u8 = 0x01; 
pub const TAG_BOOL_FALSE: u8= 0x02; 


pub const TAG_I64: u8       = 0x10; 
pub const TAG_U64: u8       = 0x11;
pub const TAG_I32: u8       = 0x12;
pub const TAG_U32: u8       = 0x13;
pub const TAG_I16: u8       = 0x14;
pub const TAG_U16: u8       = 0x15;
pub const TAG_I8:  u8       = 0x16;
pub const TAG_U8:  u8       = 0x17;
pub const TAG_ISIZE: u8     = 0x18;
pub const TAG_USIZE: u8     = 0x19;
pub const TAG_I128: u8      = 0x1A;
pub const TAG_U128: u8      = 0x1B;
pub const TAG_EXTENDED_INT: u8 = 0x20;
pub const TAG_EXTENDED_FLOAT: u8 = 0x21;


pub const TAG_F128: u8      = 0x2F;
pub const TAG_F64: u8       = 0x30;
pub const TAG_F32: u8       = 0x31;
pub const TAG_F16: u8       = 0x32;
pub const TAG_F8: u8        = 0x33;


pub const TAG_STR: u8       = 0x40;
pub const TAG_SYM: u8       = 0x41;
pub const TAG_PATH: u8      = 0x42;
pub const TAG_SECRET: u8    = 0x43;
pub const TAG_REF: u8       = 0x44;
pub const TAG_ENV: u8       = 0x45;
pub const TAG_VER: u8       = 0x46;
pub const TAG_HASH: u8      = 0x47;


pub const TAG_BLOCK: u8     = 0x60;
pub const TAG_LIST: u8      = 0x61;
pub const TAG_MACRO_CALL: u8 = 0x62;
pub const TAG_COMP: u8      = 0x63;
pub const TAG_MACRO_DEF: u8  = 0x64;








pub const NONE_U32: u32     = u32::MAX; 
pub const NONE_U64: u64     = u64::MAX;

pub const STMT_DEF: u8    = 0x80;
pub const STMT_LIST: u8   = 0x81;
pub const STMT_REL: u8    = 0x82;
pub const STMT_MACRO: u8  = 0x83;
pub const STMT_RESERVED: u8 = 0x84;

pub const R_IN: u8  = 0x98;
pub const R_OUT: u8 = 0x99;


pub const KEY_FORMAT: &[u8] = b"format";
pub const KEY_OUTPUT: &[u8] = b"output";
pub const KEY_BLOCK: &[u8] = b"block";
pub const KEY_SRC: &[u8] = b"src";
pub const KEY_HASH: &[u8] = b"hash";
pub const KEY_DEPS: &[u8] = b"deps";
pub const KEY_BODY_HASH: &[u8] = b"bodyHash";
pub const KEY_VERSION_LIDR: &[u8] = b"versionLidr";
pub const KEY_VERSION_COMPILER: &[u8] = b"versionCompiler";
pub const KEY_TIMESTAMP: &[u8] = b"timestamp";
pub const KEY_AUTHOR: &[u8] = b"author";
pub const KEY_NAME: &[u8] = b"name";
pub const KEY_DESCRIPTION: &[u8] = b"description";
pub const KEY_ALIAS: &[u8] = b"alias";
pub const KEY_DAEMON_CONSTRAINT: &[u8] = b"daemon_version_constraint";
pub const KEY_PLUGINS: &[u8]           = b"plugins";
pub const KEY_LISTEN: &[u8]            = b"listen";
pub const KEY_PERFORMANCE: &[u8]       = b"performance";
pub const KEY_LOGGING: &[u8]           = b"logging";
pub const KEY_WORKER_THREADS: &[u8]    = b"worker_threads";
pub const KEY_PLUGIN_QUOTA: &[u8]      = b"plugin_quota";
pub const KEY_MAX_NODES: &[u8]         = b"max_nodes";
pub const KEY_MAX_ALLOC: &[u8]         = b"max_alloc_bytes";

pub const ACT_LST_ERR:  u8 = 0;
pub const ACT_LST_ITEM: u8 = 1; 
pub const ACT_LST_END:  u8 = 2; 


pub const ACT_ARG_ERR:  u8 = 0;
pub const ACT_ARG_NEXT: u8 = 1; 
pub const ACT_ARG_END:  u8 = 2; 

pub const ACT_VAL_END: u8 = 0; 
pub const ACT_VAL_OP:  u8 = 1; 
pub const ACT_VAL_ADJ: u8 = 2;

pub static MACRO_ARG_ACTIONS: [u8; 256] = {
    let mut table = [ACT_ARG_ERR; 256];
    
    table[TOK_COMMA as usize] = ACT_ARG_NEXT;
    table[TOK_PAREN_R as usize] = ACT_ARG_END;
    
    table
};

pub const FLAG_CONST: u8  = 1 << 0; 
pub const FLAG_SKIP_HASH: u8  = 1 << 6; 
pub const FLAG_LOCKED: u8 = 1 << 7; 

pub const T_WS: u8          = 1 << 0; 
pub const T_ID_START: u8    = 1 << 1; 
pub const T_ID_PART: u8     = 1 << 2; 
pub const T_DIGIT: u8       = 1 << 3; 

pub static CHAR_PROPS: [u8; 256] = {
    let mut table = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        let b = i as u8;
        if b == b' ' || b == b'\t' || b == b'\n' || b == b'\r' { 
            table[i] |= T_WS; 
        }
        if (b >= b'a' && b <= b'z') || (b >= b'A' && b <= b'Z') || b == b'_' {
            table[i] |= T_ID_START | T_ID_PART;
        }
        if b >= b'0' && b <= b'9' {
            table[i] |= T_DIGIT | T_ID_PART;
        }
        i += 1;
    }
    table
};

pub const PFX_DEF:       &[u8] = b"DEF";
pub const PFX_BLOCK:     &[u8] = b"BLOCK";
pub const PFX_LIST:      &[u8] = b"LIST";
pub const PFX_LIST_VAL:  &[u8] = b"LIST_VAL";
pub const PFX_LIST_STMT: &[u8] = b"LIST_STMT";
pub const PFX_COMP:      &[u8] = b"COMP";
pub const PFX_CALL:      &[u8] = b"CALL";
pub const PFX_REL:       &[u8] = b"REL";
pub const PFX_MACRO:     &[u8] = b"MAC_DEF";
pub const PFX_PASS:      &[u8] = b"PASS";
pub const PFX_EXP:       &[u8] = b"EXP";
pub const PFX_REF_SEP:   &[u8] = TOK_POINTER;
pub const PFX_ARROW:     &[u8] = b"->";


pub const BYTE_NULL:    u8 = 0x00;
pub const BYTE_MISSING: u8 = 0xFF;


pub const BLOCK_KIND_UNKNOWN: u32 = 0;
pub const BLOCK_KIND_PASSPORT: u32 = 1;
pub const BLOCK_KIND_EXPORT: u32 = 2;
pub const BLOCK_KIND_ENGINE: u32 = 3;

