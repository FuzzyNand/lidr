use crate::gnosis::wasm::wasmer::{imports, Function, FunctionEnv, FunctionEnvMut, Store, Module, Instance, WasmPtr, TypedFunction};

use crate::gnosis::sys::marker::PhantomData;
use crate::gnosis::gets::*;
use crate::gnosis::prelude::*;
use crate::gnosis::sys::fs;
use crate::point::gets::reserved::BlockContainer;
use crate::{impl_getter, impl_setter, impl_storage_io};
use crate::point::gets::syntax::LidrArena;
use crate::point::gets::data::DataStorage;
use crate::gnosis::wasm::types::{ExecutionPhase, LidrHostEnv, ResourceQuota};
use crate::gnosis::hash::{DefaultHasher, HashFactory, HashDigest};
use crate::point::manager::NoOpDriver;
use crate::gnosis::path::FsPath;
use crate::gnosis::secret::SecretVal;
use crate::gnosis::version::parse_version;
use crate::gnosis::num::{IntVal, FloatVal};



struct LoadedPlugin {
    name: String,
    instance: Instance,
    env: FunctionEnv<LidrHostEnv>,
    transform_fn: Option<TypedFunction<(), ()>>,
    validate_fn: Option<TypedFunction<(), ()>>,
}


pub struct PluginManager<'a, S: DataStorage<'a>> {
    store: Store,
    pub plugins: Vec<LoadedPlugin>, 
    default_quota: ResourceQuota,
    _marker: PhantomData<&'a S>,
}


impl<'a, S: DataStorage<'a> + 'static> PluginManager<'a, S> {
    pub fn new() -> Self {
        let store = Store::default(); 
        Self {
            store,
            plugins: Vec::new(),
            default_quota: ResourceQuota::default(),
            _marker: PhantomData,
        }
    }

    pub fn set_quota(&mut self, quota: ResourceQuota) {
        self.default_quota = quota;
    }

    pub fn load_plugins(&mut self, paths: &[&str]) -> Result<()> {
        for path_str in paths {
            let wasm_path = std::path::Path::new(path_str);
            let cache_path = wasm_path.with_extension("lidr-cache");
            let hash_path = wasm_path.with_extension("lidr-hash");

            let wasm_bytes = fs::read(wasm_path).into_diagnostic()?;
            let current_hash = HashFactory::default().hash_bytes(&wasm_bytes);

            let cache_is_valid = if cache_path.exists() && hash_path.exists() {
                if let Ok(stored_hash_bytes) = fs::read(&hash_path) {
                    stored_hash_bytes == current_hash.as_bytes()
                } else { false }
            } else { false };

            let module = unsafe {
                if cache_is_valid {
                    match Module::deserialize_from_file(&self.store, &cache_path) {
                        Ok(m) => m,
                        Err(_) => self.compile_and_cache(&wasm_bytes, &cache_path, &hash_path, &current_hash)?,
                    }
                } else {
                    self.compile_and_cache(&wasm_bytes, &cache_path, &hash_path, &current_hash)?
                }
            };

            let env_data = LidrHostEnv {
                arena_ptr: 0,
                memory: None,
                quota: self.default_quota.clone(),
                hasher_stack_ptr: 0,
                used_nodes: 0,
                used_bytes: 0,
                phase: ExecutionPhase::Transform,
            };
            let env = FunctionEnv::new(&mut self.store, env_data);

            let import_object = imports! {
                "lidr_env" => {
                    
                    "log" => Function::new_typed_with_env(&mut self.store, &env, host_log::<S>),
                    "report_error" => Function::new_typed_with_env(&mut self.store, &env, host_report_error::<S>),
                    "get_arena_size"=> Function::new_typed_with_env(&mut self.store, &env, host_get_arena_size::<S>),

                    
                    "get_head_hash_count" => Function::new_typed_with_env(&mut self.store, &env, host_get_head_hash_count::<S>),
                    "get_head_hash"       => Function::new_typed_with_env(&mut self.store, &env, host_get_head_hash::<S>),
                    "get_head_ver_count"  => Function::new_typed_with_env(&mut self.store, &env, host_get_head_ver_count::<S>),
                    "get_head_ver"        => Function::new_typed_with_env(&mut self.store, &env, host_get_head_ver::<S>),
                    
                    
                    "create_str"  => Function::new_typed_with_env(&mut self.store, &env, host_create_str::<S>),
                    "read_str"    => Function::new_typed_with_env(&mut self.store, &env, host_read_str::<S>),
                    "get_str_len" => Function::new_typed_with_env(&mut self.store, &env, host_get_str_len::<S>),

                    
                    "create_path"  => Function::new_typed_with_env(&mut self.store, &env, host_create_path::<S>),
                    "read_path"    => Function::new_typed_with_env(&mut self.store, &env, host_read_path::<S>),
                    "get_path_len" => Function::new_typed_with_env(&mut self.store, &env, host_get_path_len::<S>),

                    
                    "create_secret"  => Function::new_typed_with_env(&mut self.store, &env, host_create_secret::<S>),
                    "read_secret"    => Function::new_typed_with_env(&mut self.store, &env, host_read_secret::<S>),
                    "get_secret_len" => Function::new_typed_with_env(&mut self.store, &env, host_get_secret_len::<S>),

                    
                    "create_ver"     => Function::new_typed_with_env(&mut self.store, &env, host_create_ver::<S>),
                    "read_ver"       => Function::new_typed_with_env(&mut self.store, &env, host_read_ver::<S>),
                    "get_ver_len"    => Function::new_typed_with_env(&mut self.store, &env, host_get_ver_len::<S>),

                    
                    "create_hash"    => Function::new_typed_with_env(&mut self.store, &env, host_create_hash::<S>),
                    "read_hash"      => Function::new_typed_with_env(&mut self.store, &env, host_read_hash::<S>),
                    

                    
                    
                    "create_int"     => Function::new_typed_with_env(&mut self.store, &env, host_create_int::<S>),
                    "read_int"       => Function::new_typed_with_env(&mut self.store, &env, host_read_int::<S>),
                    "get_int_len"    => Function::new_typed_with_env(&mut self.store, &env, host_get_int_len::<S>),
                    
                    "create_float"   => Function::new_typed_with_env(&mut self.store, &env, host_create_float::<S>),
                    "read_float"     => Function::new_typed_with_env(&mut self.store, &env, host_read_float::<S>),
                    "get_float_len"  => Function::new_typed_with_env(&mut self.store, &env, host_get_float_len::<S>),

                    
                    "get_counts" => Function::new_typed_with_env(&mut self.store, &env, host_get_counts::<S>),

                    
                    "create_val"    => Function::new_typed_with_env(&mut self.store, &env, host_create_val::<S>),
                    "get_val_tag"   => Function::new_typed_with_env(&mut self.store, &env, host_get_val_tag::<S>),
                    "get_val_data"  => Function::new_typed_with_env(&mut self.store, &env, host_get_val_data::<S>),
                    "set_val_tag"   => Function::new_typed_with_env(&mut self.store, &env, host_set_val_tag::<S>),
                    "set_val_data"  => Function::new_typed_with_env(&mut self.store, &env, host_set_val_data::<S>),

                    
                    "add_def"       => Function::new_typed_with_env(&mut self.store, &env, host_add_def::<S>),
                    "get_def_key"   => Function::new_typed_with_env(&mut self.store, &env, host_get_def_key::<S>),
                    "get_def_type"  => Function::new_typed_with_env(&mut self.store, &env, host_get_def_type::<S>),
                    "get_def_body"  => Function::new_typed_with_env(&mut self.store, &env, host_get_def_body::<S>),
                    "get_def_flags" => Function::new_typed_with_env(&mut self.store, &env, host_get_def_flags::<S>),
                    "set_def_key"   => Function::new_typed_with_env(&mut self.store, &env, host_set_def_key::<S>),
                    "set_def_type"  => Function::new_typed_with_env(&mut self.store, &env, host_set_def_type::<S>),
                    "set_def_body"  => Function::new_typed_with_env(&mut self.store, &env, host_set_def_body::<S>),
                    "set_def_flags" => Function::new_typed_with_env(&mut self.store, &env, host_set_def_flags::<S>),

                    
                    "add_list"      => Function::new_typed_with_env(&mut self.store, &env, host_add_list::<S>),
                    "get_list_key"  => Function::new_typed_with_env(&mut self.store, &env, host_get_list_key::<S>),
                    "get_list_type" => Function::new_typed_with_env(&mut self.store, &env, host_get_list_type::<S>),
                    "get_list_len"  => Function::new_typed_with_env(&mut self.store, &env, host_get_list_len::<S>),
                    "get_list_item" => Function::new_typed_with_env(&mut self.store, &env, host_get_list_item::<S>),
                    "set_list_key"  => Function::new_typed_with_env(&mut self.store, &env, host_set_list_key::<S>),
                    "set_list_type" => Function::new_typed_with_env(&mut self.store, &env, host_set_list_type::<S>),

                    
                    "add_rel"       => Function::new_typed_with_env(&mut self.store, &env, host_add_rel::<S>),
                    "get_rel_left"  => Function::new_typed_with_env(&mut self.store, &env, host_get_rel_left::<S>),
                    "get_rel_op"    => Function::new_typed_with_env(&mut self.store, &env, host_get_rel_op::<S>),
                    "get_rel_right" => Function::new_typed_with_env(&mut self.store, &env, host_get_rel_right::<S>),
                    "set_rel_left"  => Function::new_typed_with_env(&mut self.store, &env, host_set_rel_left::<S>),
                    "set_rel_op"    => Function::new_typed_with_env(&mut self.store, &env, host_set_rel_op::<S>),
                    "set_rel_right" => Function::new_typed_with_env(&mut self.store, &env, host_set_rel_right::<S>),

                    
                    "get_block_len"  => Function::new_typed_with_env(&mut self.store, &env, host_get_block_len::<S>),
                    "get_block_stmt" => Function::new_typed_with_env(&mut self.store, &env, host_get_block_stmt::<S>), 
                    "add_block"      => Function::new_typed_with_env(&mut self.store, &env, host_add_block::<S>),

                    
                    "get_stmt_info"  => Function::new_typed_with_env(&mut self.store, &env, host_get_stmt_info::<S>), 
                    "set_stmt_info"  => Function::new_typed_with_env(&mut self.store, &env, host_set_stmt_info::<S>),

                    
                    "get_macro_name" => Function::new_typed_with_env(&mut self.store, &env, host_get_macro_name::<S>),
                    "get_call_info"  => Function::new_typed_with_env(&mut self.store, &env, host_get_call_info::<S>),
                    "get_call_arg"   => Function::new_typed_with_env(&mut self.store, &env, host_get_call_arg::<S>),

                    
                    "get_macro_body"     => Function::new_typed_with_env(&mut self.store, &env, host_get_macro_body::<S>),
                    "get_macro_ret"      => Function::new_typed_with_env(&mut self.store, &env, host_get_macro_ret::<S>),
                    "get_macro_arg_len"  => Function::new_typed_with_env(&mut self.store, &env, host_get_macro_arg_len::<S>),
                    "get_macro_arg_name" => Function::new_typed_with_env(&mut self.store, &env, host_get_macro_arg_name::<S>), 
                    "get_macro_arg_type" => Function::new_typed_with_env(&mut self.store, &env, host_get_macro_arg_type::<S>), 

                    
                    "get_call_name"    => Function::new_typed_with_env(&mut self.store, &env, host_get_call_name::<S>),
                    "get_call_arg_len" => Function::new_typed_with_env(&mut self.store, &env, host_get_call_arg_len::<S>),
                    "get_call_arg_val" => Function::new_typed_with_env(&mut self.store, &env, host_get_call_arg_val::<S>), 
                    "set_call_name"    => Function::new_typed_with_env(&mut self.store, &env, host_set_call_name::<S>),

                    
                    "get_ref_len"    => Function::new_typed_with_env(&mut self.store, &env, host_get_ref_len::<S>),
                    "get_ref_item"   => Function::new_typed_with_env(&mut self.store, &env, host_get_ref_item::<S>), 
                    "add_ref"        => Function::new_typed_with_env(&mut self.store, &env, host_add_ref::<S>),

                    
                    "get_reserved_block_kind" => Function::new_typed_with_env(&mut self.store, &env, host_get_reserved_block_kind::<S>),
                    "get_reserved_block_count" => Function::new_typed_with_env(&mut self.store, &env, host_get_reserved_block_count::<S>),

                    
                    "passport_get_name" => Function::new_typed_with_env(&mut self.store, &env, host_passport_get_name::<S>),
                    "passport_get_author" => Function::new_typed_with_env(&mut self.store, &env, host_passport_get_author::<S>),
                    "passport_get_version" => Function::new_typed_with_env(&mut self.store, &env, host_passport_get_version::<S>),

                    
                    "export_get_name" => Function::new_typed_with_env(&mut self.store, &env, host_export_get_name::<S>),
                    "export_set_name" => Function::new_typed_with_env(&mut self.store, &env, host_export_set_name::<S>),
                    "export_get_format" => Function::new_typed_with_env(&mut self.store, &env, host_export_get_format::<S>),
                    "export_set_format" => Function::new_typed_with_env(&mut self.store, &env, host_export_set_format::<S>),
                    "export_get_output" => Function::new_typed_with_env(&mut self.store, &env, host_export_get_output::<S>),
                    "export_set_output" => Function::new_typed_with_env(&mut self.store, &env, host_export_set_output::<S>),
                    "export_get_source" => Function::new_typed_with_env(&mut self.store, &env, host_export_get_source::<S>),
                    "export_set_source" => Function::new_typed_with_env(&mut self.store, &env, host_export_set_source::<S>),

                }
            };

            let instance = Instance::new(&mut self.store, &module, &import_object).into_diagnostic()?;
            
            let memory = instance.exports.get_memory("memory").into_diagnostic()?.clone();
            env.as_mut(&mut self.store).memory = Some(memory);

            let transform_fn = instance.exports.get_typed_function(&mut self.store, "transform").ok();
            let validate_fn = instance.exports.get_typed_function(&mut self.store, "validate").ok();

            self.plugins.push(LoadedPlugin {
                name: path_str.to_string(),
                instance,
                env,
                transform_fn,
                validate_fn,
            });
        }
        Ok(())
    }

    fn compile_and_cache(&self, wasm_bytes: &[u8], cache_path: &std::path::Path, hash_path: &std::path::Path, hash: &HashDigest) -> Result<Module> {
        let module = Module::new(&self.store, wasm_bytes).into_diagnostic()?;
        module.serialize_to_file(cache_path).into_diagnostic()?;
        fs::write(hash_path, hash.as_bytes()).into_diagnostic()?;
        Ok(module)
    }

    pub fn run_transform(&mut self, arena: &mut LidrArena<'_, 'a, S>) -> Result<()> {
        if self.plugins.is_empty() { return Ok(()); }
        let arena_ptr = arena as *mut LidrArena<'_, 'a, S> as usize;

        for plugin in &self.plugins {
            if let Some(func) = &plugin.transform_fn {
                let env_data = plugin.env.as_mut(&mut self.store);
                env_data.phase = ExecutionPhase::Transform;

                env_data.arena_ptr = arena_ptr;
                
                if let Err(e) = func.call(&mut self.store) {
                    crate::gnosis::telemetry::error!("❌ Plugin '{}' transform failed: {}", plugin.name, e);
                    return Err(miette::miette!("Plugin execution error: {}", e));
                }
            }
        }
        Ok(())
    }

    

    pub fn run_validate(&mut self, arena: &mut LidrArena<'_, 'a, S>) -> Result<()> {
        if self.plugins.is_empty() { return Ok(()); }
        let arena_ptr = arena as *mut LidrArena<'_, 'a, S> as usize;

        for plugin in &self.plugins {
            if let Some(func) = &plugin.validate_fn {
                let env_data = plugin.env.as_mut(&mut self.store);

                env_data.phase = ExecutionPhase::Validate;

                env_data.arena_ptr = arena_ptr;
                
                if let Err(e) = func.call(&mut self.store) {
                    crate::gnosis::telemetry::error!("❌ Plugin '{}' validation failed: {}", plugin.name, e);
                    return Err(miette::miette!("Plugin validation error: {}", e));
                }
            }
        }
        Ok(())
    }

    pub fn run_pipeline(&mut self, arena: &mut LidrArena<'_, 'a, S>) -> Result<()> {
        if self.plugins.is_empty() { return Ok(()); }
        let arena_ptr = arena as *mut LidrArena<'_, 'a, S> as usize;

        for i in 0..self.plugins.len() {
            let plugin = &self.plugins[i];
            let env_data = plugin.env.as_mut(&mut self.store);
            env_data.arena_ptr = arena_ptr;
            env_data.used_nodes = 0;
            env_data.used_bytes = 0;

            if let Some(f) = &self.plugins[i].transform_fn {
                env_data.phase = ExecutionPhase::Transform; 
                f.call(&mut self.store).into_diagnostic()?;
            } else if let Some(f) = &self.plugins[i].validate_fn {
                env_data.phase = ExecutionPhase::Validate; 
                f.call(&mut self.store).into_diagnostic()?;
            }
        }
        Ok(())
    }

    pub fn run_transform_single(&mut self, arena: &mut LidrArena<'_, 'a, S>, hasher_stack: &mut Vec<DefaultHasher>, _stmt_id: StmtId) -> Result<()> {
        if self.plugins.is_empty() { return Ok(()); }
        let arena_ptr = arena as *mut LidrArena<'_, 'a, S> as usize;
        let hasher_stack_ptr = hasher_stack as *mut Vec<DefaultHasher> as usize; 

        for plugin in &self.plugins {
            if let Some(func) = &plugin.transform_fn {
                let env_data = plugin.env.as_mut(&mut self.store);
                env_data.arena_ptr = arena_ptr;
                env_data.hasher_stack_ptr = hasher_stack_ptr; 
                
                if let Err(e) = func.call(&mut self.store) {
                    crate::gnosis::telemetry::error!("❌ Plugin '{}' transform single failed: {}", plugin.name, e);
                }
            }
        }
        Ok(())
    }
}



macro_rules! get_arena {
    
    
    
    
    ($env:expr) => { unsafe { &mut *($env.data().arena_ptr as *mut LidrArena<S>) } };
}

macro_rules! get_memory {
    ($env:expr) => { $env.data().memory.as_ref().expect("Memory not linked") };
}





fn host_get_tag<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, val_id: u32) -> u32 {
    let arena = get_arena!(env);
    *arena.val_tags.get(val_id as usize).unwrap_or(&0) as u32
}

fn host_get_data<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, val_id: u32) -> u64 {
    let arena = get_arena!(env);
    *arena.val_data.get(val_id as usize).unwrap_or(&0)
}

fn host_get_str_len<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, pool_idx: u32) -> u32 {
    let arena = get_arena!(env);
    if let Some(s) = arena.get_bytes(StrId(pool_idx)) {
        s.len() as u32
    } else { 0 }
}



fn host_set_stmt_info<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, stmt_id: u32, kind: u32, idx: u32) {
    let arena = get_arena!(env);
    if let Some(packed) = arena.stmt_table.get_mut(stmt_id as usize) {
        use crate::point::gets::syntax::StmtPacked;
        *packed = StmtPacked::pack(kind as u8, idx);
    }
}

fn host_read_str<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, pool_idx: u32, ptr: u32) {
    let arena_ptr = env.data().arena_ptr as *const LidrArena<S>;
    let bytes = unsafe {
        if let Some(str_ref) = (*arena_ptr).get_bytes(StrId(pool_idx)) {
            str_ref
        } else { return; }
    };
    let memory = get_memory!(env).clone();
    let view = memory.view(&env);
    let wasm_ptr = WasmPtr::<u8>::new(ptr);
    let _ = wasm_ptr.slice(&view, bytes.len() as u32).map(|slice| slice.write_slice(bytes));
}

fn host_create_str<'a, S: DataStorage<'a>>(mut env: FunctionEnvMut<LidrHostEnv>, ptr: u32, len: u32) -> u64 {
    if !env.data_mut().check_mem_limit(len as u64) { return u64::MAX; }

    let memory = get_memory!(env).clone();
    let view = memory.view(&env);
    let wasm_ptr = WasmPtr::<u8>::new(ptr);
    
    
    
    
    
    
    
    
    
    
    let mut buffer = vec![0u8; len as usize];
    if let Ok(slice) = wasm_ptr.slice(&view, len) {
        if slice.read_slice(&mut buffer).is_ok() {
            let arena = get_arena!(env);
            
            let bumped_slice = arena.bump.alloc_slice_copy(&buffer);
            
            let static_slice: &'a [u8] = unsafe { std::mem::transmute(bumped_slice) };
            
            return arena.put_bytes(static_slice).0 as u64;
        }
    }
    u64::MAX
}

fn host_create_val<'a, S: DataStorage<'a>>(mut env: FunctionEnvMut<LidrHostEnv>, tag: u32, data: u64) -> u32 {
    if !env.data_mut().check_node_limit(1) { return u32::MAX; }
    let arena = get_arena!(env);
    arena.add_val(tag as u8, data, crate::point::gets::syntax::Range::new(0, 0)).0
}

fn host_set_val<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, id: u32, tag: u32, data: u64) {
    let arena = get_arena!(env);
    let idx = id as usize;
    if idx < arena.val_tags.len() {
        arena.val_tags[idx] = tag as u8;
        arena.val_data[idx] = data;
    }
}

fn host_report_error<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, code: u32, loc_idx: u32, arg: u64) {
    let arena = get_arena!(env);
    arena.report_error(code as u8, loc_idx, arg, (0,0));
}

fn host_log<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, ptr: u32, len: u32) {
    let memory = get_memory!(env).clone();
    let view = memory.view(&env);
    let wasm_ptr = WasmPtr::<u8>::new(ptr);
    if let Ok(s) = wasm_ptr.read_utf8_string(&view, len) {
        
    }
}

fn host_get_arena_size<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>) -> u32 {
    let arena = get_arena!(env);
    arena.val_tags.len() as u32
}

fn host_get_call_info<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, call_idx: u32, out_count_ptr: u32) -> u64 {
    let arena = get_arena!(env);
    let idx = call_idx as usize;
    if idx >= arena.call_names.len() { return 0; }
    let name = arena.call_names[idx];
    let crate::point::gets::syntax::Range{start: _, len: args_len} = arena.call_ranges[idx];

    let memory = get_memory!(env).clone();
    let view = memory.view(&env);
    let _ = WasmPtr::<u32>::new(out_count_ptr).write(&view, args_len);
    name.0 as u64
}

fn host_get_call_arg<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, call_idx: u32, arg_idx: u32) -> u32 {
    let arena = get_arena!(env);
    let idx = call_idx as usize;
    if idx >= arena.call_ranges.len() { return u32::MAX; }
    
    let crate::point::gets::syntax::Range{start, len} = arena.call_ranges[idx];
    if arg_idx >= len { return u32::MAX; }
    
    arena.call_args_data[(start + arg_idx) as usize].0
}

fn host_get_val_batch<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, start_id: u32, count: u32, ptr: u32) {
    let arena = get_arena!(env);
    let memory = get_memory!(env).clone();
    let view = memory.view(&env);
    
    let wasm_ptr = WasmPtr::<u64>::new(ptr);
    let slice = wasm_ptr.slice(&view, count).expect("WASM mem error");
    
    for i in 0..count {
        let idx = (start_id + i) as usize;
        if idx < arena.val_tags.len() {
            let tag = arena.val_tags[idx] as u64;
            let data = arena.val_data[idx];
            
            
            
            let packed = (data << 8) | tag;
            slice.index(i as u64).write(packed).ok();
        }
    }
}

fn host_get_def_count<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>) -> u32 {
    let arena = get_arena!(env);
    arena.def_keys.len() as u32
}


fn host_get_def_value<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, def_idx: u32) -> u32 {
    let arena = get_arena!(env);
    let idx = def_idx as usize;
    if idx >= arena.def_bodies.len() { return u32::MAX; }
    arena.def_bodies[idx].0
}

fn host_get_counts<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, ptr: u32) {
    let arena = get_arena!(env);
    let counts = [
        arena.val_tags.len() as u32,
        arena.def_keys.len() as u32,
        arena.list_keys.len() as u32,
        arena.rel_lefts.len() as u32,
        arena.block_ranges.len() as u32,
        arena.macro_names.len() as u32,
    ];
    
    let memory = get_memory!(env).clone();
    let view = memory.view(&env);
    let wasm_ptr = WasmPtr::<u32>::new(ptr);
    let _ = wasm_ptr.slice(&view, 6).map(|slice| {
        for (i, c) in counts.iter().enumerate() {
            slice.index(i as u64).write(*c).ok();
        }
    });
}

fn host_get_list_len<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32) -> u32 {
    let arena = get_arena!(env);
    if let Some(range) = arena.list_ranges.get(idx as usize) {
        range.len
    } else { 0 }
}

fn host_get_list_item<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, list_idx: u32, offset: u32) -> u32 {
    let arena = get_arena!(env);
    if let Some(range) = arena.list_ranges.get(list_idx as usize) {
        if offset < range.len {
            let item_val_id = arena.list_data[(range.start + offset) as usize];
            return item_val_id.0;
        }
    }
    u32::MAX
}



fn host_get_block_len<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, block_idx: u32) -> u32 {
    let arena = get_arena!(env);
    if let Some(range) = arena.block_ranges.get(block_idx as usize) {
        range.len
    } else { 0 }
}


fn host_get_block_stmt<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, block_idx: u32, offset: u32) -> u32 {
    let arena = get_arena!(env);
    if let Some(range) = arena.block_ranges.get(block_idx as usize) {
        if offset < range.len {
            return arena.block_data[(range.start + offset) as usize].0;
        }
    }
    u32::MAX
}


fn host_get_stmt_info<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, stmt_id: u32) -> u64 {
    let arena = get_arena!(env);
    if let Some(packed) = arena.stmt_table.get(stmt_id as usize) {
        packed.0 
    } else {
        0
    }
}



macro_rules! get_arena {
    ($env:expr) => { unsafe { &mut *($env.data().arena_ptr as *mut LidrArena<S>) } };
}

macro_rules! get_memory {
    ($env:expr) => { $env.data().memory.as_ref().expect("Memory not linked") };
}




impl_getter!(raw host_get_val_tag, val_tags, u8);

fn host_get_val_data<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32) -> u64 {
    let arena = get_arena!(env);
    *arena.val_data.get(idx as usize).unwrap_or(&0)
}
impl_setter!(raw host_set_val_tag, val_tags, u8);
fn host_set_val_data<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32, val: u64) {
    let arena = get_arena!(env);
    if let Some(d) = arena.val_data.get_mut(idx as usize) { *d = val; }
}


impl_getter!(host_get_def_key, def_keys, StrId);
impl_getter!(host_get_def_type, def_types, StrId);
impl_getter!(host_get_def_body, def_bodies, ValId);
impl_getter!(raw host_get_def_flags, def_flags, u8);

impl_setter!(host_set_def_key, def_keys, StrId);
impl_setter!(host_set_def_type, def_types, StrId);
impl_setter!(host_set_def_body, def_bodies, ValId);
impl_setter!(raw host_set_def_flags, def_flags, u8);


impl_getter!(host_get_rel_left, rel_lefts, ValId);
impl_getter!(raw host_get_rel_op, rel_ops, u8);
impl_getter!(host_get_rel_right, rel_rights, ValId);

impl_setter!(host_set_rel_left, rel_lefts, ValId);
impl_setter!(raw host_set_rel_op, rel_ops, u8);
impl_setter!(host_set_rel_right, rel_rights, ValId);


impl_getter!(host_get_list_key, list_keys, StrId);
impl_getter!(host_get_list_type, list_types, StrId);
impl_setter!(host_set_list_key, list_keys, StrId);
impl_setter!(host_set_list_type, list_types, StrId);


impl_getter!(host_get_macro_name, macro_names, StrId);








fn host_add_def<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, key: u32, type_idx: u32, is_const: u32, val_id: u32) -> u32 {
    let arena = get_arena!(env);
    let mut noop_driver = NoOpDriver;

    
    let hasher_stack_ptr = env.data().hasher_stack_ptr;
    if hasher_stack_ptr == 0 { return u32::MAX; } 
    
    
    let hasher_stack = unsafe { &mut *(hasher_stack_ptr as *mut Vec<DefaultHasher>) };
    
    let stmt = arena.add_def(
        StrId(key), StrId(type_idx), is_const != 0, ValId(val_id), 
        crate::point::gets::syntax::Range::new(0, 0), 
        &mut noop_driver, hasher_stack 
    );
    stmt.0
}


fn host_add_rel<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, left: u32, op: u32, right: u32) -> u32 {
    let arena = get_arena!(env);
    let mut noop_driver = NoOpDriver;
    
    let hasher_stack_ptr = env.data().hasher_stack_ptr;
    if hasher_stack_ptr == 0 { return u32::MAX; } 
    
    
    let hasher_stack = unsafe { &mut *(hasher_stack_ptr as *mut Vec<DefaultHasher>) };
    
    let stmt = arena.add_rel(
        ValId(left), op as u8, ValId(right),
        crate::point::gets::syntax::Range::new(0, 0),
        &mut noop_driver, hasher_stack
    );
    stmt.0
}



fn host_add_list<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, key: u32, type_idx: u32, items_ptr: u32, count: u32) -> u32 {
    let memory = get_memory!(env).clone();
    let view = memory.view(&env);
    let slice_ptr = WasmPtr::<u32>::new(items_ptr);
    
    
    
    
    let mut items_buf = vec![0u32; count as usize];
    if slice_ptr.slice(&view, count).and_then(|s| s.read_slice(&mut items_buf)).is_err() {
        return u32::MAX; 
    }

    let arena = get_arena!(env);
    
    let start = arena.list_data.len() as u32;
    for id in items_buf {
        arena.list_data.push(ValId(id));
    }
    
    let mut noop_driver = NoOpDriver;
    
    
    let hasher_stack_ptr = env.data().hasher_stack_ptr;
    if hasher_stack_ptr == 0 { return u32::MAX; } 
    
    
    let hasher_stack = unsafe { &mut *(hasher_stack_ptr as *mut Vec<DefaultHasher>) };

    let stmt = arena.add_list(
        StrId(key), StrId(type_idx), start, count,
        crate::point::gets::syntax::Range::new(0, 0),
        &mut noop_driver, hasher_stack
    );
    stmt.0
}



fn host_add_block<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, stmts_ptr: u32, count: u32) -> u32 {
    let memory = get_memory!(env).clone();
    let view = memory.view(&env);
    let slice_ptr = WasmPtr::<u32>::new(stmts_ptr);
    
    let mut stmts_buf = vec![0u32; count as usize];
    if slice_ptr.slice(&view, count).and_then(|s| s.read_slice(&mut stmts_buf)).is_err() {
        return u32::MAX;
    }

    let arena = get_arena!(env);
    
    
    
    
    
    
    let stmts_ids: &[StmtId] = unsafe { std::mem::transmute(&stmts_buf[..]) };
    
    
    let hasher_stack_ptr = env.data().hasher_stack_ptr;
    if hasher_stack_ptr == 0 { return u32::MAX; } 
    
    
    let hasher_stack = unsafe { &mut *(hasher_stack_ptr as *mut Vec<DefaultHasher>) };
    let block_id = arena.put_block(stmts_ids, &mut hasher_stack.last_mut().expect("Hasher stack is empty in FFI context"));
    
    
    use crate::point::gets::constants::TAG_BLOCK;
    let val_id = arena.add_val(TAG_BLOCK, block_id.0 as u64, crate::point::gets::syntax::Range::new(0, 0));
    
    val_id.0
}

impl_storage_io! {
    type: FsPath,
    id: PathId,
    pool_put: put_path,
    pool_get: get_path,
    from_bytes: |bytes| {
        std::str::from_utf8(&bytes).ok().map(|s| FsPath::new(s))
    },
    to_bytes: |obj| {
        
        
        obj.to_string().into_bytes() 
    },
    funcs: (host_create_path, host_read_path, host_get_path_len)
}


impl_storage_io! {
    type: SecretVal,
    id: SecretId,
    pool_put: put_secret,
    pool_get: get_secret,
    from_bytes: |bytes| {
        std::str::from_utf8(&bytes).ok().map(|s| SecretVal::new(s.to_string()))
    },
    to_bytes: |obj| {
        obj.expose().as_bytes().to_vec()
    },
    funcs: (host_create_secret, host_read_secret, host_get_secret_len)
}


impl_storage_io! {
    type: SemVer,
    id: VerId,
    pool_put: put_version,
    pool_get: get_version,
    from_bytes: |bytes| {
        std::str::from_utf8(&bytes).ok().and_then(|s| parse_version(s).ok())
    },
    to_bytes: |obj| {
        obj.to_string().into_bytes()
    },
    funcs: (host_create_ver, host_read_ver, host_get_ver_len)
}


impl_storage_io! {
    type: IntVal,
    id: IntId,
    pool_put: put_int,
    pool_get: get_int,
    from_bytes: |bytes| {
        
        
        
        
        
        std::str::from_utf8(&bytes).ok().and_then(|s| s.parse::<i64>().ok().map(IntVal::I64))
    },
    to_bytes: |obj| {
        obj.to_string().into_bytes()
    },
    funcs: (host_create_int, host_read_int, host_get_int_len)
}


impl_storage_io! {
    type: FloatVal,
    id: FloatId,
    pool_put: put_float,
    pool_get: get_float,
    from_bytes: |bytes| {
        std::str::from_utf8(&bytes).ok().and_then(|s| s.parse::<f64>().ok().map(FloatVal::F64))
    },
    to_bytes: |obj| {
        obj.to_string().into_bytes()
    },
    funcs: (host_create_float, host_read_float, host_get_float_len)
}




fn host_create_hash<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, ptr: u32) -> u32 {
    let memory = get_memory!(env).clone();
    let view = memory.view(&env);
    let wasm_ptr = WasmPtr::<u8>::new(ptr);
    let mut buffer = [0u8; 32];
    
    if wasm_ptr.slice(&view, 32).and_then(|s| s.read_slice(&mut buffer)).is_ok() {
        let arena = get_arena!(env);
        let hash = HashDigest::new(buffer);
        return arena.put_hash(hash).0;
    }
    u32::MAX
}

fn host_read_hash<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, id: u32, ptr: u32) {
    let arena_ptr = env.data().arena_ptr as *const LidrArena<S>;
    let bytes = unsafe {
        if let Some(hash) = (*arena_ptr).get_hash(crate::point::gets::syntax::HashId(id)) {
            hash.as_bytes()
        } else {
            return;
        }
    };
    let memory = get_memory!(env).clone();
    let view = memory.view(&env);
    let wasm_ptr = WasmPtr::<u8>::new(ptr);
    let _ = wasm_ptr.slice(&view, 32).map(|slice| slice.write_slice(bytes));
}



fn host_get_head_hash_count<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>) -> u32 {
    let arena = get_arena!(env);
    arena.head_passport_hashes.len() as u32
}

fn host_get_head_hash<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32) -> u32 {
    let arena = get_arena!(env);
    arena.head_passport_hashes.get(idx as usize).copied().unwrap_or(crate::point::gets::syntax::HashId::NONE).0
}

fn host_get_head_ver_count<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>) -> u32 {
    let arena = get_arena!(env);
    arena.head_passport_versions.len() as u32
}

fn host_get_head_ver<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32) -> u32 {
    let arena = get_arena!(env);
    arena.head_passport_versions.get(idx as usize).copied().unwrap_or(crate::point::gets::syntax::VerId::NONE).0
}



impl_getter!(host_get_macro_body, macro_bodies, BlockId);
impl_getter!(opt host_get_macro_ret, macro_ret_types, StrId);

fn host_get_macro_arg_len<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32) -> u32 {
    let arena = get_arena!(env);
    if let Some(range) = arena.macro_args_ranges.get(idx as usize) { range.len } else { 0 }
}

fn host_get_macro_arg_name<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, macro_idx: u32, offset: u32) -> u32 {
    let arena = get_arena!(env);
    if let Some(range) = arena.macro_args_ranges.get(macro_idx as usize) {
        if offset < range.len {
            let (name_id, _) = arena.macro_args_data[(range.start + offset) as usize];
            return name_id.0;
        }
    }
    u32::MAX
}

fn host_get_macro_arg_type<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, macro_idx: u32, offset: u32) -> u32 {
    let arena = get_arena!(env);
    if let Some(range) = arena.macro_args_ranges.get(macro_idx as usize) {
        if offset < range.len {
            let (_, type_id) = arena.macro_args_data[(range.start + offset) as usize];
            return type_id.0;
        }
    }
    u32::MAX
}



impl_getter!(host_get_call_name, call_names, StrId);
impl_setter!(host_set_call_name, call_names, StrId);

fn host_get_call_arg_len<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32) -> u32 {
    let arena = get_arena!(env);
    if let Some(range) = arena.call_ranges.get(idx as usize) { range.len } else { 0 }
}

fn host_get_call_arg_val<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, call_idx: u32, offset: u32) -> u32 {
    let arena = get_arena!(env);
    if let Some(range) = arena.call_ranges.get(call_idx as usize) {
        if offset < range.len {
            return arena.call_args_data[(range.start + offset) as usize].0;
        }
    }
    u32::MAX
}



fn host_get_ref_len<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, val_id: u32) -> u32 {
    let arena = get_arena!(env);
    
    
    let idx = val_id as usize;
    if idx >= arena.val_tags.len() { return 0; }
    if arena.val_tags[idx] != crate::point::gets::constants::TAG_REF { return 0; }
    
    let ref_idx = arena.val_data[idx] as usize;
    if let Some(range) = arena.ref_ranges.get(ref_idx) {
        range.len
    } else {
        0
    }
}


fn host_get_ref_item<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, val_id: u32, offset: u32) -> u32 {
    let arena = get_arena!(env);
    
    let idx = val_id as usize;
    if idx >= arena.val_tags.len() { return u32::MAX; }
    
    let ref_idx = arena.val_data[idx] as usize;
    if let Some(range) = arena.ref_ranges.get(ref_idx) {
        if offset < range.len {
            
            return arena.ref_data[(range.start + offset) as usize].0;
        }
    }
    u32::MAX
}




fn host_add_ref<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, items_ptr: u32, count: u32) -> u32 {
    let memory = get_memory!(env).clone();
    let view = memory.view(&env);
    let slice_ptr = WasmPtr::<u32>::new(items_ptr);
    
    let mut items_buf = vec![0u32; count as usize];
    if slice_ptr.slice(&view, count).and_then(|s| s.read_slice(&mut items_buf)).is_err() {
        return u32::MAX;
    }

    let arena = get_arena!(env);
    let start = arena.ref_data.len() as u32;
    
    for id in items_buf {
        arena.ref_data.push(crate::point::gets::syntax::StrId(id));
    }
    
    
    
    let span = crate::point::gets::syntax::Range::new(0, 0); 
    let ref_id = arena.put_ref(start, count, span);
    
    
    use crate::point::gets::constants::TAG_REF;
    let val_id = arena.add_val(TAG_REF, ref_id.0 as u64, span);
    
    val_id.0
}


fn host_get_reserved_block_count<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>) -> u32 {
    let arena = get_arena!(env);
    arena.reserved_blocks.len() as u32
}

fn host_get_reserved_block_kind<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32) -> u32 {
    let arena = get_arena!(env);
    match arena.reserved_blocks.get(idx as usize) {
        Some(BlockContainer::Passport(_)) => BLOCK_KIND_PASSPORT,
        Some(BlockContainer::Export(_)) => BLOCK_KIND_EXPORT,
        Some(BlockContainer::Engine(_)) => BLOCK_KIND_ENGINE,
        Some(BlockContainer::Custom(_)) => BLOCK_KIND_UNKNOWN, 
        None => BLOCK_KIND_UNKNOWN,
    }
}



fn host_passport_get_name<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32) -> u32 {
    let arena = get_arena!(env);
    match arena.reserved_blocks.get(idx as usize) {
        Some(BlockContainer::Passport(p)) => p.name.0,
        _ => u32::MAX, 
    }
}

fn host_passport_get_author<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32) -> u32 {
    let arena = get_arena!(env);
    match arena.reserved_blocks.get(idx as usize) {
        Some(BlockContainer::Passport(p)) => p.author.0,
        _ => u32::MAX,
    }
}

fn host_passport_get_version<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32) -> u32 {
    let arena = get_arena!(env);
    match arena.reserved_blocks.get(idx as usize) {
        Some(BlockContainer::Passport(p)) => p.version_lidr.0,
        _ => u32::MAX,
    }
}

macro_rules! with_export_mut {
    ($arena:expr, $idx:expr, |$e:ident| $body:block) => {
        if let Some(BlockContainer::Export($e)) = $arena.reserved_blocks.get_mut($idx as usize) {
            $body
        } else {
            
            
        }
    };
}

macro_rules! with_export {
    ($arena:expr, $idx:expr, |$e:ident| $body:block) => {
        if let Some(BlockContainer::Export($e)) = $arena.reserved_blocks.get($idx as usize) {
            $body
        } else {
            u32::MAX
        }
    };
}

fn host_export_get_name<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32) -> u32 {
    let arena = get_arena!(env);
    with_export!(arena, idx, |e| { e.name.0 })
}

fn host_export_set_name<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32, val: u32) {
    let arena = get_arena!(env);
    with_export_mut!(arena, idx, |e| { e.name = StrId(val); });
}

fn host_export_get_format<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32) -> u32 {
    let arena = get_arena!(env);
    with_export!(arena, idx, |e| { e.format.0 })
}

fn host_export_set_format<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32, val: u32) {
    let arena = get_arena!(env);
    with_export_mut!(arena, idx, |e| { e.format = StrId(val); });
}

fn host_export_get_output<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32) -> u32 {
    let arena = get_arena!(env);
    with_export!(arena, idx, |e| { e.output.0 })
}

fn host_export_set_output<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32, val: u32) {
    let arena = get_arena!(env);
    with_export_mut!(arena, idx, |e| { e.output = StrId(val); });
}

fn host_export_get_source<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32) -> u32 {
    let arena = get_arena!(env);
    with_export!(arena, idx, |e| { e.source.0 })
}

fn host_export_set_source<'a, S: DataStorage<'a>>(env: FunctionEnvMut<LidrHostEnv>, idx: u32, val: u32) {
    let arena = get_arena!(env);
    with_export_mut!(arena, idx, |e| { e.source = StrId(val); });
}
