use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use std::time::Instant;
use crate::metrics::{BenchmarkMetrics, MetricsCollector};

pub async fn file_io_benchmark(operations: u64) -> anyhow::Result<BenchmarkMetrics> {
    let mut collector = MetricsCollector::new();
    let file_path = "/tmp/tokio_bench.dat";

    // Write benchmark
    for i in 0..operations {
        let start = Instant::now();

        let mut file = File::create(format!("{}.{}", file_path, i)).await?;
        let data = vec![i as u8; 4096];
        file.write_all(&data).await?;
        file.flush().await?;

        collector.record_latency(start.elapsed());
    }

    // Read benchmark
    for i in 0..operations {
        let start = Instant::now();

        let mut file = File::open(format!("{}.{}", file_path, i)).await?;
        let mut buffer = vec![0u8; 4096];
        file.read_exact(&mut buffer).await?;

        collector.record_latency(start.elapsed());
    }

    // Cleanup
    for i in 0..operations {
        let _ = tokio::fs::remove_file(format!("{}.{}", file_path, i)).await;
    }

    Ok(collector.finalize(
        "File I/O".to_string(),
        "Tokio".to_string(),
        operations * 2, // read + write
    ))
}

pub async fn cpu_bound_benchmark(operations: u64) -> anyhow::Result<BenchmarkMetrics> {
    let mut collector = MetricsCollector::new();

    for i in 0..operations {
        let start = Instant::now();

        tokio::task::spawn_blocking(move || {
            // CPU-bound work: calculate fibonacci
            let n = 30 + (i % 10);
            fibonacci(n)
        }).await?;

        collector.record_latency(start.elapsed());
    }

    Ok(collector.finalize(
        "CPU Bound Tasks".to_string(),
        "Tokio".to_string(),
        operations,
    ))
}

pub async fn task_spawning_benchmark(operations: u64) -> anyhow::Result<BenchmarkMetrics> {
    let mut collector = MetricsCollector::new();

    for _ in 0..operations {
        let start = Instant::now();

        tokio::spawn(async {
            // Minimal async work
            tokio::time::sleep(std::time::Duration::from_micros(1)).await;
        }).await?;

        collector.record_latency(start.elapsed());
    }

    Ok(collector.finalize(
        "Task Spawning".to_string(),
        "Tokio".to_string(),
        operations,
    ))
}

pub async fn mixed_workload_benchmark(operations: u64) -> anyhow::Result<BenchmarkMetrics> {
    let mut collector = MetricsCollector::new();
    let file_path = "/tmp/tokio_mixed.dat";

    for i in 0..operations {
        let start = Instant::now();

        // Mix of I/O and CPU
        if i % 2 == 0 {
            // I/O operation
            let mut file = File::create(format!("{}.{}", file_path, i)).await?;
            let data = vec![i as u8; 1024 * 1024];
            file.write_all(&data).await?;
            file.flush().await?;
        } else {
            // CPU operation
            tokio::task::spawn_blocking(move || {
                fibonacci(25)
            }).await?;
        }

        collector.record_latency(start.elapsed());
    }

    // Cleanup
    for i in (0..operations).step_by(2) {
        let _ = tokio::fs::remove_file(format!("{}.{}", file_path, i)).await;
    }

    Ok(collector.finalize(
        "Mixed Workload".to_string(),
        "Tokio".to_string(),
        operations,
    ))
}

fn fibonacci(n: u64) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

pub async fn network_io_benchmark(operations: u64) -> anyhow::Result<BenchmarkMetrics> {
    let mut collector = MetricsCollector::new();
    let addr = "127.0.0.1:9091";

    // Start server in background
    let listener = TcpListener::bind(addr).await?;
    tokio::spawn(async move {
        loop {
            if let Ok((stream, _)) = listener.accept().await {
                tokio::spawn(async move {
                    handle_connection(stream).await;
                });
            }
        }
    });

    // Give server time to start
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;

    // Run client requests
    for _ in 0..operations {
        let start = Instant::now();

        let mut stream = TcpStream::connect(addr).await?;
        let request = b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n";
        stream.write_all(request).await?;

        let mut buffer = vec![0u8; 1024];
        let _ = stream.read(&mut buffer).await?;

        collector.record_latency(start.elapsed());
    }

    Ok(collector.finalize(
        "Network I/O".to_string(),
        "Tokio".to_string(),
        operations,
    ))
}

async fn handle_connection(mut stream: TcpStream) {
    let mut buffer = vec![0u8; 1024];
    let _ = stream.read(&mut buffer).await;

    let response = b"HTTP/1.1 200 OK\r\nContent-Length: 13\r\n\r\nHello, World!";
    let _ = stream.write_all(response).await;
}
