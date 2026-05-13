use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use parser_ast::chunker::{AstChunker, Chunker};
use std::time::Duration;

fn bench_indexing(c: &mut Criterion) {
    let mut group = c.benchmark_group("indexing_throughput");

    let source_code = r#"
        /// A test function
        fn test_function() {
            println!("Hello world");
        }

        struct TestStruct {
            field: i32,
        }
    "#.repeat(100); // Create a moderately sized chunk

    let data_size_bytes = source_code.len() as u64;
    group.throughput(Throughput::Bytes(data_size_bytes));

    let chunker = AstChunker::new(1000);

    group.bench_function("index_codebase", |b| {
        b.iter(|| {
            chunker.chunk(&source_code);
        })
    });
    group.finish();
}

criterion_group!(benches, bench_indexing);
criterion_main!(benches);
