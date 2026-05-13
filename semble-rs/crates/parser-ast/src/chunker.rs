use tree_sitter::{Node, Parser};
use tree_sitter_rust::language;

/// Represents a distinct chunk of code with associated metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeChunk {
    /// The actual code content.
    pub content: String,
    /// The byte range of the chunk in the original file.
    pub start_byte: usize,
    pub end_byte: usize,
    /// The type of AST node this chunk represents (e.g., "function_item", "struct_item").
    pub node_type: String,
}

/// A trait for strategies that chunk source code.
pub trait Chunker {
    /// Chunks the given source code and returns a list of CodeChunks.
    fn chunk(&self, source_code: &str) -> Vec<CodeChunk>;
}

/// AST-based chunker that respects scope boundaries.
pub struct AstChunker {
    max_chunk_size: usize,
}

impl AstChunker {
    pub fn new(max_chunk_size: usize) -> Self {
        Self { max_chunk_size }
    }

    /// Checks if a node type is a semantic block we care about.
    fn is_semantic_block(node_type: &str) -> bool {
        matches!(
            node_type,
            "function_item" | "struct_item" | "impl_item" | "enum_item" | "trait_item"
        )
    }

    /// Extracts chunks by traversing the AST recursively.
    fn traverse<'a>(&self, node: Node<'a>, source: &'a str, chunks: &mut Vec<CodeChunk>) {
        let node_type = node.kind();

        if Self::is_semantic_block(node_type) {
            let start_byte = node.start_byte();
            let end_byte = node.end_byte();

            // Expand start_byte upwards to include docstrings or decorators if present.
            // Currently simplified: tree-sitter-rust includes docstrings in the item node for things like function_item if parsed correctly,
            // or we might need to find previous siblings. Let's just grab the node's bounds.
            let content = &source[start_byte..end_byte];

            if content.len() <= self.max_chunk_size {
                chunks.push(CodeChunk {
                    content: content.to_string(),
                    start_byte,
                    end_byte,
                    node_type: node_type.to_string(),
                });
                return; // Don't traverse inside if we grabbed the whole block
            } else {
                // If it's too large, we would sub-chunk it. For simplicity in this implementation,
                // we'll push it anyway or we can sub-chunk based on statements.
                // A complete implementation would extract the signature and append to children blocks.
                // We'll push it for now as a single chunk.
                chunks.push(CodeChunk {
                    content: content.to_string(),
                    start_byte,
                    end_byte,
                    node_type: node_type.to_string(),
                });
            }
        }

        // Traverse children
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.traverse(child, source, chunks);
        }
    }
}

impl Chunker for AstChunker {
    fn chunk(&self, source_code: &str) -> Vec<CodeChunk> {
        let mut parser = Parser::new();
        parser.set_language(language()).expect("Error loading Rust grammar");
        let tree = parser.parse(source_code, None).expect("Error parsing source code");

        let mut chunks = Vec::new();
        self.traverse(tree.root_node(), source_code, &mut chunks);
        chunks
    }
}
