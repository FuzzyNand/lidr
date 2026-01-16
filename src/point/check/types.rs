use crate::gnosis::gets::ErrId;
use crate::point::gets::data::DataStorage;
use crate::point::gets::syntax::*;
use crate::point::gets::constants::*;

pub trait CheckRuleLocal: Send + Sync {
    fn name(&self) -> &'static str;
    
    fn check_single<'a, S: DataStorage<'a>>(&self, arena: &mut LidrArena<'_, 'a, S>, kind: u8, idx: usize);
}

pub type ErrorReporter<'cb> = &'cb mut dyn FnMut(NodeId, u8, u64);

pub trait CheckRuleGlobal: Send + Sync {
    fn name(&self) -> &'static str;
    fn check(&self, ledger: &GlobalLedger, out: &mut GlobalErrorList);
}

pub trait CheckRuleBuilder: Send + Sync {
    fn name(&self) -> &'static str;
    
    
    fn check<'a, 'bump, 'data, S: DataStorage<'data>>(
        &self, 
        ctx: &mut BuilderContext<'a, 'bump, 'data, S>
    );
}

pub struct CheckerLocal;

pub struct CheckerGlobal;

#[derive(Debug, Clone)]
pub enum CheckError {
    ConstViolation { key: String, block_idx: usize },
    TypeMismatch { key: String, expected: String, actual_tag: u8 },
    ListTypeMismatch { key: String, index: usize, expected: String, actual_tag: u8 },
    CompositionTypeMismatch { index: usize, tag1: u8, tag2: u8 },
    InvalidReference { key: String },
    MacroArityMismatch { name: String, expected: usize, actual: usize },
    BrokenLink { target: String }, 
    CircularDependency { path: String },
    SecretLeak { index: usize },
    NumericOverflow { key: String, type_name: String, value: String },
}

impl std::fmt::Display for CheckError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ConstViolation { key, block_idx } => 
                write!(f, "Const violation: '{}' in block #{}", key, block_idx),
            Self::TypeMismatch { key, expected, actual_tag } => 
                write!(f, "Type mismatch '{}': want {}, got tag {:#x}", key, expected, actual_tag),
            Self::ListTypeMismatch { key, index, expected, actual_tag } =>
                write!(f, "List '{}' item #{}: want {}, got tag {:#x}", key, index, expected, actual_tag),
            Self::CompositionTypeMismatch { index, tag1, tag2 } =>
                write!(f, "Composition error at #{}: cannot mix types {:#x} and {:#x}", index, tag1, tag2),
            Self::InvalidReference { key } =>
                write!(f, "Invalid ref '{}'", key),
            Self::MacroArityMismatch { name, expected, actual } =>
                write!(f, "Macro '{}': expected {} args, got {}", name, expected, actual),
            Self::BrokenLink { target } => 
                write!(f, "🔗 Broken Link: Target '{}' not found in definitions", target),
            Self::CircularDependency { path } =>
                write!(f, "🔄 Circular Dependency detected: {}", path),
            Self::SecretLeak { index } =>
                write!(f, "🔒 Security Violation at #{}: Cannot mix Secret (s\"...\") with public String", index),
            Self::NumericOverflow { key, type_name, value } =>
                write!(f, "💥 Numeric Overflow: Key '{}' expects '{}', but value is {}", key, type_name, value),
        }
    }
}



#[derive(Debug)]
pub enum Severity {
    Error,
    Warning,
    Debug,
    Info,
}

pub struct DiagnosticInfo {
    pub code: &'static str,   
    pub title: &'static str,  
    pub message: String,      
    pub severity: Severity,
}

pub struct Checker;
impl Checker {
    
    
    pub fn describe_error<'a, S: DataStorage<'a>>(arena: &LidrArena<'_, 'a, S>, err_id: ErrId) -> DiagnosticInfo {
        let raw_err = arena.get_error(err_id).expect("Invalid ErrId");
        
        let tag = raw_err.tag;
        let loc = raw_err.loc as usize;
        let arg = raw_err.arg;

        
        
        if let Some(info) = CheckerLocal::describe(arena, tag, arg, loc) {
            return info;
        }

        
        if let Some(info) = CheckerGlobal::describe(arena, tag, arg, loc) {
            return info;
        }

        
        
        Self::describe_system_error(tag, arg)
    }

    
    fn describe_system_error(tag: u8, arg: u64) -> DiagnosticInfo {
        let err = |code, title, message| DiagnosticInfo { severity: Severity::Error, code, title, message };
        let warn = |code, title, message| DiagnosticInfo { severity: Severity::Warning, code, title, message };

        match tag {
            
            ERR_PARSER_UNEXPECTED => Self::describe_unexpected_token(arg), 
            ERR_PARSER_INVALID_LIT => Self::describe_invalid_lit(arg),     
            
            ERR_PARSER_NO_BLOCK => err("NO_BLOCK", "Missing Block Start", "Expected '^' to start a block definition.".into()),
            ERR_PARSER_NO_TERM  => err("NO_TERM", "Missing Terminator", "Expected ';' at the end.".into()),
            ERR_PARSER_EOF      => err("EOF", "Unexpected EOF", "File ended prematurely.".into()),
            ERR_PARSER_BAD_ENCODING => err("UTF8", "Encoding Error", "Invalid UTF-8 sequences.".into()),

            
            ERR_HASHER_POOL_MISS => err("CORRUPTION", "Arena Corruption", "Hasher accessed invalid pool index.".into()),
            ERR_HASHER_EMPTY_COMPONENT => warn("HASH_EMPTY", "Empty Hash Component", "Hashing empty component reduces security.".into()),
            ERR_HASHER_ALGO_UNKNOWN => err("BAD_ALGO", "Unknown Algo", "Unsupported hash algorithm.".into()),

            ERR_PARSER_ADJACENT_LIT => err("BAD_SYNTAX", "Broken Syntax", "Found unexpected literal. Check for double quotes or missing ';'".into()),
            
            WARN_PARSER_EXTRA_SEMI => warn("EXTRA_SEMI", "Redundant Semicolon", "Double ';;' detected. One is enough.".into()),
            
            _ => err("UNKNOWN", "Unknown Error", format!("Unknown Error Code: {:#x}", tag)),
        }
    }

    fn describe_unexpected_token(arg: u64) -> DiagnosticInfo {
        let found_byte = (arg & 0xFF) as u8;
        let mask = arg >> 8;
        
        let found_str = if found_byte == 0 {
            "EOF".to_string()
        } else {
            format!("'{}'", found_byte as char)
        };

        let mut expected = Vec::with_capacity(4);
        if (mask & EXP_ID) != 0 { expected.push("Identifier"); }
        if (mask & EXP_VAL) != 0 { expected.push("Value"); }
        if (mask & EXP_SEMI) != 0 { expected.push("';'"); }
        if (mask & EXP_BLOCK) != 0 { expected.push("Block start ('^')"); }
        if (mask & EXP_ASSIGN) != 0 { expected.push("Assignment ('<' or '=')"); }
        if (mask & EXP_LIST_ITEM) != 0 { expected.push("List item ('-')"); }
        if (mask & EXP_REL_OP) != 0 { expected.push("Relation ('{', '}')"); }
        if (mask & EXP_MACRO_DEF) != 0 { expected.push("Macro definition ('@')"); }
        if (mask & EXP_HASH) != 0 { expected.push("Hash ('~')"); }
        if (mask & EXP_VERSION) != 0 { expected.push("Version ('vX.Y.Z')"); }

        let exp_msg = match expected.len() {
            0 => "something else".into(),
            1 => expected[0].to_string(),
            _ => {
               let last = expected.pop().unwrap();
                format!("{} or {}", expected.join(", "), last)
            }
        };

        DiagnosticInfo {
            severity: Severity::Error,
            code: "SYNTAX",
            title: "Unexpected Token",
            message: format!("Expected {}, but found {}", exp_msg, found_str),
        }
    }

    
    fn describe_invalid_lit(arg: u64) -> DiagnosticInfo {
        let (reason, title) = match arg {
            LIT_ERR_UNCLOSED   => ("String literal is not closed. Missing quote?", "Unclosed String"),
            LIT_ERR_BAD_NUM    => ("Invalid number format. Check dots, exponents or suffixes.", "Bad Number"),
            LIT_ERR_BAD_SUFFIX => ("Unknown numeric suffix. Use u8, i32, f64 etc.", "Bad Suffix"),
            LIT_ERR_BAD_ESCAPE => ("Invalid escape sequence in string.", "Bad Escape"),
            LIT_ERR_BAD_HASH   => ("Invalid hash format. Expected 32-byte Hex string.", "Bad Hash"),
            LIT_ERR_BAD_VER    => ("Invalid version format. Expected SemVer (v1.0.0).", "Bad Version"),
            _                  => ("Invalid literal syntax.", "Invalid Literal"),
        };
        
        DiagnosticInfo {
            severity: Severity::Error,
            code: "LITERAL",
            title,
            message: reason.to_string(),
        }
    }
}
