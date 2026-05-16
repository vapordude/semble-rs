use ndarray::{Array1, Array2};

#[derive(Debug)]
pub struct DenseIndex {
    pub vectors: Array2<f32>,
}

impl DenseIndex {
    pub fn new(vectors: Array2<f32>) -> Self {
        Self { vectors }
    }

    pub fn search(&self, query_vector: Array1<f32>) -> Vec<f32> {
        // Compute cosine similarity between query and all documents
        let mut scores = Vec::with_capacity(self.vectors.nrows());

        // Simple dot product for now, assuming normalized vectors
        for row in self.vectors.rows() {
            let mut dot_product = 0.0;
            for (a, b) in row.iter().zip(query_vector.iter()) {
                dot_product += a * b;
            }
            scores.push(dot_product);
        }

        scores
    }
}
