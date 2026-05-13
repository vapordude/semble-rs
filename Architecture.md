# Architecture: Semble-Rust

## 1. Overview
`semble-rs` is a high-performance, 100% Rust implementation of the Semble architecture. It is designed to provide sub-millisecond local retrieval on large codebases (>100k LoC) using a hybrid retrieval engine (BM25 + Semantic embeddings) and code-aware chunking.

## 2. Workspace Structure
The project is organized into a multi-crate workspace:
- `parser-ast`: Handles code parsing, AST generation, and code-aware chunking.
- `core-index`: Contains the hybrid retrieval engine (BM25, Model2Vec, ranking heuristics).
- `cli-mcp`: Implements the Model Context Protocol (MCP) server for integration with other agents.

## 3. The Parser/AST Layer (`parser-ast`)
### 3.1 Code-Aware Chunking (AST-Traversal Logic)
- **Engine**: Uses `tree-sitter` for robust AST generation.
- **Traversal Strategy**: The `Chunker` trait implements a stateful tree traversal.
  - **Node identification**: It identifies semantic blocks like functions, structs, impl blocks, and classes.
  - **Context preservation**: It traverses upwards to ensure decorators, docstrings, and function signatures are attached to their respective bodies.
  - **Scope bounds**: Instead of arbitrary character limits, chunks are bounded by logical scopes. If a scope exceeds the max chunk size, it employs a sub-chunking strategy (e.g., splitting by statement) while prepending the parent context (e.g., the function signature).

## 4. The Core Retrieval Layer (`core-index`)
### 4.1 Hybrid Retrieval
- **Lexical (BM25)**: A zero-alloc BM25 inverted index. Utilizes `memmap2` to memory-map the index to disk, ensuring instant startup times without loading the full index into RAM.
- **Semantic (Model2Vec)**: A static embedding projection. Loads `potion-code-16M` model weights via `safetensors`. We apply SIMD intrinsics (using `std::simd` or `packed_simd`) to perform high-speed linear algebra projections.
- **Quantization**: Embedding weights use 4-bit (or 1.58-bit ternary) quantization to minimize the binary footprint and maximize memory bandwidth.

### 4.2 Heuristic Ranking Engine
- **Definition Boosts**: AST nodes corresponding to definitions (`struct`, `impl`, `fn`, `class`, `def`) boost the score of their respective chunks.
- **File Coherence**: When merging lexical and semantic results, if multiple high-scoring chunks originate from the same source file, their scores are boosted (sibling coherence).

## 5. The MCP Layer (`cli-mcp`)
- **Server**: Asynchronous architecture built on `tokio`.
- **Protocol**: Exposes indexing and retrieval over Model Context Protocol, providing standard JSON-RPC endpoints for agentic consumption.

## 6. Benchmarking
- A `criterion.rs` benchmark suite will measure indexing throughput (bytes/ns) and retrieval latency (ms) to ensure strict adherence to the performance target.
