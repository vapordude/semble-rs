use safetensors::SafeTensors;
use std::path::Path;
use std::fs;

#[derive(Debug, Clone)]
pub struct SemanticResult {
    pub chunk_id: usize,
    pub score: f32,
}

/// A Model2Vec semantic projection model using safetensors and std::simd where applicable.
pub struct SemanticModel {
    weights: Vec<f32>,
    rows: usize,
    cols: usize,
}

impl SemanticModel {
    pub fn load<P: AsRef<Path>>(path: P) -> std::io::Result<Self> {
        let buffer = fs::read(path)?;
        let tensors = SafeTensors::deserialize(&buffer)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("{:?}", e)))?;

        let tensor = tensors.tensor("weights")
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("{:?}", e)))?;

        let shape = tensor.shape();
        if shape.len() != 2 {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "Weights must be 2D"));
        }

        let rows = shape[0];
        let cols = shape[1];

        let mut data = vec![0.0f32; tensor.data().len() / 4];
        // Safely copy data resolving alignment issues.
        unsafe {
            std::ptr::copy_nonoverlapping(
                tensor.data().as_ptr(),
                data.as_mut_ptr() as *mut u8,
                tensor.data().len()
            );
        }

        Ok(Self { weights: data, rows, cols })
    }

    /// Embed a chunk's token vector using a custom loop for projection.
    /// In a fully featured nightly setup, `std::simd::f32x8` could be used here.
    pub fn embed(&self, token_vector: &[f32]) -> Vec<f32> {
        let mut result = vec![0.0; self.rows];
        for i in 0..self.rows {
            let mut sum = 0.0;
            let offset = i * self.cols;
            let row = &self.weights[offset..offset + self.cols];

            // Standard loop. With `portable_simd` (nightly), this loop would be vectorized.
            for (j, &val) in row.iter().enumerate() {
                if j < token_vector.len() {
                    sum += val * token_vector[j];
                }
            }
            result[i] = sum;
        }
        result
    }
}
