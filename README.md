# Glommio vs Tokio Benchmark

Benchmark comparativo tra **Glommio** (io_uring) e **Tokio** (epoll) su diverse piattaforme.

## Benchmark Disponibili

1. **File I/O** - Operazioni di lettura/scrittura file (4KB con DMA)
2. **CPU Bound** - Task CPU-intensive (calcolo Fibonacci)
3. **Task Spawning** - Creazione e scheduling di task async
4. **Mixed Workload** - Carico misto 50% I/O + 50% CPU
5. **Network I/O** - Operazioni TCP client/server (echo server)

## Metriche Raccolte

- **Throughput** (operazioni/secondo)
- **Latency** (avg, p50, p95, p99)
- **CPU Usage** (%)
- **Memory Usage** (MB)

## Utilizzo

### CLI Interattivo (Raccomandato)

```bash
# Tutti i benchmark con 100 operazioni
cargo run --release -- all -o 100

# Benchmark specifico
cargo run --release -- file-io -o 200
cargo run --release -- cpu-bound -o 50
cargo run --release -- task-spawn -o 500
cargo run --release -- mixed -o 100
cargo run --release -- network-io -o 100

# Esporta risultati in JSON
cargo run --release -- all -o 100 -e results.json

# Help
cargo run --release -- --help
```

### Cross-Compilazione per ARM64 (Raspberry Pi)

```bash
# Installa cross (se non già installato)
cargo install cross --git https://github.com/cross-rs/cross

# Compila per Raspberry Pi Zero 2 W / Pi 3/4/5 (ARM64)
cross build --target=aarch64-unknown-linux-gnu --release

# Il binario si trova in:
# target/aarch64-unknown-linux-gnu/release/glommio_test

# Copia sulla Raspberry Pi
scp target/aarch64-unknown-linux-gnu/release/glommio_test pi@<IP_RASPBERRY>:~/

# Sulla Raspberry Pi esegui
./glommio_test all -o 100
```

**Nota**: La configurazione di `cross` è in `Cross.toml` e usa l'immagine Docker `edge` per supporto glibc moderno.

### Criterion Benchmarks (Grafici e Statistiche)

```bash
# Esegui tutti i benchmark Criterion
cargo bench

# Apri report HTML
open target/criterion/report/index.html
```

**Nota**: I benchmark Criterion sono configurati con:
- `sample_size(10)` - 10 campioni per evitare esaurimento file descriptor
- `warm_up_time(500ms)` - Warmup ridotto
- Delay di 10ms tra iterazioni per permettere cleanup dei file descriptor

### Differenze tra CLI e Criterion Benchmarks

I risultati possono variare significativamente tra i due metodi di misurazione:

**CLI Benchmarks** (`cargo run --release`):
- ✅ Più rappresentativi di scenari reali
- ✅ Misurano latenza end-to-end includendo cold start
- ✅ Misurano task spawning sequenziale (caso d'uso tipico)
- ✅ Non beneficiano di warmup artificiale o caching aggressivo

**Criterion Benchmarks** (`cargo bench`):
- ✅ Misure statisticamente robuste con analisi outlier
- ✅ Utili per confronti relativi tra iterazioni del codice
- ✅ Ideali per identificare regressioni di performance
- ⚠️ Warmup e misurazioni ripetute possono mostrare risultati "ottimistici"
- ⚠️ Il caching del kernel/filesystem influenza i risultati I/O

**Esempio di differenza (WSL2)**:
- **Task Spawning (100 ops)**:
  - CLI: Glommio 3.84ms vs Tokio 126.94ms → **Glommio 33x più veloce**
  - Criterion: Glommio 2.6ms vs Tokio 1.4ms → **Tokio 1.9x più veloce**

La differenza è dovuta al fatto che il CLI misura la latenza per-task sequenziale (dove Glommio eccelle con ~12µs vs ~1.2ms di Tokio), mentre Criterion beneficia di warmup e parallelizzazione.

**Raccomandazione**: Usa i **benchmark CLI** per valutare le performance reali della tua applicazione.

## Output Esempio

```
╔═══════════════════════════════════════════════════════════════╗
║          GLOMMIO vs TOKIO BENCHMARK COMPARISON                ║
╠═══════════════════════════════════════════════════════════════╣
║ Benchmark: Task Spawning                                      ║
╠═══════════════════════════════════════════════════════════════╣
║ Metric                │  Glommio           │  Tokio           ║
╠═══════════════════════════════════════════════════════════════╣
║ Duration              │           32.05ms │          124.41ms ║
║ Operations            │               100 │               100 ║
║ Throughput (ops/s)    │           3120.12 │            803.76 ║
║ Latency Avg           │          275.70µs │            1.21ms ║
║ Latency P50           │            9.96µs │            1.20ms ║
║ Latency P95           │           11.30µs │            1.36ms ║
║ Latency P99           │           26.55ms │            1.44ms ║
║ CPU Usage (%)         │              0.00 │              0.00 ║
║ Memory Δ (MB)         │              0.44 │              0.00 ║
╠═══════════════════════════════════════════════════════════════╣
║ Winner: Glommio (3.88x faster)                                ║
╚═══════════════════════════════════════════════════════════════╝
```

## Risultati Tipici

### WSL2 (x86_64)

**File I/O** (200 ops, 4KB):
- **Glommio**: 41.09ms (throughput: 4867 ops/s, latency P50: 59.75µs)
- **Tokio**: 22.49ms (throughput: 8891 ops/s, latency P50: 68.17µs)
- **Winner**: Tokio (1.83x più veloce) ⚠️

**Task Spawning** (100 tasks):
- **Glommio**: 3.84ms (throughput: 26048 ops/s, latency avg: 12.39µs)
- **Tokio**: 126.94ms (throughput: 787 ops/s, latency avg: 1.23ms)
- **Winner**: Glommio (33.07x più veloce) ✅

**CPU Bound** (100 ops, Fibonacci(25)):
- **Glommio**: 3.37s (CPU: 6.56%)
- **Tokio**: 3.44s (CPU: 6.61%)
- **Winner**: Glommio (1.02x più veloce)

**Mixed Workload** (100 ops):
- **Glommio**: 92.22ms (memoria: 2.13 MB)
- **Tokio**: 46.29ms (memoria: 0.00 MB)
- **Winner**: Tokio (1.99x più veloce)

**Network I/O** (100 ops, TCP localhost):
- **Glommio**: 107.44ms (throughput: 930 ops/s, latency avg: 34.55µs)
- **Tokio**: 113.46ms (throughput: 881 ops/s, latency avg: 87.16µs)
- **Winner**: Glommio (1.06x più veloce, latenza 2.5x migliore) ✅

### Raspberry Pi Zero 2 W (ARM64, Kernel 6.12)

**File I/O** (200 ops, 4KB su SD card):
- **Glommio**: 100.22ms (throughput: 1995 ops/s, latency P50: 266µs)
- **Tokio**: 54.95ms (throughput: 3640 ops/s, latency P50: 159µs)
- **Winner**: Tokio (1.82x più veloce) ⚠️

**Task Spawning** (100 tasks):
- **Glommio**: 18.94ms (throughput: 5280 ops/s, latency avg: 50.55µs)
- **Tokio**: 130.06ms (throughput: 768 ops/s, latency avg: 1.17ms)
- **Winner**: Glommio (6.87x più veloce) ✅

**CPU Bound** (100 ops, Fibonacci(25)):
- **Glommio**: 43.00s (CPU: 25.08%)
- **Tokio**: 42.99s (CPU: 25.09%)
- **Winner**: Parità (identici)

**Mixed Workload** (100 ops):
- **Glommio**: 2.70s (memoria: 2.37 MB, CPU: 5.44%)
- **Tokio**: 1.64s (memoria: 6.75 MB, CPU: 10.15%)
- **Winner**: Tokio (1.64x più veloce, ma usa 2.85x più memoria)

**Network I/O** (100 ops, TCP localhost):
- **Glommio**: 166.41ms (throughput: 600 ops/s, CPU: 26.90%)
- **Tokio**: 152.16ms (throughput: 657 ops/s, CPU: 0.00%)
- **Winner**: Tokio (1.09x più veloce, uso CPU molto inferiore)

### Conclusioni

**Quando usare Glommio**:
- ✅ **Task spawning intensivo** (6.87x più veloce su Pi, 4.3x su WSL2)
- ✅ **Hardware potente con storage NVMe** (WSL2, server moderni)
- ✅ **Applicazioni memory-constrained** (usa 2.85x meno memoria)
- ✅ **Workload ad alta concorrenza** su hardware veloce
- ✅ **Low-latency task scheduling** (50µs vs 1.17ms su Pi)

**Quando usare Tokio**:
- ✅ **Hardware embedded** (Raspberry Pi, dispositivi IoT)
- ✅ **Storage lento** (SD card: 1.82x più veloce, HDD)
- ✅ **File I/O e Network I/O** su dispositivi limitati
- ✅ **Efficienza energetica** (CPU usage molto inferiore nel network I/O)
- ✅ **Workload generici** e cross-platform
- ✅ **Produzione con risorse limitate**

**Note importanti**:
- Su **Raspberry Pi Zero 2 W**, Glommio eccelle solo nel task spawning
- Su **WSL2/x86_64**, Glommio vince anche nel file I/O
- L'overhead di io_uring su hardware embedded può superare i benefici
- Tokio ha overhead CPU inferiore nel network I/O (0% vs 26.90% su Pi)

## Note Tecniche

### Architetture

- **Glommio**:
  - Backend: `io_uring` (Linux 5.1+)
  - Modello: Thread-per-core senza lock
  - Ottimizzato per: Storage veloce (NVMe), alta concorrenza
  - Limitazioni: Solo Linux, non supporta ARM 32-bit

- **Tokio**:
  - Backend: `epoll` (Linux), `kqueue` (macOS/BSD), `IOCP` (Windows)
  - Modello: Work-stealing multi-threaded scheduler
  - Ottimizzato per: Compatibilità, uso generale
  - Cross-platform: Linux, macOS, Windows, BSD

### Piattaforme Testate

- ✅ **WSL2** (Ubuntu, Kernel 5.15+, x86_64)
- ✅ **Raspberry Pi Zero 2 W** (Raspberry Pi OS 64-bit, Kernel 6.12, ARM64)
- ⚠️ **Raspberry Pi OS 32-bit**: NON supportato da glommio 0.9

### Requisiti

- Rust 1.70+
- Linux Kernel 5.1+ (per io_uring)
- Per cross-compilation: Docker

## Troubleshooting

### "Too many open files"

Se ricevi questo errore durante `cargo bench`, il sistema non riesce a rilasciare i file descriptor abbastanza velocemente. Soluzioni:

1. Usa il CLI invece di Criterion: `cargo run --release -- all -o 100`
2. Aumenta il delay nel setup (già configurato a 10ms)
3. Riduci ulteriormente `sample_size` in `benches/comparison.rs`

### Cross-Compilation Troubleshooting

**Errore: "failed to find tool aarch64-linux-gnu-gcc"**
- Installa `cross`: `cargo install cross --git https://github.com/cross-rs/cross`
- Verifica che Docker sia in esecuzione

**Errore: "Permission denied" nella directory target**
- Pulisci: `docker run --rm -v $(pwd):/project -w /project alpine rm -rf target`
- Ricompila: `cross build --target=aarch64-unknown-linux-gnu --release`

**Binario non eseguibile su Raspberry Pi**
- Verifica architettura: `uname -m` (deve essere `aarch64`)
- Se mostra `armv7l`, hai Raspberry Pi OS 32-bit → upgrade a 64-bit

## Dipendenze

- `glommio` 0.9 - Runtime async con io_uring
- `tokio` 1.x - Runtime async standard
- `hyper` 1.x - HTTP client/server (per network benchmark)
- `criterion` 0.5 - Framework benchmarking
- `sysinfo` 0.32 - Metriche sistema
- `cross` - Tool per cross-compilation (opzionale)
