use std::sync::Arc;
 
use deadpool::managed::{Manager, Pool, RecycleResult, Metrics};
use wasmer::{Store, Instance, Module, TypedFunction, Imports, Function, FunctionEnv, FunctionEnvMut, Memory, WasmPtr};
use miette::{Result, IntoDiagnostic, miette};


use crate::gnosis::wasm::types::{HostEnv, MemoryAccess, WasmEngine, WasmManager, WasmSlice, WasmWorker};
use crate::gnosis::telemetry::info;



impl WasmSlice {
    pub fn from_packed(packed: u64) -> Self {
        Self {
            ptr: (packed >> 32) as u32,
            len: (packed & 0xFFFFFFFF) as u32,
        }
    }

    pub fn to_packed(self) -> u64 {
        ((self.ptr as u64) << 32) | (self.len as u64)
    }
}

impl MemoryAccess for Memory {
    fn read_slice(&self, store: &impl wasmer::AsStoreRef, slice: WasmSlice) -> Result<Vec<u8>> {
        let view = self.view(store);
        let ptr: WasmPtr<u8> = WasmPtr::new(slice.ptr);
        
        ptr.slice(&view, slice.len)
           .map_err(|_| miette!("WASM Memory Access Violation (Read)"))?
           .read_to_vec()
           .map_err(|_| miette!("Failed to read WASM buffer"))
    }

    fn write_slice(&self, store: &mut impl wasmer::AsStoreMut, ptr: u32, data: &[u8]) -> Result<()> {
        let view = self.view(store);
        let wasm_ptr: WasmPtr<u8> = WasmPtr::new(ptr);
        
        wasm_ptr.slice(&view, data.len() as u32)
            .map_err(|_| miette!("WASM Memory Access Violation (Write)"))?
            .write_slice(data)
            .map_err(|_| miette!("Failed to write to WASM buffer"))
    }
}



impl WasmWorker {
    pub fn new(wasm_bytes: &[u8]) -> Result<Self> {
        let mut store = Store::default();
        let module = Module::new(&store, wasm_bytes).into_diagnostic()?;
        
        
        let env = FunctionEnv::new(&mut store, HostEnv);
        let mut imports = Imports::new();
        
        imports.define(
            "env",
            "host_log",
            Function::new_typed_with_env(&mut store, &env, Self::host_log)
        );

        let instance = Instance::new(&mut store, &module, &imports).into_diagnostic()?;

        Ok(Self { store, instance })
    }

    pub fn call(&mut self, func_name: &str, input: &[u8]) -> Result<Vec<u8>> {
        
        let memory = self.instance.exports.get_memory("memory").into_diagnostic()?;
        let alloc_fn: TypedFunction<u32, u32> = self.instance.exports.get_typed_function(&mut self.store, "alloc").into_diagnostic()?;
        let dealloc_fn: TypedFunction<(u32, u32), ()> = self.instance.exports.get_typed_function(&mut self.store, "dealloc").into_diagnostic()?;
        
        
        let process_fn: TypedFunction<(u32, u32), u64> = self.instance.exports.get_typed_function(&mut self.store, func_name).into_diagnostic()?;

        
        let input_ptr = alloc_fn.call(&mut self.store, input.len() as u32).into_diagnostic()?;
        memory.write_slice(&mut self.store, input_ptr, input)?;

        
        let result_packed = process_fn.call(&mut self.store, input_ptr, input.len() as u32).into_diagnostic()?;
        
        
        dealloc_fn.call(&mut self.store, input_ptr, input.len() as u32).into_diagnostic()?;

        
        let result_slice = WasmSlice::from_packed(result_packed);
        let output_bytes = memory.read_slice(&self.store, result_slice)?;

        
        dealloc_fn.call(&mut self.store, result_slice.ptr, result_slice.len).into_diagnostic()?;

        Ok(output_bytes)
    }

    fn host_log(_env: FunctionEnvMut<HostEnv>, ptr: u32, len: u32) {
        info!("WASM sent log (ptr: {}, len: {})", ptr, len);
    }
}


impl Manager for WasmManager {
    type Type = WasmWorker;
    type Error = miette::Report;

    async fn create(&self) -> std::result::Result<Self::Type, Self::Error> {
        WasmWorker::new(&self.wasm_bytes).map_err(|e| e.into())
    }

    async fn recycle(&self, _conn: &mut Self::Type, _metrics: &Metrics) -> RecycleResult<Self::Error> {
        Ok(())
    }
}




impl WasmEngine {
    pub fn load(path: &std::path::Path) -> Result<Self> {
        let bytes = std::fs::read(path).into_diagnostic()?;
        
        
        let manager = WasmManager { 
            wasm_bytes: bytes,
        };
        
        let pool = Pool::builder(manager)
            .max_size(10)
            .build()
            .map_err(|e| miette!("Failed to create WASM pool: {}", e))?;

        Ok(Self { pool: Arc::new(pool) })
    }

    pub fn call_json_transform(&self, func: &str, data: &str) -> Result<String> {
        let bytes = data.as_bytes().to_vec();
        
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .into_diagnostic()?;
        let result_bytes = rt.block_on(self.call_async(func, bytes))?;
        
        String::from_utf8(result_bytes).into_diagnostic()
    }

    pub async fn call_async(&self, func: &str, data: Vec<u8>) -> Result<Vec<u8>> {
        let func_name = func.to_string();
        
        
        let mut worker = self.pool.get().await.map_err(|e| miette!("Pool exhausted: {}", e))?;

        let result = tokio::task::spawn_blocking(move || {
            worker.call(&func_name, &data)
        }).await.into_diagnostic()??;

        Ok(result)
    }
}
