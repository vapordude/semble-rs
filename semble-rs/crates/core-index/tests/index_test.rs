use core_index::ranking::{ChunkMetadata, RankingEngine};
use core_index::bm25::Bm25Result;
use core_index::semantic::SemanticResult;

#[test]
fn test_ranking_engine() {
    let metadata = vec![
        ChunkMetadata { chunk_id: 1, file_path: "src/main.rs".to_string(), node_type: "function_item".to_string() },
        ChunkMetadata { chunk_id: 2, file_path: "src/utils.rs".to_string(), node_type: "statement".to_string() },
        ChunkMetadata { chunk_id: 3, file_path: "src/main.rs".to_string(), node_type: "struct_item".to_string() },
    ];

    let engine = RankingEngine::new(metadata);

    let lexical = vec![
        Bm25Result { chunk_id: 1, score: 1.0 },
        Bm25Result { chunk_id: 2, score: 1.0 },
        Bm25Result { chunk_id: 3, score: 1.0 },
    ];

    let semantic = vec![
        SemanticResult { chunk_id: 1, score: 0.5 },
        SemanticResult { chunk_id: 2, score: 0.5 },
        SemanticResult { chunk_id: 3, score: 0.5 },
    ];

    let results = engine.merge_and_rank(lexical, semantic);

    assert_eq!(results.len(), 3);

    // Chunk 1 and 3 should have higher scores than 2 because they are definitions and share file context
    assert!(results[0].0 == 1 || results[0].0 == 3);
    assert!(results[1].0 == 1 || results[1].0 == 3);
    assert_eq!(results[2].0, 2);
}
