use lidr::gnosis::prelude::*;
use lidr::gnosis::sys::{fs, path::Path, time::{Instant, Duration}};
use lidr::gnosis::gets::DataStorage;
use lidr::gnosis::bump::Bump;
use lidr::point::storage::RamStorage;
use lidr::point::gets::syntax::{LidrArena, ValId, StmtId, StrId};
use lidr::point::gets::constants::*;
use lidr::point::gets::reserved::BlockContainer;
use lidr::point::parser::FastParser;
use lidr::point::manager::{NoOpDriver, PluginManager};
use lidr::gnosis::scan::service::AlgoImpl;
use lidr::gnosis::wasm::types::ResourceQuota;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;



#[derive(Debug, Clone)]
struct DaemonSettings {
    listen_addr: String,
    worker_threads: usize,
    quota: ResourceQuota,
    plugins_to_load: Vec<String>,
}

impl Default for DaemonSettings {
    fn default() -> Self {
        Self {
            listen_addr: "127.0.0.1:9901".to_string(),
            worker_threads: 4,
            quota: ResourceQuota::default(),
            plugins_to_load: Vec::new(),
        }
    }
}



#[tokio::main]
async fn main() -> Result<()> {
    
    lidr::gnosis::telemetry::service::Telemetry::init();
    info!("🔥 LIDR Daemon (lidrd) initializing...");

    
    let config_path = Path::new("lidrd.lidr");
    if !config_path.exists() {
        error!("❌ Config not found: {:?}", config_path);
        return Ok(());
    }

    
    
    let settings = load_daemon_config(config_path)?;
    info!("✅ Configuration loaded: {:?}", settings);

    
    let quota = settings.quota.clone();
    
    
    
    
    
    
    
    
    info!("🔌 Pre-loading plugins list: {:?}", settings.plugins_to_load);
    

    
    let addr = settings.listen_addr.clone();
    let listener = TcpListener::bind(&addr).await.into_diagnostic()?;
    info!("🚀 Daemon listening on {}", addr);

    
    
    let addr_clone = addr.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(2)).await;
        info!("🤖 [Client] Connecting to daemon...");
        match tokio::net::TcpStream::connect(&addr_clone).await {
            Ok(mut stream) => {
                let payload = "inputs/test.lidr"; 
                info!("🤖 [Client] Sending command: PROCESS {}", payload);
                stream.write_all(payload.as_bytes()).await.unwrap();
                
                let mut buf = [0; 1024];
                let n = stream.read(&mut buf).await.unwrap();
                info!("🤖 [Client] Response: {}", String::from_utf8_lossy(&buf[..n]));
            },
            Err(e) => error!("🤖 [Client] Failed: {}", e),
        }
    });

    
    loop {
        let (mut socket, _) = listener.accept().await.into_diagnostic()?;
        let settings_ref = settings.clone();
        
        tokio::spawn(async move {
            let mut buf = [0; 1024];
            match socket.read(&mut buf).await {
                Ok(n) if n > 0 => {
                    let path_str = String::from_utf8_lossy(&buf[..n]).trim().to_string();
                    info!("📥 Received request to process: {}", path_str);

                    
                    match process_file(&path_str, &settings_ref) {
                        Ok(stats) => {
                            let resp = format!("OK: {}", stats);
                            socket.write_all(resp.as_bytes()).await.ok();
                        }
                        Err(e) => {
                            let err = format!("ERR: {}", e);
                            error!("Processing failed: {}", e);
                            socket.write_all(err.as_bytes()).await.ok();
                        }
                    }
                }
                _ => {}
            }
        });
    }
}



fn load_daemon_config(path: &Path) -> Result<DaemonSettings> {
    
    let content_vec = fs::read(path).into_diagnostic()?;
    let content = std::str::from_utf8(&content_vec).into_diagnostic()?;
    
    let bump = Bump::with_capacity(4096);
    let storage = RamStorage::new(content.len());
    let mut arena = LidrArena::new(&bump, storage, content.len());
    
    
    let algo = AlgoImpl::detect();
    let mut parser = FastParser::<_, _, _, false>::new(content, &mut arena, algo, NoOpDriver);
    parser.parse_fragment()?;

    
    let mut settings = DaemonSettings::default();

    
    if let Some(BlockContainer::Engine(data)) = arena.reserved_blocks.iter().find(|b| matches!(b, BlockContainer::Engine(_))) {
        
        
        
        extract_performance(&arena, data.performance, &mut settings);

        
        extract_listen(&arena, data.listen, &mut settings);

        
        extract_plugins(&arena, data.plugins, &mut settings);
    } else {
        warn!("⚠️ No 'engine^' block found in config. Using defaults.");
    }

    Ok(settings)
}



fn extract_performance<'a>(arena: &LidrArena<'_, 'a, RamStorage<'a>>, val_id: ValId, settings: &mut DaemonSettings) {
    if let Some(block_range) = get_block_range_safe(arena, val_id) {
        for i in 0..block_range.len {
            let stmt = arena.block_data[(block_range.start + i) as usize];
            if let Some((key, body)) = get_def_kv(arena, stmt) {
                if key == KEY_WORKER_THREADS {
                    if let Some(val) = get_int_val(arena, body) {
                        settings.worker_threads = val as usize;
                    }
                }
                else if key == KEY_PLUGIN_QUOTA {
                    
                    extract_quota(arena, body, &mut settings.quota);
                }
            }
        }
    }
}

fn extract_quota<'a>(arena: &LidrArena<'_, 'a, RamStorage<'a>>, val_id: ValId, quota: &mut ResourceQuota) {
    if let Some(block_range) = get_block_range_safe(arena, val_id) {
        for i in 0..block_range.len {
            let stmt = arena.block_data[(block_range.start + i) as usize];
            if let Some((key, body)) = get_def_kv(arena, stmt) {
                if key == KEY_MAX_NODES {
                    if let Some(v) = get_int_val(arena, body) { quota.max_nodes = v as u64; }
                } else if key == KEY_MAX_ALLOC {
                    
                    
                    
                    
                    if let Some(v) = get_int_val(arena, body) { quota.max_alloc_bytes = v as u64; }
                }
            }
        }
    }
}

fn extract_listen<'a>(arena: &LidrArena<'_, 'a, RamStorage<'a>>, val_id: ValId, settings: &mut DaemonSettings) {
    
    if let Some(block_range) = get_block_range_safe(arena, val_id) {
        let mut proto = "tcp";
        let mut addr = "127.0.0.1:9901";
        let mut path_sock = "";

        for i in 0..block_range.len {
            let stmt = arena.block_data[(block_range.start + i) as usize];
            if let Some((key, body)) = get_def_kv(arena, stmt) {
                if key == b"protocol" {
                    if let Some(s) = get_str_val(arena, body) { proto = s; }
                } else if key == b"address" {
                    if let Some(s) = get_str_val(arena, body) { addr = s; }
                } else if key == b"path" {
                    if let Some(s) = get_str_val(arena, body) { path_sock = s; } 
                }
            }
        }

        if proto == "unix" && !path_sock.is_empty() {
            
            warn!("Unix socket requested ({}), but using TCP fallback for demo", path_sock);
        }
        settings.listen_addr = addr.to_string();
    }
}

fn extract_plugins<'a>(arena: &LidrArena<'_, 'a, RamStorage<'a>>, val_id: ValId, settings: &mut DaemonSettings) {
    if let Some(block_range) = get_block_range_safe(arena, val_id) {
        for i in 0..block_range.len {
            let stmt = arena.block_data[(block_range.start + i) as usize];
            if let Some((_, body)) = get_def_kv(arena, stmt) {
                
                if let Some(plugin_range) = get_block_range_safe(arena, body) {
                    for k in 0..plugin_range.len {
                        let p_stmt = arena.block_data[(plugin_range.start + k) as usize];
                        if let Some((p_key, p_body)) = get_def_kv(arena, p_stmt) {
                            if p_key == KEY_SRC {
                                
                                if let Some(path) = get_path_val(arena, p_body) {
                                    settings.plugins_to_load.push(path.to_string());
                                } else if let Some(s) = get_str_val(arena, p_body) {
                                    settings.plugins_to_load.push(s.to_string());
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}



fn get_block_range_safe<'a>(arena: &LidrArena<'_, 'a, RamStorage<'a>>, val_id: ValId) -> Option<lidr::point::gets::syntax::Range> {
    let idx = val_id.0 as usize;
    if arena.val_tags[idx] == TAG_BLOCK {
        let b_idx = arena.val_data[idx] as usize;
        return Some(arena.block_ranges[b_idx]);
    }
    None
}

fn get_def_kv<'a, 'b>(arena: &'b LidrArena<'_, 'a, RamStorage<'a>>, stmt: StmtId) -> Option<(&'a [u8], ValId)> {
    let (kind, idx) = arena.get_stmt_info(stmt);
    if kind == STMT_DEF {
        let key_id = arena.def_keys[idx as usize];
        let body = arena.def_bodies[idx as usize];
        let key_bytes = arena.storage.get_bytes(key_id)?;
        return Some((key_bytes, body));
    }
    None
}

fn get_int_val<'a>(arena: &LidrArena<'_, 'a, RamStorage<'a>>, val_id: ValId) -> Option<i64> {
    let idx = val_id.0 as usize;
    let tag = arena.val_tags[idx];
    let data = arena.val_data[idx];
    match tag {
        TAG_I64 | TAG_U64 | TAG_I32 | TAG_U32 | TAG_U8 => Some(data as i64), 
        _ => None
    }
}

fn get_str_val<'a, 'b>(arena: &'b LidrArena<'_, 'a, RamStorage<'a>>, val_id: ValId) -> Option<&'a str> {
    let idx = val_id.0 as usize;
    if arena.val_tags[idx] == TAG_STR {
        let s_idx = arena.val_data[idx] as u32;
        let bytes = arena.storage.get_bytes(StrId(s_idx))?;
        return std::str::from_utf8(bytes).ok();
    }
    None
}

fn get_path_val<'a, 'b>(arena: &'b LidrArena<'_, 'a, RamStorage<'a>>, val_id: ValId) -> Option<String> {
    let idx = val_id.0 as usize;
    if arena.val_tags[idx] == TAG_PATH {
        
        
        let p_idx = arena.val_data[idx] as u32;
        return arena.storage.get_path(lidr::point::gets::syntax::PathId(p_idx)).map(|p| p.to_string());
    }
    None
}



fn process_file(path_str: &str, settings: &DaemonSettings) -> Result<String> {
    let path = Path::new(path_str);
    if !path.exists() {
        return Ok("File not found".to_string());
    }

    let start = Instant::now();
    
    
    let content_vec = fs::read(path).into_diagnostic()?;
    
    let content: &'static str = Box::leak(String::from_utf8(content_vec).unwrap().into_boxed_str());
    
    let bump = Bump::with_capacity(1024 * 1024);
    let storage = RamStorage::new(content.len());
    let mut arena = LidrArena::new(&bump, storage, content.len());

    
    let algo = AlgoImpl::detect();
    let mut parser = FastParser::<_, _, _, false>::new(content, &mut arena, algo, NoOpDriver);
    parser.parse_fragment()?;

    
    let mut pm = PluginManager::new();
    pm.set_quota(settings.quota.clone());
    
    
    
    pm.run_pipeline(&mut arena)?;

    
    let defs = arena.def_keys.len();
    let duration = start.elapsed();
    
    Ok(format!("Parsed {} defs in {:.2?}", defs, duration))
}
