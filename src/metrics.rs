use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
use sysinfo::System;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkMetrics {
    pub name: String,
    pub runtime: String,
    pub duration: Duration,
    pub operations: u64,
    pub throughput: f64,
    pub latency_avg: Duration,
    pub latency_p50: Duration,
    pub latency_p95: Duration,
    pub latency_p99: Duration,
    pub cpu_usage_percent: f64,
    pub memory_mb: f64,
}

pub struct MetricsCollector {
    start_time: Instant,
    latencies: Vec<Duration>,
    system: System,
    initial_cpu: f64,
    initial_memory: u64,
}

impl MetricsCollector {
    pub fn new() -> Self {
        let mut system = System::new_all();
        system.refresh_all();

        let initial_cpu = Self::get_cpu_usage(&system);
        let initial_memory = system.used_memory();

        Self {
            start_time: Instant::now(),
            latencies: Vec::new(),
            system,
            initial_cpu,
            initial_memory,
        }
    }

    pub fn record_latency(&mut self, latency: Duration) {
        self.latencies.push(latency);
    }

    fn get_cpu_usage(system: &System) -> f64 {
        system
            .cpus()
            .iter()
            .map(|cpu| cpu.cpu_usage() as f64)
            .sum::<f64>()
            / system.cpus().len() as f64
    }

    pub fn finalize(mut self, name: String, runtime: String, operations: u64) -> BenchmarkMetrics {
        self.system.refresh_all();

        let duration = self.start_time.elapsed();
        let throughput = operations as f64 / duration.as_secs_f64();

        let cpu_usage = Self::get_cpu_usage(&self.system) - self.initial_cpu;
        let memory_diff = (self
            .system
            .used_memory()
            .saturating_sub(self.initial_memory)) as f64
            / 1024.0
            / 1024.0;

        // Calculate latency percentiles
        self.latencies.sort();
        let len = self.latencies.len();

        let latency_avg = if !self.latencies.is_empty() {
            Duration::from_nanos(
                self.latencies
                    .iter()
                    .map(|d| d.as_nanos() as u64)
                    .sum::<u64>()
                    / len as u64,
            )
        } else {
            Duration::from_nanos(0)
        };

        let latency_p50 = if len > 0 {
            self.latencies[len * 50 / 100]
        } else {
            Duration::from_nanos(0)
        };

        let latency_p95 = if len > 0 {
            self.latencies[len * 95 / 100]
        } else {
            Duration::from_nanos(0)
        };

        let latency_p99 = if len > 0 {
            self.latencies[len * 99 / 100]
        } else {
            Duration::from_nanos(0)
        };

        BenchmarkMetrics {
            name,
            runtime,
            duration,
            operations,
            throughput,
            latency_avg,
            latency_p50,
            latency_p95,
            latency_p99,
            cpu_usage_percent: cpu_usage,
            memory_mb: memory_diff,
        }
    }
}

impl BenchmarkMetrics {
    pub fn print_comparison(glommio: &Self, tokio: &Self) {
        // Helper to format duration consistently
        fn format_duration(d: Duration) -> String {
            if d.as_secs() > 0 {
                format!("{:.2}s", d.as_secs_f64())
            } else if d.as_millis() > 0 {
                format!("{:.2}ms", d.as_secs_f64() * 1000.0)
            } else {
                format!("{:.2}µs", d.as_secs_f64() * 1_000_000.0)
            }
        }

        println!("\n╔═══════════════════════════════════════════════════════════════╗");
        println!("║          GLOMMIO vs TOKIO BENCHMARK COMPARISON                ║");
        println!("╠═══════════════════════════════════════════════════════════════╣");
        println!("║ Benchmark: {:<50} ║", glommio.name);
        println!("╠═══════════════════════════════════════════════════════════════╣");
        println!("║ Metric                │  Glommio           │  Tokio           ║");
        println!("╠═══════════════════════════════════════════════════════════════╣");
        println!(
            "║ Duration              │ {:>17} │ {:>17} ║",
            format_duration(glommio.duration),
            format_duration(tokio.duration)
        );
        println!(
            "║ Operations            │ {:>17} │ {:>17} ║",
            glommio.operations, tokio.operations
        );
        println!(
            "║ Throughput (ops/s)    │ {:>17.2} │ {:>17.2} ║",
            glommio.throughput, tokio.throughput
        );
        println!(
            "║ Latency Avg           │ {:>17} │ {:>17} ║",
            format_duration(glommio.latency_avg),
            format_duration(tokio.latency_avg)
        );
        println!(
            "║ Latency P50           │ {:>17} │ {:>17} ║",
            format_duration(glommio.latency_p50),
            format_duration(tokio.latency_p50)
        );
        println!(
            "║ Latency P95           │ {:>17} │ {:>17} ║",
            format_duration(glommio.latency_p95),
            format_duration(tokio.latency_p95)
        );
        println!(
            "║ Latency P99           │ {:>17} │ {:>17} ║",
            format_duration(glommio.latency_p99),
            format_duration(tokio.latency_p99)
        );
        println!(
            "║ CPU Usage (%)         │ {:>17.2} │ {:>17.2} ║",
            glommio.cpu_usage_percent, tokio.cpu_usage_percent
        );
        println!(
            "║ Memory Δ (MB)         │ {:>17.2} │ {:>17.2} ║",
            glommio.memory_mb, tokio.memory_mb
        );
        println!("╠═══════════════════════════════════════════════════════════════╣");

        let speedup = glommio.throughput / tokio.throughput;
        let winner = if speedup > 1.0 { "Glommio" } else { "Tokio" };
        let ratio = if speedup > 1.0 {
            speedup
        } else {
            1.0 / speedup
        };

        let winner_text = format!("Winner: {winner} ({ratio:.2}x faster)");
        println!("║ {winner_text:<60}  ║");
        println!("╚═══════════════════════════════════════════════════════════════╝\n");
    }

    #[allow(dead_code)]
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap()
    }
}
