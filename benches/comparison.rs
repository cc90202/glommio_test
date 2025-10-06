use criterion::{black_box, criterion_group, criterion_main, BatchSize, BenchmarkId, Criterion};
use futures_lite::io::AsyncWriteExt;
use glommio::LocalExecutorBuilder;

fn glommio_file_io(c: &mut Criterion) {
    let mut group = c.benchmark_group("file_io");
    group.sample_size(10); // Minimal samples to avoid fd exhaustion
    group.warm_up_time(std::time::Duration::from_millis(500)); // Further reduced
    group.measurement_time(std::time::Duration::from_secs(3));

    for size in [10, 50, 100].iter() {
        group.bench_with_input(BenchmarkId::new("glommio", size), size, |b, &size| {
            b.iter_batched(
                || {
                    // Small delay to allow fd cleanup
                    std::thread::sleep(std::time::Duration::from_millis(10));
                    size
                },
                |size| {
                    LocalExecutorBuilder::default()
                        .spawn(move || async move {
                            use glommio::io::{DmaFile, DmaStreamWriterBuilder};

                            for i in 0..size {
                                let file = DmaFile::create(format!("/tmp/bench_glommio_{}.dat", i))
                                    .await
                                    .unwrap();
                                let mut writer = DmaStreamWriterBuilder::new(file).build();
                                let data = vec![0u8; 4096];
                                writer.write_all(&data).await.unwrap();
                            }

                            // Cleanup
                            for i in 0..size {
                                let _ =
                                    std::fs::remove_file(format!("/tmp/bench_glommio_{}.dat", i));
                            }
                        })
                        .unwrap()
                        .join()
                        .unwrap();
                },
                BatchSize::PerIteration,
            );
        });
    }

    group.finish();
}

fn tokio_file_io(c: &mut Criterion) {
    let mut group = c.benchmark_group("file_io");
    group.sample_size(10); // Match Glommio sample size
    group.warm_up_time(std::time::Duration::from_millis(500)); // Match warmup
    group.measurement_time(std::time::Duration::from_secs(3));

    for size in [10, 50, 100].iter() {
        group.bench_with_input(BenchmarkId::new("tokio", size), size, |b, &size| {
            b.iter_batched(
                || size,
                |size| {
                    let rt = tokio::runtime::Runtime::new().unwrap();
                    rt.block_on(async {
                        use tokio::fs::File;
                        use tokio::io::AsyncWriteExt;

                        for i in 0..size {
                            let mut file = File::create(format!("/tmp/bench_tokio_{}.dat", i))
                                .await
                                .unwrap();
                            let data = vec![0u8; 4096];
                            file.write_all(&data).await.unwrap();
                            file.flush().await.unwrap();
                        }

                        // Cleanup
                        for i in 0..size {
                            let _ =
                                tokio::fs::remove_file(format!("/tmp/bench_tokio_{}.dat", i)).await;
                        }
                    });
                },
                BatchSize::PerIteration,
            );
        });
    }

    group.finish();
}

fn glommio_task_spawn(c: &mut Criterion) {
    let mut group = c.benchmark_group("task_spawn");
    group.sample_size(10);
    group.warm_up_time(std::time::Duration::from_millis(500)); // Further reduced
    group.measurement_time(std::time::Duration::from_secs(3)); // Shorter measurement

    for size in [100, 500, 1000].iter() {
        group.bench_with_input(BenchmarkId::new("glommio", size), size, |b, &size| {
            b.iter_batched(
                || {
                    // Small delay to allow fd cleanup
                    std::thread::sleep(std::time::Duration::from_millis(10));
                    size
                },
                |size| {
                    LocalExecutorBuilder::default()
                        .spawn(move || async move {
                            for _ in 0..size {
                                glommio::spawn_local(async {
                                    black_box(42);
                                })
                                .await;
                            }
                        })
                        .unwrap()
                        .join()
                        .unwrap();
                },
                BatchSize::PerIteration,
            );
        });
    }

    group.finish();
}

fn tokio_task_spawn(c: &mut Criterion) {
    let mut group = c.benchmark_group("task_spawn");
    group.sample_size(10);
    group.warm_up_time(std::time::Duration::from_millis(500));
    group.measurement_time(std::time::Duration::from_secs(3));

    for size in [100, 500, 1000].iter() {
        group.bench_with_input(BenchmarkId::new("tokio", size), size, |b, &size| {
            b.iter_batched(
                || size,
                |size| {
                    let rt = tokio::runtime::Runtime::new().unwrap();
                    rt.block_on(async {
                        let mut handles = Vec::new();
                        for _ in 0..size {
                            handles.push(tokio::spawn(async {
                                black_box(42);
                            }));
                        }
                        for handle in handles {
                            handle.await.unwrap();
                        }
                    });
                },
                BatchSize::PerIteration,
            );
        });
    }

    group.finish();
}

criterion_group!(
    benches,
    glommio_file_io,
    tokio_file_io,
    glommio_task_spawn,
    tokio_task_spawn
);
criterion_main!(benches);
