use rayon::prelude::*;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Bm25 {
    pub document_count: usize,
    pub doc_lengths: Vec<usize>,
    pub average_doc_length: f64,
    pub term_frequencies: Vec<HashMap<String, usize>>,
    pub document_frequencies: HashMap<String, usize>,
    pub k1: f64,
    pub b: f64,
}

impl Bm25 {
    pub fn new(k1: f64, b: f64) -> Self {
        Self {
            document_count: 0,
            doc_lengths: Vec::new(),
            average_doc_length: 0.0,
            term_frequencies: Vec::new(),
            document_frequencies: HashMap::new(),
            k1,
            b,
        }
    }

    pub fn fit(&mut self, corpus: &[Vec<String>]) {
        self.document_count = corpus.len();
        self.doc_lengths = corpus.iter().map(|doc| doc.len()).collect();
        self.average_doc_length =
            self.doc_lengths.iter().sum::<usize>() as f64 / self.document_count as f64;

        for doc in corpus {
            let mut frequencies = HashMap::new();
            for term in doc {
                *frequencies.entry(term.clone()).or_insert(0) += 1;
            }
            self.term_frequencies.push(frequencies.clone());

            for term in frequencies.keys() {
                *self.document_frequencies.entry(term.clone()).or_insert(0) += 1;
            }
        }
    }

    pub fn score(&self, query: &[String]) -> Vec<f64> {
        let mut scores = vec![0.0; self.document_count];

        for term in query {
            if let Some(&doc_freq) = self.document_frequencies.get(term) {
                let idf = ((self.document_count as f64 - doc_freq as f64 + 0.5)
                    / (doc_freq as f64 + 0.5)
                    + 1.0)
                    .ln();

                for (doc_id, term_freqs) in self.term_frequencies.iter().enumerate() {
                    if let Some(&term_freq) = term_freqs.get(term) {
                        let doc_len = self.doc_lengths[doc_id] as f64;
                        let numerator = term_freq as f64 * (self.k1 + 1.0);
                        let denominator = term_freq as f64
                            + self.k1 * (1.0 - self.b + self.b * doc_len / self.average_doc_length);
                        scores[doc_id] += idf * (numerator / denominator);
                    }
                }
            }
        }

        scores
    }
}
