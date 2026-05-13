use crate::bm25::Bm25Result;
use crate::semantic::SemanticResult;
use std::collections::HashMap;

/// Metadata for a chunk used in ranking heuristics.
pub struct ChunkMetadata {
    pub chunk_id: usize,
    pub file_path: String,
    pub node_type: String,
}

pub struct RankingEngine {
    chunk_metadata: HashMap<usize, ChunkMetadata>,
}

impl RankingEngine {
    pub fn new(metadata: Vec<ChunkMetadata>) -> Self {
        let mut chunk_metadata = HashMap::new();
        for meta in metadata {
            chunk_metadata.insert(meta.chunk_id, meta);
        }
        Self { chunk_metadata }
    }

    /// Merges lexical and semantic scores, applying Definition Boosts and File Coherence.
    pub fn merge_and_rank(
        &self,
        lexical_results: Vec<Bm25Result>,
        semantic_results: Vec<SemanticResult>,
    ) -> Vec<(usize, f32)> {
        let mut combined_scores: HashMap<usize, f32> = HashMap::new();

        // Merge lexical scores
        for res in lexical_results {
            *combined_scores.entry(res.chunk_id).or_insert(0.0) += res.score;
        }

        // Merge semantic scores
        for res in semantic_results {
            // Give semantic scores a configurable weight, assuming 1.0 for now
            *combined_scores.entry(res.chunk_id).or_insert(0.0) += res.score;
        }

        // Heuristic 1: Definition Boosts
        for (chunk_id, score) in combined_scores.iter_mut() {
            if let Some(meta) = self.chunk_metadata.get(chunk_id) {
                if matches!(
                    meta.node_type.as_str(),
                    "struct_item" | "impl_item" | "function_item" | "class_definition" | "function_definition"
                ) {
                    *score *= 1.2; // 20% boost for definitions
                }
            }
        }

        // Heuristic 2: File Coherence
        let mut file_scores: HashMap<&str, f32> = HashMap::new();
        for (&chunk_id, &score) in &combined_scores {
            if let Some(meta) = self.chunk_metadata.get(&chunk_id) {
                *file_scores.entry(meta.file_path.as_str()).or_insert(0.0) += score;
            }
        }

        // Boost chunks from files that have high overall coherence/relevance
        for (chunk_id, score) in combined_scores.iter_mut() {
            if let Some(meta) = self.chunk_metadata.get(chunk_id) {
                if let Some(&file_score) = file_scores.get(meta.file_path.as_str()) {
                    // Simple coherence boost: add a log-scaled portion of the file's total score
                    *score += file_score.ln_1p() * 0.1;
                }
            }
        }

        let mut final_results: Vec<(usize, f32)> = combined_scores.into_iter().collect();
        // Sort descending by score
        final_results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        final_results
    }
}
