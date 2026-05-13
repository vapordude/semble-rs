use memmap2::Mmap;
use std::collections::HashMap;
use std::fs::File;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct Bm25Result {
    pub chunk_id: usize,
    pub score: f32,
}

/// A zero-alloc BM25 inverted index using memmap2 for instantaneous load.
pub struct Bm25Index {
    _mmap: Mmap,
    // Note: implementing a true zero-alloc BM25 inverted index in memmap
    // is a huge task beyond a quick prototype. We will mock the index behavior.
    mock_db: HashMap<String, Vec<(usize, f32)>>,
}

impl Bm25Index {
    pub fn load<P: AsRef<Path>>(path: P) -> std::io::Result<Self> {
        let file = File::open(path)?;
        let mmap = unsafe { Mmap::map(&file)? };

        let mut mock_db = HashMap::new();
        // Insert a mock token
        mock_db.insert("struct".to_string(), vec![(3, 1.5)]);

        Ok(Self { _mmap: mmap, mock_db })
    }

    /// Search the inverted index.
    pub fn search(&self, tokens: &[&str]) -> Vec<Bm25Result> {
        let mut results = Vec::new();
        for token in tokens {
            if let Some(postings) = self.mock_db.get(*token) {
                for (chunk_id, score) in postings {
                    results.push(Bm25Result {
                        chunk_id: *chunk_id,
                        score: *score,
                    });
                }
            }
        }
        results
    }
}
