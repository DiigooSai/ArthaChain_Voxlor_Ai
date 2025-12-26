//! Voxlor Performance Benchmarks
//! 
//! Baseline measurements for future comparison.
//! Run with: cargo bench

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use std::sync::Arc;
use tempfile::tempdir;

use voxlor_runtime::inference::NdarrayModel;
use voxlor_runtime::svdb::SvdbManager;
use voxlor_runtime::tokenizer::BpeTokenizer;
use voxlor_runtime::traits::{MemoryProvider, Vector};
use voxlor_runtime::cognitive::Core;

/// Benchmark cold start latency
fn bench_cold_start(c: &mut Criterion) {
    let model_path = "../ai-models/reasoning_model.safetensors";
    
    c.bench_function("cold_start_model_load", |b| {
        b.iter(|| {
            let _ = NdarrayModel::load(black_box(model_path));
        });
    });
    
    c.bench_function("cold_start_tokenizer", |b| {
        b.iter(|| {
            let _ = BpeTokenizer::new_basic();
        });
    });
    
    c.bench_function("cold_start_svdb", |b| {
        b.iter(|| {
            let dir = tempdir().unwrap();
            let _ = SvdbManager::new(dir.path().to_str().unwrap());
        });
    });
}

/// Benchmark inference latency
fn bench_inference(c: &mut Criterion) {
    let model = NdarrayModel::load("../ai-models/reasoning_model.safetensors").unwrap();
    let input = serde_json::json!({"text": "Hello world"});
    
    c.bench_function("inference_single", |b| {
        b.iter(|| {
            let _ = model.infer(black_box(input.clone()));
        });
    });
}

/// Benchmark tokenizer
fn bench_tokenizer(c: &mut Criterion) {
    let tokenizer = BpeTokenizer::new_basic();
    let texts = vec![
        "Hello",
        "Hello, world!",
        "The quick brown fox jumps over the lazy dog.",
        "This is a longer text that should take more time to tokenize. It contains multiple sentences and various punctuation marks!",
    ];
    
    let mut group = c.benchmark_group("tokenizer_encode");
    for (i, text) in texts.iter().enumerate() {
        group.bench_with_input(BenchmarkId::new("length", text.len()), text, |b, t| {
            b.iter(|| tokenizer.encode(black_box(t)));
        });
    }
    group.finish();
}

/// Benchmark memory lookup
fn bench_memory(c: &mut Criterion) {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let dir = tempdir().unwrap();
    let db = SvdbManager::new(dir.path().to_str().unwrap()).unwrap();
    
    // Pre-populate with some data
    rt.block_on(async {
        for i in 0..100 {
            let _ = db.store(
                format!("data_{}", i).as_bytes(),
                serde_json::json!({"index": i})
            ).await;
        }
    });
    
    c.bench_function("memory_store", |b| {
        b.iter(|| {
            rt.block_on(async {
                let _ = db.store(
                    black_box(b"test data"),
                    black_box(serde_json::json!({"type": "test"}))
                ).await;
            });
        });
    });
}

/// Benchmark cognitive core
fn bench_cognitive(c: &mut Criterion) {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let dir = tempdir().unwrap();
    let db = Arc::new(SvdbManager::new(dir.path().to_str().unwrap()).unwrap());
    let model = Arc::new(NdarrayModel::load("../ai-models/reasoning_model.safetensors").unwrap());
    let embed = Arc::new(NdarrayModel::load("../ai-models/reasoning_model.safetensors").unwrap());
    
    let core = Core::new(db, model, embed);
    
    c.bench_function("cognitive_think", |b| {
        b.iter(|| {
            rt.block_on(async {
                let _ = core.think(black_box("Hello".to_string())).await;
            });
        });
    });
}

criterion_group!(
    benches,
    bench_cold_start,
    bench_inference,
    bench_tokenizer,
    bench_memory,
    bench_cognitive,
);

criterion_main!(benches);
