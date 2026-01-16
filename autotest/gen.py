import os
import random
import sys
import time


FILENAME = "50m/50m.lidr"
TOTAL_BLOCKS = 50_000_000 
BATCH_SIZE = 1_000_000       

def generate_god_mode_lidr():
    print(f"🔥 Starting ULTIMATE generation: {TOTAL_BLOCKS} complex blocks...")
    start_time = time.time()
    
    
    keys = [f"k{i}" for i in range(10000)]
    vals = [str(random.randint(0, 10**9)) for _ in range(1000)]
    strings = [f"\"heavy_payload_data_session_{i}_{'x'*15}\"" for i in range(1000)]
    bools = ["true", "false"]
    types = ["u32", "i64", "f32", "str", "bool"]

    try:
        
        with open(FILENAME, "w", encoding="utf-8", buffering=100*1024*1024) as f:
            f.write('''
                    LIDR ~c6fb572993c30080c8a7cfe1d6cde5a1dfaa2ea60b4ea763e1f1ff42bf2536c6 v1.0.2;

passport^
    bodyHash = ~c6fb572993c30080c8a7cfe1d6cde5a1dfaa2ea60b4ea763e1f1ff42bf2536c6;
    versionLidr = v1.0.0; #const
    versionCompiler = v1.0.0;
    timestamp = "skdgjkhjs";
    author = "sdglsdjg";
    name = "skldgj";
    description = "sdlhgjk";
    alias? \ "some"
        \ "some2"
        \ "some3";
;

                    ''')

            buffer = []
            for i in range(TOTAL_BLOCKS):
                
                
                idx = i % 1000
                k = keys[i % 10000]
                
                
                block = (
                    f"B{i}^\n"                     
                    f"  v < {vals[idx]};\n"        
                    f"  s : str < {strings[idx]};\n" 
                    f"  active < {bools[i%2]};\n"  
                    f"  L? \ {idx} \ {idx+1} \ {idx+2};\n" 
                    
                    f"  sub^\n"                    
                    f"    id < {i};\n"
                    f"  ;\n"
                    f";\n"
                )
                buffer.append(block)

                
                if i % BATCH_SIZE == 0 and i > 0:
                    f.write("".join(buffer))
                    buffer = []
                    
                    elapsed = time.time() - start_time
                    speed = i / elapsed
                    print(f"📊 {i/1_000_000:.1f}M | Speed: {speed:.0f} blk/s | RAM: ~3GB | File: {os.path.getsize(FILENAME)/(1024**3):.2f} GB")

            
            if buffer:
                f.write("".join(buffer))
            
            f.write("\nELIDR\n")
            
    except KeyboardInterrupt:
        print("\nStopping...")
    except IOError as e:
        print(f"❌ DISK FULL: {e}")

    end_time = time.time()
    file_size_gb = os.path.getsize(FILENAME) / (1024**3)
    print(f"\n✅ SUCCESS!")
    print(f"⚖️ Final Size: {file_size_gb:.2f} GB")
    print(f"⏱️ Total Time: {end_time - start_time:.2f} s")

if __name__ == "__main__":
    generate_god_mode_lidr()
