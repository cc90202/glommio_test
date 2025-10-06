mod metrics;
mod glommio_bench;
mod tokio_bench;

use clap::{Parser, ValueEnum};
use anyhow::Result;
use metrics::BenchmarkMetrics;

#[derive(Parser)]
#[command(name = "glommio-tokio-bench")]
#[command(about = "Benchmark comparison between Glommio and Tokio")]
struct Cli {
    /// Benchmark to run
    #[arg(value_enum)]
    benchmark: BenchmarkType,

    /// Number of operations
    #[arg(short, long, default_value = "100")]
    operations: u64,

    /// Export results to JSON file
    #[arg(short, long)]
    export: Option<String>,
}

#[derive(Copy, Clone, PartialEq, Eq, ValueEnum)]
enum BenchmarkType {
    /// File I/O benchmark
    FileIo,
    /// CPU-bound tasks benchmark
    CpuBound,
    /// Task spawning benchmark
    TaskSpawn,
    /// Mixed workload benchmark
    Mixed,
    /// Network I/O benchmark
    NetworkIo,
    /// Run all benchmarks
    All,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.benchmark {
        BenchmarkType::FileIo => {
            run_file_io(cli.operations, cli.export)?;
        }
        BenchmarkType::CpuBound => {
            run_cpu_bound(cli.operations, cli.export)?;
        }
        BenchmarkType::TaskSpawn => {
            run_task_spawn(cli.operations, cli.export)?;
        }
        BenchmarkType::Mixed => {
            run_mixed(cli.operations, cli.export)?;
        }
        BenchmarkType::NetworkIo => {
            run_network_io(cli.operations, cli.export)?;
        }
        BenchmarkType::All => {
            println!("\n=== Running All Benchmarks ===\n");
            run_file_io(cli.operations, None)?;
            run_cpu_bound(cli.operations, None)?;
            run_task_spawn(cli.operations, None)?;
            run_mixed(cli.operations, None)?;
            run_network_io(cli.operations, None)?;
        }
    }

    Ok(())
}

fn run_file_io(operations: u64, export: Option<String>) -> Result<()> {
    println!("Running File I/O benchmark with {} operations...", operations);

    let glommio_result = glommio_bench::file_io_benchmark(operations)?;
    let tokio_result = tokio::runtime::Runtime::new()?.block_on(
        tokio_bench::file_io_benchmark(operations)
    )?;

    BenchmarkMetrics::print_comparison(&glommio_result, &tokio_result);

    if let Some(path) = export {
        export_results(&path, &glommio_result, &tokio_result)?;
    }

    Ok(())
}

fn run_cpu_bound(operations: u64, export: Option<String>) -> Result<()> {
    println!("Running CPU-bound benchmark with {} operations...", operations);

    let glommio_result = glommio_bench::cpu_bound_benchmark(operations)?;
    let tokio_result = tokio::runtime::Runtime::new()?.block_on(
        tokio_bench::cpu_bound_benchmark(operations)
    )?;

    BenchmarkMetrics::print_comparison(&glommio_result, &tokio_result);

    if let Some(path) = export {
        export_results(&path, &glommio_result, &tokio_result)?;
    }

    Ok(())
}

fn run_task_spawn(operations: u64, export: Option<String>) -> Result<()> {
    println!("Running task spawning benchmark with {} operations...", operations);

    let glommio_result = glommio_bench::task_spawning_benchmark(operations)?;
    let tokio_result = tokio::runtime::Runtime::new()?.block_on(
        tokio_bench::task_spawning_benchmark(operations)
    )?;

    BenchmarkMetrics::print_comparison(&glommio_result, &tokio_result);

    if let Some(path) = export {
        export_results(&path, &glommio_result, &tokio_result)?;
    }

    Ok(())
}

fn run_mixed(operations: u64, export: Option<String>) -> Result<()> {
    println!("Running mixed workload benchmark with {} operations...", operations);

    let glommio_result = glommio_bench::mixed_workload_benchmark(operations)?;
    let tokio_result = tokio::runtime::Runtime::new()?.block_on(
        tokio_bench::mixed_workload_benchmark(operations)
    )?;

    BenchmarkMetrics::print_comparison(&glommio_result, &tokio_result);

    if let Some(path) = export {
        export_results(&path, &glommio_result, &tokio_result)?;
    }

    Ok(())
}

fn run_network_io(operations: u64, export: Option<String>) -> Result<()> {
    println!("Running network I/O benchmark with {} operations...", operations);

    let glommio_result = glommio_bench::network_io_benchmark(operations)?;
    let tokio_result = tokio::runtime::Runtime::new()?.block_on(
        tokio_bench::network_io_benchmark(operations)
    )?;

    BenchmarkMetrics::print_comparison(&glommio_result, &tokio_result);

    if let Some(path) = export {
        export_results(&path, &glommio_result, &tokio_result)?;
    }

    Ok(())
}

fn export_results(path: &str, glommio: &BenchmarkMetrics, tokio: &BenchmarkMetrics) -> Result<()> {
    let results = serde_json::json!({
        "glommio": glommio,
        "tokio": tokio,
    });

    std::fs::write(path, serde_json::to_string_pretty(&results)?)?;
    println!("Results exported to {}", path);

    Ok(())
}
