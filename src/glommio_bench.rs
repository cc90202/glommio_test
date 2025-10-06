use crate::metrics::{BenchmarkMetrics, MetricsCollector};
use futures_lite::io::{AsyncReadExt, AsyncWriteExt};
use glommio::{
    io::{DmaFile, DmaStreamWriterBuilder},
    net::{TcpListener, TcpStream},
    LocalExecutorBuilder,
};
use std::time::Instant;

pub fn file_io_benchmark(operations: u64) -> anyhow::Result<BenchmarkMetrics> {
    use futures_lite::io::AsyncWriteExt;

    let ex = LocalExecutorBuilder::default()
        .spawn(move || async move {
            let mut collector = MetricsCollector::new();
            let file_path = "/tmp/glommio_bench.dat";

            // Write benchmark
            for i in 0..operations {
                let start = Instant::now();

                let file = DmaFile::create(format!("{file_path}.{i}")).await.unwrap();
                let mut writer = DmaStreamWriterBuilder::new(file).build();

                let data = vec![i as u8; 4096];
                writer.write_all(&data).await.unwrap();

                collector.record_latency(start.elapsed());
            }

            // Read benchmark
            for i in 0..operations {
                let start = Instant::now();

                let file = DmaFile::open(format!("{file_path}.{i}")).await.unwrap();
                let _content = file.read_at(0, 4096).await.unwrap();
                file.close().await.unwrap();

                collector.record_latency(start.elapsed());
            }

            // Cleanup
            for i in 0..operations {
                let _ = std::fs::remove_file(format!("{file_path}.{i}"));
            }

            collector.finalize(
                "File I/O".to_string(),
                "Glommio".to_string(),
                operations * 2, // read + write
            )
        })
        .map_err(|e| anyhow::anyhow!("Glommio spawn error: {e:?}"))?;

    ex.join()
        .map_err(|e| anyhow::anyhow!("Glommio join error: {e:?}"))
}

pub fn cpu_bound_benchmark(operations: u64) -> anyhow::Result<BenchmarkMetrics> {
    let ex = LocalExecutorBuilder::default()
        .spawn(move || async move {
            let mut collector = MetricsCollector::new();

            for i in 0..operations {
                let start = Instant::now();

                glommio::spawn_local(async move {
                    // CPU-bound work: calculate fibonacci
                    let n = 30 + (i % 10);
                    let _ = fibonacci(n);
                })
                .await;

                collector.record_latency(start.elapsed());
            }

            collector.finalize(
                "CPU Bound Tasks".to_string(),
                "Glommio".to_string(),
                operations,
            )
        })
        .map_err(|e| anyhow::anyhow!("Glommio spawn error: {e:?}"))?;

    ex.join()
        .map_err(|e| anyhow::anyhow!("Glommio join error: {e:?}"))
}

pub fn task_spawning_benchmark(operations: u64) -> anyhow::Result<BenchmarkMetrics> {
    let ex = LocalExecutorBuilder::default()
        .spawn(move || async move {
            let mut collector = MetricsCollector::new();

            for _ in 0..operations {
                let start = Instant::now();

                glommio::spawn_local(async {
                    // Minimal async work
                    glommio::timer::sleep(std::time::Duration::from_micros(1)).await;
                })
                .await;

                collector.record_latency(start.elapsed());
            }

            collector.finalize(
                "Task Spawning".to_string(),
                "Glommio".to_string(),
                operations,
            )
        })
        .map_err(|e| anyhow::anyhow!("Glommio spawn error: {e:?}"))?;

    ex.join()
        .map_err(|e| anyhow::anyhow!("Glommio join error: {e:?}"))
}

pub fn mixed_workload_benchmark(operations: u64) -> anyhow::Result<BenchmarkMetrics> {
    use futures_lite::io::AsyncWriteExt;

    let ex = LocalExecutorBuilder::default()
        .spawn(move || async move {
            let mut collector = MetricsCollector::new();
            let file_path = "/tmp/glommio_mixed.dat";

            for i in 0..operations {
                let start = Instant::now();

                // Mix of I/O and CPU
                if i % 2 == 0 {
                    // I/O operation
                    let file = DmaFile::create(format!("{file_path}.{i}")).await.unwrap();
                    let mut writer = DmaStreamWriterBuilder::new(file).build();
                    let data = vec![i as u8; 1024 * 1024];
                    writer.write_all(&data).await.unwrap();
                } else {
                    // CPU operation
                    glommio::spawn_local(async move {
                        let _ = fibonacci(25);
                    })
                    .await;
                }

                collector.record_latency(start.elapsed());
            }

            // Cleanup
            for i in (0..operations).step_by(2) {
                let _ = std::fs::remove_file(format!("{file_path}.{i}"));
            }

            collector.finalize(
                "Mixed Workload".to_string(),
                "Glommio".to_string(),
                operations,
            )
        })
        .map_err(|e| anyhow::anyhow!("Glommio spawn error: {e:?}"))?;

    ex.join()
        .map_err(|e| anyhow::anyhow!("Glommio join error: {e:?}"))
}

fn fibonacci(n: u64) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

pub fn network_io_benchmark(operations: u64) -> anyhow::Result<BenchmarkMetrics> {
    let ex = LocalExecutorBuilder::default()
        .spawn(move || async move {
            let mut collector = MetricsCollector::new();
            let addr: std::net::SocketAddr = "127.0.0.1:9090".parse().unwrap();

            // Start server in background
            let server = glommio::spawn_local(async move {
                let listener = TcpListener::bind(addr).unwrap();

                loop {
                    if let Ok(stream) = listener.accept().await {
                        glommio::spawn_local(async move {
                            handle_connection(stream).await;
                        })
                        .detach();
                    }
                }
            });
            server.detach();

            // Give server time to start
            glommio::timer::sleep(std::time::Duration::from_millis(100)).await;

            // Run client requests
            for _ in 0..operations {
                let start = Instant::now();

                let mut stream = TcpStream::connect(addr).await.unwrap();
                let request = b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n";
                stream.write_all(request).await.unwrap();

                let mut buffer = vec![0u8; 1024];
                let _ = stream.read(&mut buffer).await.unwrap();

                collector.record_latency(start.elapsed());
            }

            collector.finalize("Network I/O".to_string(), "Glommio".to_string(), operations)
        })
        .map_err(|e| anyhow::anyhow!("Glommio spawn error: {e:?}"))?;

    ex.join()
        .map_err(|e| anyhow::anyhow!("Glommio join error: {e:?}"))
}

async fn handle_connection(mut stream: TcpStream) {
    let mut buffer = vec![0u8; 1024];
    let _ = stream.read(&mut buffer).await;

    let response = b"HTTP/1.1 200 OK\r\nContent-Length: 13\r\n\r\nHello, World!";
    let _ = stream.write_all(response).await;
}
