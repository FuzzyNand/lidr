use crate::define_reserved_block;
use crate::gnosis::bump::Bump;
use crate::gnosis::gets::{DataStorage, EngineData, ExportData, PassportData};
use crate::gnosis::scan::service::{get_val_as_hash, get_val_as_ver, skip_ws, is_key};
use crate::gnosis::sys::any::Any;

use crate::gnosis::prelude::*;
use crate::gnosis::hash::{DefaultHasher, HashEngine};

use crate::point::gets::reserved::{ReservedBlock, ReservedBlockFactory, ResolveContext, BlockContainer};
use crate::point::gets::syntax::*;
use crate::point::gets::constants::*;
use crate::point::parser::FastParser;
use crate::gnosis::hash::sugar::Hashable;










#[derive(Debug)]
pub struct ExportBlock(pub ExportData);

define_reserved_block! {
    name: ExportBlock,
    data: ExportData,
    variant: Export, 
    factory: ExportBlockFactory,
    keyword: "export",
    
    fields: {
        KEY_NAME    => name    : Str [REQUIRED],
        KEY_FORMAT  => format  : Str,
        KEY_OUTPUT  => output  : Str,
        KEY_BLOCK   => source  : RefStr,
    },
    
    lists: {}
}






#[derive(Debug)]
pub struct PassportBlock(pub PassportData);

define_reserved_block! {
    name: PassportBlock,
    data: PassportData,
    variant: Passport, 
    factory: PassportBlockFactory,
    keyword: "passport",
    
    fields: {
        KEY_NAME             => name             : Str [REQUIRED],
        KEY_AUTHOR           => author           : Str [REQUIRED],
        KEY_DESCRIPTION      => description      : Str,
        KEY_VERSION_LIDR     => version_lidr     : Ver [REQUIRED],
        KEY_VERSION_COMPILER => version_compiler : Ver,
        KEY_BODY_HASH        => body_hash        : Hash,
    },
    
    lists: {
        KEY_ALIAS => aliases : Str
    }
}





#[derive(Debug)]
pub struct EngineBlock(pub EngineData);

define_reserved_block! {
    name: EngineBlock,
    data: EngineData,
    variant: Engine,
    factory: EngineBlockFactory,
    keyword: "engine",
    
    fields: {
        KEY_DAEMON_CONSTRAINT => constraint  : Str,
        KEY_PLUGINS           => plugins     : Val, 
        KEY_LISTEN            => listen      : Val,
        KEY_PERFORMANCE       => performance : Val,
        KEY_LOGGING           => logging     : Val,
    },
    
    lists: {}
}

