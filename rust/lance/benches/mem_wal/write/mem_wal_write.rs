// SPDX-License-Identifier: Apache-2.0
                                    delete_flushed_wal: default_config.delete_flushed_wal,
// SPDX-FileCopyrightText: Copyright The Lance Authors
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! Benchmark for MemWAL write throughput.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//!
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! ## Running against S3
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//!
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! ```bash
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! export AWS_DEFAULT_REGION=us-east-1
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! export DATASET_PREFIX=s3://your-bucket/bench/mem_wal
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! cargo bench --bench mem_wal_write
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! ```
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//!
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! ## Running against local filesystem (with temp directory)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//!
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! ```bash
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! cargo bench --bench mem_wal_write
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! ```
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//!
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! ## Running against specific local directory
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//!
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! ```bash
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! export DATASET_PREFIX=/tmp/bench/mem_wal
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! cargo bench --bench mem_wal_write
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! ```
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//!
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! ## Configuration
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//!
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! - `DATASET_PREFIX`: Base URI for datasets (optional, e.g. s3://bucket/prefix or /tmp/bench). If not set, uses a temporary directory.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! - `BATCH_SIZE`: Number of rows per write batch (default: 20)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! - `NUM_BATCHES`: Total number of batches to write (default: 1000)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! - `DURABLE_WRITE`: yes/no/both (default: no) - whether writes wait for WAL flush
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! - `MAX_WAL_BUFFER_SIZE`: WAL buffer size in bytes (default: 1MB from ShardWriterConfig)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! - `MAX_FLUSH_INTERVAL_MS`: WAL flush interval in milliseconds, 0 to disable (default: 1000ms)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! - `MAX_MEMTABLE_SIZE`: MemTable size threshold in bytes (default: 64MB from ShardWriterConfig)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! - `VECTOR_DIM`: Vector dimension for the vector column (default: 512)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! - `MEMWAL_MAINTAINED_INDEXES`: Comma-separated list of index names to maintain in MemWAL (default: id_btree)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//!     - Available indexes: id_btree, text_fts, vector_ivfpq (all created on base table)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//!     - Examples: `id_btree`, `id_btree,text_fts`, `vector_ivfpq`
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//!     - Use `none` to disable MemWAL index maintenance entirely
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! - `ENABLE_MEMTABLE`: yes/no/both (default: yes) - whether the writer maintains an in-memory MemTable.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//!   `yes` uses the standard MemTable + WAL pipeline (with optional indexes).
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//!   `no` uses WAL-only mode (no MemTable, no indexes, no Lance flushes; pure WAL throughput).
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//!   `both` runs each combination twice, once per mode, side-by-side.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//!   When `no` or `both`, the WAL-only branch always runs with
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//!   `MEMWAL_MAINTAINED_INDEXES=none`.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
//! - `SAMPLE_SIZE`: Number of benchmark iterations (default: 10, minimum: 10)
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
#![allow(clippy::print_stdout, clippy::print_stderr)]
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
use std::sync::Arc;
                                    delete_flushed_wal: default_config.delete_flushed_wal,
use std::sync::atomic::{AtomicBool, Ordering};
                                    delete_flushed_wal: default_config.delete_flushed_wal,
use std::time::{Duration, Instant};
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
use arrow_array::{
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    FixedSizeListArray, Float32Array, Int64Array, RecordBatch, RecordBatchIterator, StringArray,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
};
                                    delete_flushed_wal: default_config.delete_flushed_wal,
use arrow_schema::{DataType, Field, Schema as ArrowSchema};
                                    delete_flushed_wal: default_config.delete_flushed_wal,
use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
                                    delete_flushed_wal: default_config.delete_flushed_wal,
use lance::dataset::mem_wal::{DatasetMemWalExt, ShardWriterConfig, WriterOptions};
                                    delete_flushed_wal: default_config.delete_flushed_wal,
use lance::dataset::{Dataset, WriteParams};
                                    delete_flushed_wal: default_config.delete_flushed_wal,
use lance::index::DatasetIndexExt;
                                    delete_flushed_wal: default_config.delete_flushed_wal,
use lance::index::vector::VectorIndexParams;
                                    delete_flushed_wal: default_config.delete_flushed_wal,
use lance_arrow::FixedSizeListArrayExt;
                                    delete_flushed_wal: default_config.delete_flushed_wal,
use lance_index::IndexType;
                                    delete_flushed_wal: default_config.delete_flushed_wal,
use lance_index::scalar::ScalarIndexParams;
                                    delete_flushed_wal: default_config.delete_flushed_wal,
use lance_index::vector::ivf::IvfBuildParams;
                                    delete_flushed_wal: default_config.delete_flushed_wal,
use lance_index::vector::pq::PQBuildParams;
                                    delete_flushed_wal: default_config.delete_flushed_wal,
use lance_linalg::distance::DistanceType;
                                    delete_flushed_wal: default_config.delete_flushed_wal,
#[cfg(target_os = "linux")]
                                    delete_flushed_wal: default_config.delete_flushed_wal,
use lance_testing::pprof::{Output, PProfProfiler};
                                    delete_flushed_wal: default_config.delete_flushed_wal,
use uuid::Uuid;
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Default number of rows per batch.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
const DEFAULT_BATCH_SIZE: usize = 20;
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Default number of batches to write.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
const DEFAULT_NUM_BATCHES: usize = 1000;
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Get batch size from environment or use default.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
fn get_batch_size() -> usize {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    std::env::var("BATCH_SIZE")
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .ok()
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .and_then(|s| s.parse().ok())
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .unwrap_or(DEFAULT_BATCH_SIZE)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Get number of batches from environment or use default.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
fn get_num_batches() -> usize {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    std::env::var("NUM_BATCHES")
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .ok()
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .and_then(|s| s.parse().ok())
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .unwrap_or(DEFAULT_NUM_BATCHES)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Parse yes/no/both env var, returns list of bool values to test.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
fn parse_yes_no_both(var_name: &str, default: &str) -> Vec<bool> {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let value = std::env::var(var_name)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .unwrap_or_else(|_| default.to_string())
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .to_lowercase();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    match value.as_str() {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        "yes" | "true" | "1" => vec![true],
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        "no" | "false" | "0" => vec![false],
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        "both" => vec![false, true],
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        _ => {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            eprintln!(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                "Invalid {} value '{}', using default '{}'",
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                var_name, value, default
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            );
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            parse_yes_no_both(var_name, default)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        }
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    }
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Get durable write settings from environment.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
fn get_durable_write_options() -> Vec<bool> {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    parse_yes_no_both("DURABLE_WRITE", "no")
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Get enable_memtable settings from environment. Default `yes` keeps
                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// existing benchmark behavior; `no` runs WAL-only mode; `both` runs both
                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// modes side-by-side for comparison.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
fn get_enable_memtable_options() -> Vec<bool> {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    parse_yes_no_both("ENABLE_MEMTABLE", "yes")
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Get max WAL buffer size from environment or use default.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
fn get_max_wal_buffer_size() -> Option<usize> {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    std::env::var("MAX_WAL_BUFFER_SIZE")
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .ok()
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .and_then(|s| s.parse().ok())
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Get max flush interval from environment or use default.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
fn get_max_flush_interval() -> Option<Option<Duration>> {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    std::env::var("MAX_FLUSH_INTERVAL_MS").ok().map(|s| {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        let ms: u64 = s.parse().unwrap_or(0);
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        if ms == 0 {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            None
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        } else {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            Some(Duration::from_millis(ms))
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        }
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    })
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Get max memtable size from environment or use default.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
fn get_max_memtable_size() -> Option<usize> {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    std::env::var("MAX_MEMTABLE_SIZE")
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .ok()
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .and_then(|s| s.parse().ok())
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Default vector dimension for benchmarks.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
const DEFAULT_VECTOR_DIM: i32 = 512;
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Get vector dimension from environment or use default.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
fn get_vector_dim() -> i32 {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    std::env::var("VECTOR_DIM")
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .ok()
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .and_then(|s| s.parse().ok())
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .unwrap_or(DEFAULT_VECTOR_DIM)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Parse MEMWAL_MAINTAINED_INDEXES environment variable.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Returns list of index names to maintain in MemWAL.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Use "none" to disable indexes entirely.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Default: "id_btree"
                                    delete_flushed_wal: default_config.delete_flushed_wal,
fn get_maintained_indexes() -> Vec<String> {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let value =
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        std::env::var("MEMWAL_MAINTAINED_INDEXES").unwrap_or_else(|_| "id_btree".to_string());
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    if value.to_lowercase() == "none" {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        return vec![];
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    }
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    value
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .split(',')
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .map(|s| s.trim().to_string())
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .filter(|s| !s.is_empty())
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .collect()
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Get sample size from environment or use default.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Minimum is 10 (Criterion requirement).
                                    delete_flushed_wal: default_config.delete_flushed_wal,
fn get_sample_size() -> usize {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    std::env::var("SAMPLE_SIZE")
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .ok()
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .and_then(|s| s.parse().ok())
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .unwrap_or(10)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .max(10)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Format bytes in human-readable form.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
fn format_bytes(bytes: u64) -> String {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    if bytes >= 1024 * 1024 * 1024 {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    } else if bytes >= 1024 * 1024 {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    } else if bytes >= 1024 {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        format!("{:.2} KB", bytes as f64 / 1024.0)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    } else {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        format!("{} B", bytes)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    }
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Format throughput in human-readable form (bytes/sec).
                                    delete_flushed_wal: default_config.delete_flushed_wal,
fn format_throughput(bytes_per_sec: f64) -> String {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    if bytes_per_sec >= 1024.0 * 1024.0 * 1024.0 {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        format!("{:.2} GB/s", bytes_per_sec / (1024.0 * 1024.0 * 1024.0))
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    } else if bytes_per_sec >= 1024.0 * 1024.0 {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        format!("{:.2} MB/s", bytes_per_sec / (1024.0 * 1024.0))
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    } else if bytes_per_sec >= 1024.0 {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        format!("{:.2} KB/s", bytes_per_sec / 1024.0)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    } else {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        format!("{:.0} B/s", bytes_per_sec)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    }
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Estimate the size of a single row in bytes.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
///
                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Schema: id (Int64) + vector (Float32 * dim) + text (Utf8, ~70 bytes avg)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
fn estimate_row_size_bytes(vector_dim: i32) -> usize {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    const ID_SIZE: usize = 8; // Int64
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    const AVG_TEXT_SIZE: usize = 70; // Average text length including " (row N)"
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let vector_size = 4 * vector_dim as usize; // Float32 * dim
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    ID_SIZE + vector_size + AVG_TEXT_SIZE
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Create test schema for benchmarks.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
///
                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Schema:
                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// - id: Int64 (primary key, for BTree index)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// - vector: FixedSizeList<Float32>[dim] (for IVF-PQ vector index)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// - text: Utf8 (for FTS inverted index)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
fn create_test_schema(vector_dim: i32) -> Arc<ArrowSchema> {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    use std::collections::HashMap;
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    // Create id field with primary key metadata
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let mut id_metadata = HashMap::new();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    id_metadata.insert(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        "lance-schema:unenforced-primary-key".to_string(),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        "true".to_string(),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    );
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let id_field = Field::new("id", DataType::Int64, false).with_metadata(id_metadata);
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    Arc::new(ArrowSchema::new(vec![
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        id_field,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        Field::new(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            "vector",
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            DataType::FixedSizeList(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                Arc::new(Field::new("item", DataType::Float32, true)),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                vector_dim,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            ),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            true,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        ),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        Field::new("text", DataType::Utf8, true),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    ]))
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Sample text snippets for FTS benchmarking.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
const SAMPLE_TEXTS: &[&str] = &[
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    "The quick brown fox jumps over the lazy dog",
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    "Machine learning models require large datasets for training",
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    "Vector databases enable semantic search capabilities",
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    "Rust provides memory safety without garbage collection",
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    "Cloud native applications scale horizontally",
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    "Data lakehouse combines warehouse and lake benefits",
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    "Embeddings capture semantic meaning in vector space",
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    "Columnar storage optimizes analytical query performance",
                                    delete_flushed_wal: default_config.delete_flushed_wal,
];
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Create a test batch with the given parameters.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
fn create_test_batch(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    schema: &ArrowSchema,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    start_id: i64,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    num_rows: usize,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    vector_dim: i32,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
) -> RecordBatch {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    // Generate random vectors (deterministic based on row id for reproducibility)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let vectors: Vec<f32> = (0..num_rows)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .flat_map(|i| {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            let seed = (start_id as usize + i) as f32;
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            (0..vector_dim as usize).map(move |d| (seed * 0.1 + d as f32 * 0.01).sin())
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        })
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .collect();
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let vector_array =
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        FixedSizeListArray::try_new_from_values(Float32Array::from(vectors), vector_dim).unwrap();
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    // Generate text content
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let texts: Vec<String> = (0..num_rows)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .map(|i| {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            let base_text = SAMPLE_TEXTS[(start_id as usize + i) % SAMPLE_TEXTS.len()];
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            format!("{} (row {})", base_text, start_id as usize + i)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        })
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .collect();
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    RecordBatch::try_new(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        Arc::new(schema.clone()),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        vec![
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            Arc::new(Int64Array::from_iter_values(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                start_id..start_id + num_rows as i64,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            )),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            Arc::new(vector_array),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            Arc::new(StringArray::from_iter_values(texts)),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        ],
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    )
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    .unwrap()
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Number of rows to create in base dataset for index training.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
const BASE_DATASET_ROWS: usize = 1000;
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Get or create dataset prefix directory.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Uses DATASET_PREFIX environment variable if set, otherwise creates a temporary directory.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
fn get_dataset_prefix() -> String {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    std::env::var("DATASET_PREFIX").unwrap_or_else(|_| {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        let temp_dir = std::env::temp_dir().join(format!("lance_bench_{}", Uuid::new_v4()));
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        std::fs::create_dir_all(&temp_dir).expect("Failed to create temp directory");
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        temp_dir.to_string_lossy().to_string()
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    })
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Create a Lance dataset with indexes and MemWAL initialized.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Uses DATASET_PREFIX environment variable if set, otherwise uses a temporary directory.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Creates base table indexes (id_btree, text_fts, vector_ivfpq) and initializes MemWAL with specified indexes.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
async fn create_dataset(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    schema: &ArrowSchema,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    name_prefix: &str,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    vector_dim: i32,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    maintained_indexes: &[String],
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    dataset_prefix: &str,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
) -> Dataset {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    use lance_index::scalar::InvertedIndexParams;
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let prefix = dataset_prefix;
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    // Use short random suffix (8 chars) instead of full UUID
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let short_id = &Uuid::new_v4().to_string()[..8];
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let uri = format!(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        "{}/{}_{}",
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        prefix.trim_end_matches('/'),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        name_prefix,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        short_id
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    );
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    println!("Creating dataset at {} with indexes...", uri);
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let start = Instant::now();
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    // Create initial dataset with 1000 rows for index training
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let initial_batch = create_test_batch(schema, 0, BASE_DATASET_ROWS, vector_dim);
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let batches = RecordBatchIterator::new([Ok(initial_batch)], Arc::new(schema.clone()));
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let write_params = WriteParams {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        data_storage_version: Some(lance_file::version::LanceFileVersion::V2_2),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        ..Default::default()
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    };
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let mut dataset = Dataset::write(batches, &uri, Some(write_params))
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .await
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .expect("Failed to create dataset");
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    // Create BTree index on id column
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let scalar_params = ScalarIndexParams::default();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    dataset
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .create_index(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            &["id"],
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            IndexType::BTree,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            Some("id_btree".to_string()),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            &scalar_params,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            false,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        )
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .await
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .expect("Failed to create BTree index");
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    // Create FTS index on text column
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let fts_params = InvertedIndexParams::default();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    dataset
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .create_index(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            &["text"],
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            IndexType::Inverted,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            Some("text_fts".to_string()),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            &fts_params,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            false,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        )
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .await
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .expect("Failed to create FTS index");
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    // Create IVF-PQ vector index on vector column
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    // Use small nlist for the small training dataset
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let ivf_params = IvfBuildParams::new(16); // 16 partitions for 1000 rows
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let pq_params = PQBuildParams::new(16, 8); // 16 sub-vectors, 8 bits
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let vector_params =
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        VectorIndexParams::with_ivf_pq_params(DistanceType::L2, ivf_params, pq_params);
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    dataset
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .create_index(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            &["vector"],
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            IndexType::IvfPq,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            Some("vector_ivfpq".to_string()),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            &vector_params,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            false,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        )
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .await
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .expect("Failed to create IVF-PQ index");
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    // Initialize MemWAL with specified maintained indexes
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    dataset
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .initialize_mem_wal()
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .maintained_indexes(maintained_indexes.to_vec())
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .execute()
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .await
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .expect("Failed to initialize MemWAL");
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    println!(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        "Dataset created in {:?} at {}",
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        start.elapsed(),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        dataset.uri()
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    );
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    dataset
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Get storage label from dataset prefix (e.g. "s3" or "local").
                                    delete_flushed_wal: default_config.delete_flushed_wal,
fn get_storage_label(prefix: &str) -> &'static str {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    if prefix.starts_with("s3://") {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        "s3"
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    } else if prefix.starts_with("gs://") {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        "gcs"
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    } else if prefix.starts_with("az://") {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        "azure"
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    } else {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        "local"
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    }
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Build benchmark label from config options.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
fn build_label(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    num_batches: usize,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    batch_size: usize,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    durable: bool,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    enable_memtable: bool,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    storage: &str,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
) -> String {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let durable_str = if durable { "durable" } else { "nondurable" };
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let mode_str = if enable_memtable {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        "memtable"
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    } else {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        "wal_only"
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    };
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    format!(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        "{}x{} {} {} ({})",
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        num_batches, batch_size, mode_str, durable_str, storage
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    )
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Build dataset name prefix from config options.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
fn build_name_prefix(durable: bool, enable_memtable: bool) -> String {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let d = if durable { "d" } else { "nd" };
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let m = if enable_memtable { "mt" } else { "wo" };
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    format!("{}_{}", m, d)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
/// Benchmark Lance MemWAL write throughput.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
fn bench_lance_memwal_write(c: &mut Criterion) {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    // Initialize log crate output (for informational logs in mem_wal modules)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let _ = env_logger::try_init();
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    // Initialize tracing subscriber (for stats summary logs)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let _ = tracing_subscriber::fmt()
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .try_init();
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let dataset_prefix = get_dataset_prefix();
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let rt = tokio::runtime::Runtime::new().unwrap();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let batch_size = get_batch_size();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let num_batches = get_num_batches();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let vector_dim = get_vector_dim();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let schema = create_test_schema(vector_dim);
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let storage_label = get_storage_label(&dataset_prefix);
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let maintained_indexes = get_maintained_indexes();
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let durable_options = get_durable_write_options();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let enable_memtable_options = get_enable_memtable_options();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let max_wal_buffer_size = get_max_wal_buffer_size();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let max_flush_interval = get_max_flush_interval();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let max_memtable_size = get_max_memtable_size();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let sample_size = get_sample_size();
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    // Calculate total data size for throughput measurement
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let row_size_bytes = estimate_row_size_bytes(vector_dim);
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let total_rows = batch_size * num_batches;
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let total_bytes = (total_rows * row_size_bytes) as u64;
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    // Get effective config values for display
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let default_config = ShardWriterConfig::default();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let effective_wal_buffer = max_wal_buffer_size.unwrap_or(default_config.max_wal_buffer_size);
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let effective_flush_interval =
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        max_flush_interval.unwrap_or(default_config.max_wal_flush_interval);
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let effective_memtable_size = max_memtable_size.unwrap_or(default_config.max_memtable_size);
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    // Print test setup summary
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    println!("=== MemWAL Write Benchmark Setup ===");
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    println!("Storage: {}", dataset_prefix);
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    println!(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        "Schema: id (Int64), vector (Float32x{}), text (Utf8)",
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        vector_dim
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    );
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    println!(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        "Base table: {} rows with indexes (id_btree, text_fts, vector_ivfpq)",
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        BASE_DATASET_ROWS
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    );
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    println!(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        "MemWAL indexes: {}",
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        if maintained_indexes.is_empty() {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            "none".to_string()
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        } else {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            maintained_indexes.join(", ")
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        }
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    );
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    println!("Batch size: {} rows", batch_size);
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    println!("Num batches: {}", num_batches);
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    println!("Total rows: {}", total_rows);
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    println!("Row size: {} bytes", row_size_bytes);
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    println!("Total data: {}", format_bytes(total_bytes));
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    println!("WAL buffer: {}", format_bytes(effective_wal_buffer as u64));
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    println!("WAL flush interval: {:?}", effective_flush_interval);
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    println!(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        "MemTable size: {}",
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        format_bytes(effective_memtable_size as u64)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    );
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    println!("Benchmark iterations: {}", sample_size);
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    println!();
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    let mut group = c.benchmark_group("MemWAL Write");
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    group.throughput(Throughput::Bytes(total_bytes));
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    group.sample_size(sample_size);
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    group.warm_up_time(Duration::from_secs(1));
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    // Generate benchmarks for all combinations
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    for &enable_memtable in &enable_memtable_options {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        for &durable in &durable_options {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            let label = build_label(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                num_batches,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                batch_size,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                durable,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                enable_memtable,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                storage_label,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            );
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            let name_prefix = build_name_prefix(durable, enable_memtable);
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
            // WAL-only mode never uses indexes; force the dataset
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            // setup to skip the MemWAL index list.
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            let effective_indexes: Vec<String> = if enable_memtable {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                maintained_indexes.clone()
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            } else {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                Vec::new()
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            };
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
            // Create dataset ONCE before benchmark iterations
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            // Each iteration will use a different shard on the same dataset
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            let dataset = rt.block_on(create_dataset(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                &schema,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                &name_prefix,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                vector_dim,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                &effective_indexes,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                &dataset_prefix,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            ));
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            let dataset_uri = dataset.uri().to_string();
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
            // Pre-generate all batches before timing (outside iter_custom)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            let batches: Arc<Vec<RecordBatch>> = Arc::new(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                (0..num_batches)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                    .map(|i| {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                        create_test_batch(&schema, (i * batch_size) as i64, batch_size, vector_dim)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                    })
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                    .collect(),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            );
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
            println!("Running: {}", label);
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
            // Track if we've printed stats (only print once across all samples)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            let stats_printed = Arc::new(AtomicBool::new(false));
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
            group.bench_with_input(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                BenchmarkId::new("Lance MemWAL", &label),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                &(batch_size, num_batches, durable, row_size_bytes),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                |b, &(_batch_size, _num_batches, durable, row_size_bytes)| {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                    let dataset_uri = dataset_uri.clone();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                    let batches = batches.clone();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                    let stats_printed = stats_printed.clone();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                    b.to_async(&rt).iter_custom(|iters| {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                        let dataset_uri = dataset_uri.clone();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                        let batches = batches.clone();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                        let stats_printed = stats_printed.clone();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                        async move {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                            let mut total_duration = Duration::ZERO;
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
                            for iter in 0..iters {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                // Re-open dataset (cheap operation)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                let dataset = Dataset::open(&dataset_uri).await.unwrap();
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                // Create a NEW shard for each iteration
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                let shard_id = Uuid::new_v4();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                let writer = dataset
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                    .mem_wal_writer_builder(shard_id)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                    .with_durable_write(durable)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                    .with_enable_memtable(enable_memtable)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                    .with_options(WriterOptions {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                        max_wal_buffer_size,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                        max_wal_flush_interval: max_flush_interval,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                        max_memtable_size,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                        ..Default::default()
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                    })
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                    .open()
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                    .await
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                    .unwrap();
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                // Time writes (excluding close to measure pure put throughput)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                let start = Instant::now();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                for batch in batches.iter() {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                    writer.put(vec![batch.clone()]).await.unwrap();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                }
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                let put_duration = start.elapsed();
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                // Close writer (includes final WAL flush) - measured separately
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                let close_start = Instant::now();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                let stats_handle = writer.stats_handle();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                writer.close().await.unwrap();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                let close_duration = close_start.elapsed();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                // Get stats after close to include all WAL flushes
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                let stats = stats_handle.snapshot();
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                total_duration += put_duration + close_duration;
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                // Report stats once (first iteration of first sample only)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                if iter == 0 && !stats_printed.swap(true, Ordering::SeqCst) {
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                    let rows_per_sec = stats.put_throughput();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                    let bytes_per_sec = rows_per_sec * row_size_bytes as f64;
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                    println!(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                        "  Stats: puts={} ({:.0} rows/s, {}) | avg {:?}",
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                        stats.put_count,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                        rows_per_sec,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                        format_throughput(bytes_per_sec),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                        stats.avg_put_latency().unwrap_or_default(),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                    );
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                    println!(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                        "  WAL flushes: {} ({}) | MemTable flushes: {} ({} rows)",
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                        stats.wal_flush_count,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                        format_bytes(stats.wal_flush_bytes),
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                        stats.memtable_flush_count,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                        stats.memtable_flush_rows,
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                    );
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                    println!("  Close time: {:?}", close_duration);
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                                }
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                            }
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
                            total_duration
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                        }
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                    })
                                    delete_flushed_wal: default_config.delete_flushed_wal,
                },
                                    delete_flushed_wal: default_config.delete_flushed_wal,
            );
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        }
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    }
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
    group.finish();
                                    delete_flushed_wal: default_config.delete_flushed_wal,
}
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
#[cfg(target_os = "linux")]
                                    delete_flushed_wal: default_config.delete_flushed_wal,
criterion_group!(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    name = benches;
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    config = Criterion::default()
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .significance_level(0.05)
                                    delete_flushed_wal: default_config.delete_flushed_wal,
        .with_profiler(PProfProfiler::new(100, Output::Flamegraph(None)));
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    targets = bench_lance_memwal_write
                                    delete_flushed_wal: default_config.delete_flushed_wal,
);
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
#[cfg(not(target_os = "linux"))]
                                    delete_flushed_wal: default_config.delete_flushed_wal,
criterion_group!(
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    name = benches;
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    config = Criterion::default().significance_level(0.05);
                                    delete_flushed_wal: default_config.delete_flushed_wal,
    targets = bench_lance_memwal_write
                                    delete_flushed_wal: default_config.delete_flushed_wal,
);
                                    delete_flushed_wal: default_config.delete_flushed_wal,

                                    delete_flushed_wal: default_config.delete_flushed_wal,
criterion_main!(benches);
                                    delete_flushed_wal: default_config.delete_flushed_wal,
