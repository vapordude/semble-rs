use tree_sitter::{Language, Node, Parser};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkBoundary {
    pub start: usize,
    pub end: usize,
}

pub fn merge_adjacent_chunks(
    chunks: &[ChunkBoundary],
    desired_length: usize,
) -> Vec<ChunkBoundary> {
    if chunks.is_empty() {
        return vec![];
    }

    let mut merged = Vec::new();
    let mut current_start = chunks[0].start;
    let mut current_end = chunks[0].end;
    let mut current_length = current_end - current_start;

    for group in &chunks[1..] {
        let start = group.start;
        let end = group.end;
        let length = end - start;

        if current_length + length > desired_length {
            merged.push(ChunkBoundary {
                start: current_start,
                end: current_end,
            });
            current_start = start;
            current_end = end;
            current_length = length;
            continue;
        }

        current_end = end;
        current_length += length;
    }

    merged.push(ChunkBoundary {
        start: current_start,
        end: current_end,
    });

    merged
}

fn merge_node_inner(node: Node, desired_length: usize) -> Vec<ChunkBoundary> {
    if node.child_count() == 0 {
        return vec![ChunkBoundary {
            start: node.start_byte(),
            end: node.end_byte(),
        }];
    }

    let mut groups = Vec::new();
    let mut index = 0;

    // Convert to a collection for easier indexing similar to python code
    let mut children = Vec::new();
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        children.push(child);
    }

    while index < children.len() {
        let child = children[index];
        let start = child.start_byte();
        let mut end = child.end_byte();
        let mut length = child.end_byte() - child.start_byte();

        index += 1;

        if length > desired_length {
            groups.extend(merge_node_inner(child, desired_length));
            continue;
        }

        while index < children.len() {
            let next_child = children[index];
            let child_length = next_child.end_byte() - next_child.start_byte();

            if length + child_length > desired_length {
                break;
            }

            end = next_child.end_byte();
            length += child_length;
            index += 1;
        }

        groups.push(ChunkBoundary { start, end });
    }

    groups
}

pub fn merge_node(node: Node, desired_length: usize) -> Vec<ChunkBoundary> {
    let raw_chunks = merge_node_inner(node, desired_length);
    merge_adjacent_chunks(&raw_chunks, desired_length)
}

pub fn chunk_lines(text: &str, desired_length: usize) -> Vec<ChunkBoundary> {
    if text.trim().is_empty() {
        return vec![];
    }

    let mut lines_as_groups = Vec::new();
    let mut index = 0;

    // Mimic python splitlines(keepends=True) or iterating over characters and keeping \n
    let mut current_line = String::new();
    for c in text.chars() {
        current_line.push(c);
        if c == '\n' {
            let len = current_line.len();
            lines_as_groups.push(ChunkBoundary {
                start: index,
                end: index + len,
            });
            index += len;
            current_line.clear();
        }
    }

    if !current_line.is_empty() {
        let len = current_line.len();
        lines_as_groups.push(ChunkBoundary {
            start: index,
            end: index + len,
        });
    }

    merge_adjacent_chunks(&lines_as_groups, desired_length)
}

pub fn chunk(text: &str, language: Language, desired_length: usize) -> Vec<ChunkBoundary> {
    if text.trim().is_empty() {
        return vec![];
    }

    let as_bytes = text.as_bytes();
    let mut parser = Parser::new();
    parser
        .set_language(language)
        .expect("Error loading language");

    let tree = parser.parse(as_bytes, None).unwrap();
    let root = tree.root_node();

    let mut chunks = Vec::new();
    for boundary in merge_node(root, desired_length) {
        // Tree-sitter works with byte indices, we need to convert to char indices
        // if we mimic python, but let's stick with char indices to be faithful
        let start_char = String::from_utf8_lossy(&as_bytes[..boundary.start])
            .chars()
            .count();
        let end_char = String::from_utf8_lossy(&as_bytes[..boundary.end])
            .chars()
            .count();
        chunks.push(ChunkBoundary {
            start: start_char,
            end: end_char,
        });
    }

    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge_adjacent_chunks() {
        let chunks = vec![
            ChunkBoundary { start: 0, end: 10 },
            ChunkBoundary { start: 10, end: 20 },
            ChunkBoundary { start: 20, end: 30 },
            ChunkBoundary { start: 30, end: 60 },
        ];
        let merged = merge_adjacent_chunks(&chunks, 25);
        assert_eq!(merged.len(), 3);
        assert_eq!(merged[0], ChunkBoundary { start: 0, end: 20 });
        assert_eq!(merged[1], ChunkBoundary { start: 20, end: 30 });
        assert_eq!(merged[2], ChunkBoundary { start: 30, end: 60 });
    }
}
