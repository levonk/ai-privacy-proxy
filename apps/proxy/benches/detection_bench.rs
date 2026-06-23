use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use ai_privacy_proxy::detection::{
    ConfidenceFilter, DetectionEngine, PIIEntity, Postprocessor, Preprocessor,
};
use ai_privacy_proxy::detection::types::PIIType;
use ai_privacy_proxy::model::inference::ModelInference;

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

criterion_group!(
    benches,
    bench_preprocessing,
    bench_confidence_filtering,
    bench_postprocessing,
    bench_detection_engine
);
criterion_main!(benches);
