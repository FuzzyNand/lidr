# LIDR (Link Integration Data Reference)

**LIDR** is a deterministic, hardware-adaptive protocol for data description. It is engineered to replace the chaos of YAML, TOML, and `.env` with mathematical certainty and extreme performance.

We don't just parse text; we validate reality.

---

## Why LIDR?

*   **Zero-Copy & SIMD:** The core engine (Rust) automatically selects AVX-512, AVX2, or NEON instructions at runtime.
*   **Daemon-First:** `lidrd` handles state, plugins, and caching. The CLI is just a thin client.
*   **WASM Plugins:** Extend the language safely. Write plugins in Rust, compile to WASM, run anywhere.
*   **Merkle Integrity:** Every block, list, and definition has a cryptographic hash. Modification requires re-hashing.

---

## Tooling & Ecosystem

LIDR comes with a complete suite of tools to manage the lifecycle of your configuration.

### 1. Bootstrap (`init`)
Don't write boilerplate. Generate a production-ready structure with passports, exports, and macros instantly.

```bash
# Interactive setup via TUI
./target/release/lidr init --output my_config.lidr

# Or use a custom template
./target/release/lidr init -t templates/microservice.lidr
```

### 2. High-Performance Parsing (`parse`)
Run the parser in batch or stream mode. Stream mode uses `mmap` and `madvise` to handle files larger than RAM.

```bash
# Standard check
./target/release/lidr parse inputs/test.lidr

# NVMe Stream Mode (for multi-gigabyte files)
./target/release/lidr parse inputs/huge.lidr --stream
```

### 3. Stress Testing (`ramtest` & `gen.py`)
We don't trust synthetic benchmarks. We provide the tools to break the parser yourself.

**Step 1: Generate a "God Mode" file**
Use the included Python script to generate a 50M+ block file (several GBs).
```bash
python3 autotest/gen.py
# Output: 50m/50m.lidr (~6-7 GB)
```

**Step 2: Benchmark RAM throughput**
Load the file into memory and measure raw parsing speed across all cores.
```bash
./target/release/lidr ramtest 50m/50m.lidr --chunk 8
```
*Current benchmark target: >1.2 GB/s on consumer hardware.*

---

## Syntax Highlights

LIDR puts types and safety first.

```lidr
LIDR ~c6fb... v1.0.0;

passport^
    name < "System Core";
    bodyHash = ~a1b2...; # Integrity Check
;

# Explicit Types & Zero-Cost Abstractions
database^
    host < "127.0.0.1";
    port: u16 < 5432;
    
    # Secure Primitives (redacted in logs)
    password < s"super_secret"; 
    
    # Path validation built-in
    log_dir < p"/var/log/app"; 
    
    # Binary literals
    mask < 0b1010_1100;
;

# Macros for DRY configuration
@connect(user, ip)
    conn_str < "postgres://" + user + "@" + ip;
;

db_url < %connect(database::user, database::host);

ELIDR;
```

---

## Plugin System

LIDR supports logic injection via WebAssembly.
See `plugins/macro_solver` for an example of how to implement custom macro logic that runs inside the `lidrd` sandbox.

```bash
# Build the macro solver plugin
cd plugins/macro_solver
cargo build --release --target wasm32-unknown-unknown
```

---

## Data Types & Syntax

#### Primitives

*   **String:** `my_string < "Hello, World!";`
*   **Integer:** `my_int = 123;` (defaults to `i64`). Explicit types are supported.
    *   `small: i8 < -10;`
    *   `big: u64 = 1_000_000;`
    *   `hex_val < 0xFF;`
    *   `bin_val < 0b101010;`
*   **Float:** `pi = 3.14159;` (defaults to `f64`).
    *   `precise: f32 < 1.23;`
*   **Boolean:** `is_enabled = true;`
*   **Version:** `protocol_version = v1.2.3;` (SemVer compatible).
*   **Hash:** `firmware_hash < ~a1b2c3d4e5f6...;`
*   **Path:** `log_file < p"/var/log/app.log";`
*   **Secret:** `api_key < s"my_super_secret_token";` (Protected from accidental exposure).
*   **Environment Variable:** `user < ${HOME};`

#### Structures

*   **Blocks:** Defined with `^` and terminated by `;`. They create nested scopes.
    ```lidr
    server^
        host < "localhost";
        port < 8080;
    ;
    ```
*   **Lists:** Defined with `?` or `*` and items are prefixed with `\` or `-`.
    ```lidr
    ports?
        \ 80
        \ 443;
    
    features* - "feature_a" - "feature_b";
    ```

#### Operators & Features

*   **Assignment:** `<` for variables, `=` for constants.
*   **Concatenation:** `+` for strings and lists.
*   **References:** `::` to access values in other blocks (e.g., `server::host`).
*   **Macros:** `@` to define, `%` to call. A powerful, non-Turing-complete system for DRY.
*   **Terminators:** `;` unambiguously ends a statement or a block. No more guesswork.

---

## Current Status & Roadmap

LIDR is in active, rapid development. The core is solid, and the ecosystem is being built out.

#### What's Working Now

*   **The Core Engine:** The high-performance, multi-threaded parser is fully functional and benchmarked.
*   **Development CLI:** `lidr parse` and `lidr ramtest` exist for raw performance analysis and basic validation. `lidr init` provides project bootstrapping.
*   **`lidrd` Daemon Prototype:** A working TCP server that can parse its own configuration and process file requests.
*   **Syntax Highlighting:** A `tree-sitter-lidr` grammar is available for editor integration.
*   **LSP Foundation:** The `tower-lsp` framework is integrated, forming the basis for the future language server.
*   **WASM Plugin System:** The architecture for loading and running WASM-based plugins is implemented.

#### What's Next

*   **Thin Client CLI:** The current monolithic CLI will be replaced by a lightweight client that communicates with the `lidrd` daemon via RPC.
*   **Full-Featured Commands:** Implementation of the complete command suite: `build`, `sign`, `fmt`, `lsp`, `server`, `diff`, `merge`, and `registry`.
*   **True Streaming Parser:** Enhance the engine to handle multi-hundred-gigabyte files by reading them in chunks and creating on-the-fly indexes, making memory usage independent of file size.
*   **Full LSP Implementation:** Ship a complete Language Server with diagnostics, completion, hover info, and go-to-definition.

## License

This project is licensed under **AGPL v3** . 
