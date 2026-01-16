use lidr::gnosis::register::types::CommandRegistry;
use rayon::prelude::*;

use lidr::gnosis::cli::{Parser, Subcommand, Args, CommandFactory, FromArgMatches};

use lidr::gnosis::hash::HashDigest;
use lidr::gnosis::prelude::*;
use lidr::gnosis::cache::{get_actual_cache_line, simd_parser_threshold};
use lidr::gnosis::scan::service::AlgoImpl;
use lidr::gnosis::sys::{fs, path::Path, time::Instant, floating_duration::TimeAsFloat};
use lidr::gnosis::bump::Bump;
use lidr::gnosis::errors::Result;
use lidr::gnosis::hash::traits::HashEngine;

use lidr::point::chunk::{ChunkRange, LidrSplitter};
use lidr::point::gets::reserved::{BlockContainer, ResolveContext};
use lidr::point::ledger::LedgerBuilder;
use lidr::point::manager::{NoOpDriver, PluginManager};
use lidr::point::parser::FastParser;

use lidr::point::gets::syntax::*;
use lidr::point::gets::constants::*;

use lidr::point::check::types::Checker;
use lidr::point::storage::RamStorage; 
use lidr::point::storage::{MmapLoader, MmapStorage};

#[cfg(not(target_env = "msvc"))]
use tikv_jemallocator::Jemalloc;

#[cfg(not(target_env = "msvc"))]
#[global_allocator]
static GLOBAL: Jemalloc = Jemalloc;

#[derive(Parser, Debug)]
#[command(author, version, about = "LIDR Core Engine CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>, 
}

#[derive(Subcommand, Debug)]
enum Commands {
    
    Parse(ParseArgs),
}

#[derive(Args, Debug)]
struct ParseArgs {
    
    #[arg(value_name = "FILE")]
    file: PathBuf,

    
    #[arg(long)]
    stream: bool,
}

#[derive(Debug, Default)]
struct ChunkStats {
    node_count: usize,
    error_count: usize,
    root_hash: HashDigest,
    chunk_id: usize,

    defs: usize,
    blocks: usize,
    lists: usize,
    rels: usize,
    macros: usize,
}



fn main() -> Result<()> {
    
    
    
    let registry = CommandRegistry::new();

    #[cfg(not(target_env = "msvc"))]
    {
        let _ = tikv_jemalloc_ctl::background_thread::write(true);
        
    }

    
    let mut cmd = Cli::command();
    cmd = registry.build_cli(cmd); 

    
    let matches = cmd.get_matches();

    
    
    
    match Cli::from_arg_matches(&matches) {
        Ok(cli) => {
            match cli.command {
                Some(Commands::Parse(args)) => {
                    if args.stream {
                        info!("🚀 Starting parser in STREAMING mode...");
                        run_parser_internal::<true>(&args.file)?
                    } else {
                        info!("🚀 Starting parser in BATCH mode...");
                        run_parser_internal::<false>(&args.file)?
                    }
                },
                None => {
                    
                    
                    registry.dispatch(&matches)?;
                }
            }
        },
        Err(_) => {
            
            
            
            registry.dispatch(&matches)?;
        }
    }
    
    Ok(())
}

fn run_parser_internal<const STREAM: bool>(file_path: &Path) -> Result<()> {
    
    if STREAM {
        return run_stream_mode(file_path);
    }

    println!("{}", STREAM);
    let start_total = Instant::now();

    if !file_path.exists() { return Err(miette!("❌ File not found at: {:?}", file_path)); }
    
    
    let content_bytes_vec = fs::read(file_path).into_diagnostic()?;
    let content_bytes: &'static [u8] = Box::leak(content_bytes_vec.into_boxed_slice());
    let content = unsafe { std::str::from_utf8_unchecked(&content_bytes) };
    let content_len = content.len();

    let bump_start = Instant::now();
    let bump = Bump::with_capacity(content_len * 4);
    let bump_duration = bump_start.elapsed();

    let storage_start = Instant::now();
    let storage = RamStorage::new(content_len); 
    let storage_duration = storage_start.elapsed();

    
    let arena_start = Instant::now();
    let mut arena = LidrArena::new(&bump, storage, content_len);
    let arena_duration = arena_start.elapsed();

    

    println!("🔥 Starting hot benchmark...");

    let parse_start = Instant::now();
    arena.clear();
    
    let algo = AlgoImpl::detect(); 
    
    let mut parser = FastParser::<_, _, _, STREAM>::new(content, &mut arena, algo, NoOpDriver);
    
    let parse_result = parser.parse_fragment();
    let root_hash = parser.hasher_stack[0].clone().finalize_reset();
    let parse_duration = parse_start.elapsed();

    
    if let Err(e) = parse_result {
        println!("\n💥 FATAL PARSER ERROR: {}", e);
        let display_limit = 20;
        
        let mut graph_errors = Vec::new();
        
        
        graph_errors.extend(&arena.parser_errors);
        graph_errors.extend(&arena.hasher_errors);
        graph_errors.extend(&arena.check_errors);

        if !graph_errors.is_empty() {
            println!("🔍 DETAILED REPORT:");
            for (i, &err_id) in graph_errors.iter().enumerate().take(20) {
                if let Some(err) = arena.get_error(err_id) {
                    let info = Checker::describe_error(&arena, err_id);
                    let (start, len) = err.span;
                    
                    let snippet = if len > 0 && start as usize + len as usize <= content.len() {
                        let s = start as usize;
                        let e = s + len as usize;
                        format!(" --> \"{}\"", &content[s..e].replace('\n', "\\n"))
                    } else {
                        String::new()
                    };

                    println!("  {}. 🛑 [{}] {}: {}{}", i + 1, info.code, info.title, info.message, snippet);
                } 
            }
        } else {
            println!("  (No detailed errors in Arena)");
        }
        
        return Err(e);
    }

    let ledger_start = Instant::now();
    let ledger_cap = arena.def_keys.len().max(1024) * 256;
    let mut ledger = GlobalLedger::new(&bump, ledger_cap);
    let linker_errors = LedgerBuilder::build_dependency_graph::<_, STREAM>(&arena, &mut ledger);
    let ledger_duration = ledger_start.elapsed();

    let check_start = Instant::now();
    let graph_errors = lidr::point::check::types::CheckerGlobal::validate(&ledger);
    let check_duration = check_start.elapsed();

    let plugin_load_start = Instant::now();
    let mut pm = PluginManager::new();
    
    let plugins = vec!["./plugins/macro_solver/target/wasm32-unknown-unknown/release/lidr_macro_solver.wasm"];
    if let Err(e) = pm.load_plugins(&plugins) {
        println!("⚠️ Failed to load plugins (skipping): {}", e);
    }

    let plugin_load_duration = plugin_load_start.elapsed();

    let plugins_start = Instant::now();
    
    if let Err(e) = pm.run_pipeline(&mut arena) {
        println!("⚠️ Plugin pipeline error: {}", e);
    }
    let plugins_duration = plugins_start.elapsed();

    let total_duration = start_total.elapsed();

    let cache_threshold = simd_parser_threshold() / 1024;
    let cache_line_size = get_actual_cache_line();

    let (pass_hash, pass_version) = if let Some(BlockContainer::Passport(p)) = arena.reserved_blocks.first() {
        let hash_str = arena.resolve_hash(p.body_hash).map(|h| h.to_hex()).unwrap_or("NONE".into());
        let ver_str = arena.resolve_ver(p.version_lidr).map(|v| v.to_string()).unwrap_or("v0.0.0".into());
        (hash_str, ver_str)
    } else {
        ("MISSING".to_string(), "UNKNOWN".to_string())
    };

    println!("\n=== 📊 LIDR ARENA STATISTICS ===");
    println!("Definitions : {}", arena.def_keys.len());
    println!("Values      : {}", arena.val_tags.len());
    println!("Lists       : {}", arena.list_keys.len());
    println!("Relations   : {}", arena.rel_lefts.len());
    println!("Macros      : {}", arena.macro_names.len());
    println!("Reserved   : {}", arena.reserved_blocks.len());
    println!("Pool Bytes  : {}", arena.storage.bytes.len()); 
    println!("--------------------------------");
    println!("Passport Ver: \x1b[36m{}\x1b[0m", pass_version);
    println!("Passport Sig: \x1b[33m{}\x1b[0m", pass_hash);
    println!("Merkle Root : {}", root_hash.to_hex()); 
    println!("================================\n");


    
    

    
    println!("\n=== 🔍 DIAGNOSTICS REPORT ===");

    struct PrintableError {
        span: Range,
        code: String,
        title: String,
        message: String,
        is_global: bool,
    }

    let mut report_list: Vec<PrintableError> = Vec::new();

    
    
    let local_iter = arena.parser_errors.iter()
        .chain(&arena.hasher_errors)
        .chain(&arena.check_errors);

    for &err_id in local_iter {
        
        if let Some(err) = arena.get_error(err_id) {
            let info = Checker::describe_error(&arena, err_id);
            
            let range = Range::new(err.span.0, err.span.1);
            
            report_list.push(PrintableError {
                span: range,
                code: info.code.to_string(),
                title: info.title.to_string(),
                message: info.message,
                is_global: false,
            });
        }
    }

    
    
    let global_iter = linker_errors.iter().chain(graph_errors.iter());

    for g_err in global_iter {
        
        
        if g_err.node.idx() < ledger.node_locs.len() {
            let loc_packed = ledger.node_locs[g_err.node.idx()];
            let (chunk, local_id) = GlobalLedger::unpack_loc(loc_packed);

            
            
            if chunk.0 == 0 {
                let def_idx = local_id.0 as usize;
                
                
                let span = if def_idx < arena.def_spans.len() {
                    arena.def_spans[def_idx]
                } else {
                    Range::new(0, 0) 
                };

                
                let (code, title, msg) = match g_err.code {
                    ERR_CHECKER_BROKEN_LINK => ("LINK_BROKEN", "Broken Reference", "Target definition not found."),
                    ERR_CHECKER_CYCLE_ADDICTION => ("CIRCULAR_DEP", "Cycle Detected", "A dependency cycle exists here."),
                    WARN_CHECKER_DUPLICATED_VAR => ("DUPLICATE", "Duplicate Key", "This key is defined multiple times."),
                    ERR_CHECKER_SELF_RELATION => ("SELF_REL", "Self Reference", "Entity refers to itself illegally."),
                    ERR_CHECKER_EXPORT_COLLISION => ("EXP_COLLISION", "Export Conflict", "Multiple exports with same name."),
                    ERR_CHECKER_MAX_DEPTH => ("MAX_DEPTH", "Too Deep", "Nesting limit exceeded."),
                    _ => ("GLOBAL_ERR", "Integrity Error", "Graph structural violation."),
                };

                report_list.push(PrintableError {
                    span,
                    code: code.to_string(),
                    title: title.to_string(),
                    message: msg.to_string(),
                    is_global: true,
                });
            }
        }
    }

    
    report_list.sort_by_key(|e| e.span.start);

    if report_list.is_empty() {
        println!("✅ No errors found. Clean build.");
    } else {
        let source_map = lidr::gnosis::source_map::SourceMap::new(content);

        let total_errors = report_list.len();
        for (i, err) in report_list.iter().enumerate().take(20) { 
            
            let start = err.span.start as usize;
            let len = err.span.len as usize;
            let end = start + len;
            let (line, col) = source_map.lookup(err.span.start);
            let snippet = if len > 0 && end <= content.len() {
                let safe_len = len.min(50);
                let safe_end = start + safe_len;
                let text = &content[start..safe_end].replace('\n', "\\n");
                let ellipsis = if len > 50 { "..." } else { "" };
                format!(" --> \x1b[3msrc: \"{}{}\"\x1b[0m", text, ellipsis)
            } else {
                String::new()
            };
            let prefix = if err.is_global { 
                "\x1b[35m[GLOB]\x1b[0m"
            } else { 
                "\x1b[31m[LOCL]\x1b[0m"
            };
            println!(
                "{:3}. {} \x1b[1m[{}]\x1b[0m {}:{}:{} - {}{}",
                i + 1,
                prefix,
                err.code,
                file_path.display(), line, col,
                err.message,
                snippet
            );
        }
        
        println!("\nTotal Issues: {}", total_errors);
        if total_errors > 20 {
            println!("(Showing first 20 errors)");
        }
    }

    lidr::gnosis::telemetry::info!("✅ Success!");
    println!("⏱️  Bump dump (µs: {:?})", bump_duration.as_fractional_micros());
    println!("⏱️  Storage (µs: {:?})", storage_duration.as_fractional_micros());
    println!("⏱️  Arena (µs: {:?})", arena_duration.as_fractional_micros());
    println!("⏱️  Parser (µs: {:?})", parse_duration.as_fractional_micros());
    println!("⏱️  GlobalLedger (µs: {:?})", ledger_duration.as_fractional_micros());
    println!("⏱️  Check(Global) (µs: {:?})", check_duration.as_fractional_micros());
    println!("⏱️  Plugins (µs: {:?})", plugins_duration.as_fractional_micros());
    println!("⏱️  Total (µs: {:?})", total_duration.as_fractional_micros());
    println!("⏱️  Plugin Load (µs: {:?})", plugin_load_duration.as_fractional_micros());
    println!("!  File Size   : {}kb", content.len() / 1024);
    println!("!  Total Cache l3: {:?}kb", cache_threshold);
    println!("!  Total Cache line: {:?}b", cache_line_size);
    Ok(())
}

fn run_stream_mode(file_path: &Path) -> Result<()> {
    println!("\n🚀 \x1b[1;32mLIDR NVMe Stream Mode Activated\x1b[0m");
    println!("🔥 Optimizations: Mmap + HugePages + Rayon (12 cores) + MADV_DONTNEED");

    let start_total = Instant::now();

    
    
    let loader = MmapLoader::load_aggressive(file_path)?;
    let total_len = loader.len();
    let data_ptr = loader.get_slice().as_ptr() as usize; 

    println!("📂 Map size: {} MB", total_len / 1024 / 1024);

    
    let chunk_size = 4 * 1024 * 1024; 
    let splitter = LidrSplitter::new(loader.get_slice(), chunk_size);

    

    let results: Vec<ChunkStats> = splitter.par_bridge()
        .map(|chunk| process_chunk(data_ptr, total_len, chunk))
        .collect();

    
    let mut total = ChunkStats::default();
    let mut merkle_leaves = Vec::with_capacity(results.len());
    
    
    let mut sorted_stats = results;
    sorted_stats.sort_unstable_by_key(|s| s.chunk_id);

    for stat in sorted_stats {
        total.node_count += stat.node_count;
        total.error_count += stat.error_count;
        
        total.defs += stat.defs;
        total.blocks += stat.blocks;
        total.lists += stat.lists;
        total.rels += stat.rels;
        total.macros += stat.macros;
        
        merkle_leaves.push(stat.root_hash);
    }

    
    
    let mut final_hasher = lidr::gnosis::hash::DefaultHasher::default();
    for h in &merkle_leaves {
        use lidr::gnosis::hash::HashEngine;
        final_hasher.update(h.as_bytes());
    }
    let final_root = final_hasher.finalize_reset();

    let duration = start_total.elapsed();
    let throughput = (total_len as f64 / 1024.0 / 1024.0) / duration.as_secs_f64();

    println!("\n=== 🏁 STREAM RESULT ===");
    println!("Speed       : {:.2} MB/s", throughput);
    println!("Total Time  : {:.4} s", duration.as_fractional_micros() as f64 / 1_000_000.0);
    println!("----------------------------");
    println!("Total Elements : \x1b[1;36m{}\x1b[0m", total.node_count);
    println!("  ├─ Definitions: {}", total.defs);
    println!("  ├─ Blocks     : {}", total.blocks);
    println!("  ├─ Lists      : {}", total.lists);
    println!("  ├─ Relations  : {}", total.rels);
    println!("  └─ Macros     : {}", total.macros);
    println!("----------------------------");
    println!("Total Errors   : \x1b[1;31m{}\x1b[0m", total.error_count);
    println!("Merkle Root    : {}", final_root.to_hex());
    println!("RAM Usage      : Controlled");

    Ok(())
}


fn process_chunk(base_ptr: usize, total_len: usize, chunk: ChunkRange) -> ChunkStats {
    
    let slice = unsafe {
        std::slice::from_raw_parts((base_ptr + chunk.start) as *const u8, chunk.len)
    };
    let chunk_str = unsafe { std::str::from_utf8_unchecked(slice) };

    
    unsafe {
        let ptr = slice.as_ptr() as *mut libc::c_void;
        libc::madvise(ptr, chunk.len, libc::MADV_WILLNEED);
    }

    
    let bump = Bump::with_capacity(chunk.len); 
    let storage = MmapStorage::new_prealloc(chunk.len); 
    let mut arena = LidrArena::new(&bump, storage, chunk.len);

    
    let algo = AlgoImpl::detect();
    let mut parser = FastParser::<_, _, _, false>::new(chunk_str, &mut arena, algo, NoOpDriver);
    
    
    
    if chunk.id == 0 {
        let _ = parser.parse_fragment(); 
    } else {
        let _ = parser.parse_chunk_body(); 
    }

    
    let mut chunk_hasher = lidr::gnosis::hash::DefaultHasher::default();
    use lidr::gnosis::hash::HashEngine;
    chunk_hasher.update(&chunk.id.to_le_bytes()); 

    for &h_id in &arena.def_hashes {
        if let Some(h) = arena.get_hash(h_id) {
            chunk_hasher.update(h.as_bytes());
        }
    }
    
    let stats = ChunkStats {
        node_count: arena.def_keys.len(),
        error_count: arena.parser_errors.len() + arena.check_errors.len(),
        root_hash: chunk_hasher.finalize_reset(),
        chunk_id: chunk.id,
        
        
        defs: arena.def_keys.len(),
        blocks: arena.block_ranges.len(),
        lists: arena.list_keys.len(),
        rels: arena.rel_lefts.len(),
        macros: arena.macro_names.len(),
    };

    
    unsafe {
        let ptr = slice.as_ptr() as *mut libc::c_void;
        libc::madvise(ptr, chunk.len, libc::MADV_DONTNEED);
    }

    stats
}
