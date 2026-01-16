use crate::gnosis::prelude::*;
use crate::gnosis::cli::{ArgMatches, Command, Arg};
use crate::gnosis::sys::{fs, time::Instant};
use crate::gnosis::register::types::GnosisCommand;
use crate::register_cmd;

use rayon::prelude::*;
use crate::point::chunk::LidrSplitter;
use crate::gnosis::bump::Bump;
use crate::point::storage::BumpStorage;
use crate::point::gets::syntax::{LidrArena};
use crate::point::parser::FastParser;
use crate::point::manager::NoOpDriver;
use crate::gnosis::scan::service::AlgoImpl;
use crate::gnosis::hash::*;
#[derive(Default)]
pub struct RamTestCommand;

#[derive(Debug, Default)]
struct RamChunkStats {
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


impl GnosisCommand for RamTestCommand {
    fn name(&self) -> &'static str { "ramtest" }

    fn register(&self, cmd: Command) -> Command {
        cmd
            .about("Load file into RAM first, then benchmark pure parsing speed with thread-local bumps")
            .arg(Arg::new("file")
                .required(true)
                .help("Path to LIDR file"))
            .arg(Arg::new("chunk_size")
                .long("chunk")
                .default_value("4")
                .help("Chunk size in MB"))
    }

    fn execute(&self, args: &ArgMatches) -> Result<()> {

        let path_str = args.get_one::<String>("file").unwrap();
        let chunk_mb: usize = args.get_one::<String>("chunk_size").unwrap().parse().unwrap_or(4);
        let chunk_size = chunk_mb * 1024 * 1024;

        info!("📥 Loading file into RAM: {}", path_str);
        
        let load_start = Instant::now();
        let content_vec = fs::read(path_str).into_diagnostic()?;
        let total_len = content_vec.len();
        let content_slice: &'static [u8] = Box::leak(content_vec.into_boxed_slice());
        let load_time = load_start.elapsed();
        
        info!("✅ Loaded {} MB in {:.2}s. Preparing for parallel processing...", 
            total_len / 1024 / 1024, load_time.as_secs_f64());

        let bench_start = Instant::now();
        let splitter = LidrSplitter::new(content_slice, chunk_size);
        let chunks: Vec<_> = splitter.collect();
        let bump_cap_per_thread = (chunk_size * 4).max(16 * 1024 * 1024);

        let results: Vec<RamChunkStats> = chunks.into_par_iter()
            .map_init(
                || Bump::with_capacity(bump_cap_per_thread),
                |bump, chunk| {
                    bump.reset();
                    let storage = BumpStorage::new_in(&bump, chunk_size / 10);
                    
                    process_ram_chunk(
                        &content_slice[chunk.start .. (chunk.start + chunk.len)],
                        chunk.id,
                        &bump,
                        storage, 
                    )
                }
            )
            .collect();

        let bench_duration = bench_start.elapsed();
        
        let mut total_nodes = 0;
        let mut total_errors = 0;
        let mut final_hasher = DefaultHasher::default();
        
        for stat in results {
            total_nodes += stat.node_count;
            total_errors += stat.error_count;
            final_hasher.update(stat.root_hash.as_bytes());
        }
        
        let final_root = final_hasher.finalize_reset();
        let throughput_gbs = (total_len as f64 / (1024.0 * 1024.0 * 1024.0)) / bench_duration.as_secs_f64();

        println!("\n=== 🔥 RAM TEST RESULTS (Thread-Local Bumps) ===");
        println!("Speed       : \x1b[1;32m{:.2} GB/s\x1b[0m", throughput_gbs);
        println!("Total Time  : {:.4} s", bench_duration.as_secs_f64());
        println!("----------------------------");
        println!("Total Nodes : {}", total_nodes);
        println!("Total Errors: {}", total_errors);
        println!("Merkle Root : {}", final_root.to_hex());
        println!("Strategy    : Lock-Free Thread-Local Arenas");

        Ok(())
    }
}

fn process_ram_chunk<'bump>(
    slice: &'static [u8], 
    chunk_id: usize,
    bump: &'bump Bump,
    storage: BumpStorage<'bump> 
) -> RamChunkStats {
    let chunk_str = unsafe { std::str::from_utf8_unchecked(slice) };
    
    
    let mut arena = LidrArena::new(bump, storage, chunk_str.len());

    let algo = AlgoImpl::detect();
    let mut parser = FastParser::<_, _, _, false>::new(chunk_str, &mut arena, algo, NoOpDriver);
    
    if chunk_id == 0 {
        let _ = parser.parse_fragment();
    } else {
        let _ = parser.parse_chunk_body();
    }

    let mut chunk_hasher = DefaultHasher::default();
    chunk_hasher.update(&chunk_id.to_le_bytes());

    RamChunkStats {
        node_count: arena.def_keys.len(),
        error_count: arena.parser_errors.len(),
        root_hash: chunk_hasher.finalize_reset(),
        chunk_id,
        defs: arena.def_keys.len(),
        blocks: arena.block_ranges.len(),
        lists: arena.list_keys.len(),
        rels: arena.rel_lefts.len(),
        macros: arena.macro_names.len(),
    }
}

register_cmd!(RamTestCommand);
