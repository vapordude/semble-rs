use parser_ast::chunker::{AstChunker, Chunker};

#[test]
fn test_ast_chunker() {
    let source_code = r#"
        /// A test function
        fn test_function() {
            println!("Hello world");
        }

        struct TestStruct {
            field: i32,
        }
    "#;

    let chunker = AstChunker::new(1000); // large enough
    let chunks = chunker.chunk(source_code);

    assert_eq!(chunks.len(), 2);
    assert_eq!(chunks[0].node_type, "function_item");
    assert_eq!(chunks[1].node_type, "struct_item");
}
