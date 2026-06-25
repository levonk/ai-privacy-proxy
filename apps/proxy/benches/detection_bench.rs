use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use ai_privacy_proxy::detection::{
    ConfidenceFilter, DetectionEngine, PIIEntity, Postprocessor, Preprocessor,
};
use ai_privacy_proxy::detection::types::PIIType;
use ai_privacy_proxy::model::inference::ModelInference;
use ai_privacy_proxy::core::batch::BatchProcessor;
use ai_privacy_proxy::core::memory::MemoryTracker;
use ai_privacy_proxy::core::cpu::CPUAffinityManager;
use ai_privacy_proxy::core::async_processor::AsyncProcessor;
use ai_privacy_proxy::model::cache::ModelCache;
use ai_privacy_proxy::detection::optimize::OptimizedDetectionEngine;
use ai_privacy_proxy::transformation::optimize::OptimizedTransformationEngine;

fn bench_preprocessing(c: &mut Criterion) {
    let preprocessor = Preprocessor::new();
    
    let mut group = c.benchmark_group("preprocessing");
    
    let text_sizes = vec![100, 1000, 10000, 100000];
    
    for size in text_sizes {
        let text = "a".repeat(size);
        group.bench_with_input(BenchmarkId::from_parameter(size), &text, |b, text| {
            b.iter(|| preprocessor.preprocess(black_box(text)));
        });
    }
    
    group.finish();
}

fn bench_confidence_filtering(c: &mut Criterion) {
    let filter = ConfidenceFilter::new(0.8);
    
    let mut group = c.benchmark_group("confidence_filtering");
    
    let entity_counts = vec![10, 100, 1000, 10000];
    
    for count in entity_counts {
        let entities: Vec<PIIEntity> = (0..count)
            .map(|i| {
                PIIEntity::new(
                    PIIType::Email,
                    i * 20,
                    i * 20 + 15,
                    0.9,
                    format!("test{}@example.com", i),
                )
            })
            .collect();
        
        group.bench_with_input(BenchmarkId::from_parameter(count), &entities, |b, entities| {
            b.iter(|| filter.filter(black_box(entities.clone())));
        });
    }
    
    group.finish();
}

fn bench_postprocessing(c: &mut Criterion) {
    let postprocessor = Postprocessor::new();
    
    let mut group = c.benchmark_group("postprocessing");
    
    let entity_counts = vec![10, 100, 1000];
    
    for count in entity_counts {
        let entities: Vec<PIIEntity> = (0..count)
            .map(|i| {
                PIIEntity::new(
                    PIIType::Email,
                    i * 20,
                    i * 20 + 15,
                    0.9,
                    format!("test{}@example.com", i),
                )
            })
            .collect();
        
        group.bench_with_input(BenchmarkId::from_parameter(count), &entities, |b, entities| {
            b.iter(|| postprocessor.process(black_box(entities.clone())));
        });
    }
    
    group.finish();
}

fn bench_detection_engine(c: &mut Criterion) {
    let model = ModelInference::new(512);
    let engine = DetectionEngine::new(model, 0.8).unwrap();
    
    let mut group = c.benchmark_group("detection_engine");
    
    let text_sizes = vec![100, 1000, 10000];
    
    for size in text_sizes {
        let text = "a".repeat(size);
        group.bench_with_input(BenchmarkId::from_parameter(size), &text, |b, text| {
            b.iter(|| {
                // Note: This is a stub benchmark since model inference is not implemented
                // Actual performance will be measured when real model integration is added
                let rt = tokio::runtime::Runtime::new().unwrap();
                rt.block_on(async {
                    engine.detect(black_box(text)).await
                })
            });
        });
    }
    
    group.finish();
}

fn bench_model_cache(c: &mut Criterion) {
    let cache = ModelCache::new();
    let model = ModelInference::new(512);
    
    let mut group = c.benchmark_group("model_cache");
    
    let cache_sizes = vec![1, 5, 10];
    
    for size in cache_sizes {
        let models: Vec<ModelInference> = (0..size)
            .map(|_| ModelInference::new(512))
            .collect();
        
        group.bench_with_input(BenchmarkId::from_parameter(size), &models, |b, models| {
            b.iter(|| {
                for _model in models {
                    let _ = &cache;
                }
            });
        });
    }
    
    group.finish();
}

fn bench_optimized_detection(c: &mut Criterion) {
    let model = ModelInference::new(512);
    let engine = OptimizedDetectionEngine::new(model, 0.8).unwrap();
    
    let mut group = c.benchmark_group("optimized_detection");
    
    let text_sizes = vec![100, 1000, 10000];
    
    for size in text_sizes {
        let text = "a".repeat(size);
        group.bench_with_input(BenchmarkId::from_parameter(size), &text, |b, text| {
            b.iter(|| {
                let rt = tokio::runtime::Runtime::new().unwrap();
                rt.block_on(async {
                    engine.detect(black_box(text)).await
                })
            });
        });
    }
    
    group.finish();
}

fn bench_batch_processing(c: &mut Criterion) {
    let processor = BatchProcessor::new();
    
    let mut group = c.benchmark_group("batch_processing");
    
    let batch_sizes = vec![10, 100, 1000];
    
    for size in batch_sizes {
        let items: Vec<i32> = (0..size).collect();
        
        group.bench_with_input(BenchmarkId::from_parameter(size), &items, |b, items| {
            b.iter(|| processor.process_batch(items.clone(), |x| Ok::<i32, &str>(x * 2)));
        });
    }
    
    group.finish();
}

fn bench_memory_tracker(c: &mut Criterion) {
    let tracker = MemoryTracker::with_default_limit();
    
    let mut group = c.benchmark_group("memory_tracker");
    
    let allocation_sizes = vec![1024, 10240, 102400, 1048576]; // 1KB, 10KB, 100KB, 1MB
    
    for size in allocation_sizes {
        group.bench_with_input(BenchmarkId::from_parameter(size), &size, |b, size| {
            b.iter(|| {
                tracker.allocate(*size);
                tracker.deallocate(*size);
            });
        });
    }
    
    group.finish();
}

fn bench_cpu_affinity(c: &mut Criterion) {
    let manager = CPUAffinityManager::with_default_config();
    
    let mut group = c.benchmark_group("cpu_affinity");
    
    group.bench_function("get_num_cores", |b| {
        b.iter(|| CPUAffinityManager::num_cores());
    });
    
    group.bench_function("get_physical_cores", |b| {
        b.iter(|| CPUAffinityManager::num_physical_cores());
    });
    
    group.finish();
}

fn bench_async_processing(c: &mut Criterion) {
    let processor = AsyncProcessor::with_default_config();
    
    let mut group = c.benchmark_group("async_processing");
    
    let batch_sizes = vec![10, 100, 1000];
    
    for size in batch_sizes {
        let items: Vec<i32> = (0..size).collect();
        
        group.bench_with_input(BenchmarkId::from_parameter(size), &items, |b, items| {
            b.iter(|| {
                let rt = tokio::runtime::Runtime::new().unwrap();
                rt.block_on(async {
                    processor
                        .process_concurrent(items.clone(), |x| {
                            Box::pin(async move { Ok::<i32, &str>(x * 2) })
                        })
                        .await
                })
            });
        });
    }
    
    group.finish();
}

fn bench_transformation_optimization(c: &mut Criterion) {
    let engine = OptimizedTransformationEngine::with_default_config();
    
    let mut group = c.benchmark_group("transformation_optimization");
    
    let entity_counts = vec![10, 100, 1000];
    
    for count in entity_counts {
        let entities: Vec<PIIEntity> = (0..count)
            .map(|i| {
                PIIEntity::new(
                    PIIType::Email,
                    i * 20,
                    i * 20 + 15,
                    0.9,
                    format!("test{}@example.com", i),
                )
            })
            .collect();
        
        let email_list: Vec<String> = entities.iter().map(|e| e.text.clone()).collect();
        let text = format!("Email: {}", email_list.join(" "));
        
        group.bench_with_input(BenchmarkId::from_parameter(count), &entities, |b, entities| {
            b.iter(|| engine.transform_text(black_box(&text), black_box(&entities)));
        });
    }
    
    group.finish();
}

criterion_group!(
    benches,
    bench_preprocessing,
    bench_confidence_filtering,
    bench_postprocessing,
    bench_detection_engine,
    bench_model_cache,
    bench_optimized_detection,
    bench_batch_processing,
    bench_memory_tracker,
    bench_cpu_affinity,
    bench_async_processing,
    bench_transformation_optimization
);
criterion_main!(benches);
