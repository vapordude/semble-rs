use tokio::io::{self, AsyncBufReadExt, BufReader};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use parser_ast::chunker::{AstChunker, Chunker};

#[derive(Serialize, Deserialize, Debug)]
struct RpcRequest {
    jsonrpc: String,
    id: Value,
    method: String,
    params: Option<Value>,
}

#[derive(Serialize, Deserialize, Debug)]
struct RpcResponse {
    jsonrpc: String,
    id: Value,
    result: Option<Value>,
    error: Option<Value>,
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let stdin = io::stdin();
    let reader = BufReader::new(stdin);
    let mut lines = reader.lines();

    // Mocking instantiation
    let chunker = AstChunker::new(1000);

    while let Ok(Some(line)) = lines.next_line().await {
        if let Ok(req) = serde_json::from_str::<RpcRequest>(&line) {
            let mut response = RpcResponse {
                jsonrpc: "2.0".to_string(),
                id: req.id.clone(),
                result: None,
                error: None,
            };

            match req.method.as_str() {
                "initialize" => {
                    response.result = Some(serde_json::json!({
                        "protocolVersion": "2024-11-05",
                        "capabilities": {
                            "tools": {}
                        },
                        "serverInfo": {
                            "name": "semble-rs",
                            "version": "0.1.0"
                        }
                    }));
                }
                "tools/list" => {
                    response.result = Some(serde_json::json!({
                        "tools": [
                            {
                                "name": "index_directory",
                                "description": "Index a code directory.",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": {
                                        "path": { "type": "string" }
                                    },
                                    "required": ["path"]
                                }
                            },
                            {
                                "name": "search",
                                "description": "Search the indexed code.",
                                "inputSchema": {
                                    "type": "object",
                                    "properties": {
                                        "query": { "type": "string" }
                                    },
                                    "required": ["query"]
                                }
                            }
                        ]
                    }));
                }
                "tools/call" => {
                    if let Some(params) = req.params {
                        let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
                        let arguments = params.get("arguments");

                        if name == "search" {
                            let _query = arguments.and_then(|args| args.get("query")).and_then(|q| q.as_str()).unwrap_or("");
                            // We would invoke the pipeline here
                            response.result = Some(serde_json::json!({
                                "content": [
                                    {
                                        "type": "text",
                                        "text": "Search functionality linked but running in prototype mock mode."
                                    }
                                ]
                            }));
                        } else if name == "index_directory" {
                            let _path = arguments.and_then(|args| args.get("path")).and_then(|p| p.as_str()).unwrap_or("");
                            let chunks = chunker.chunk("fn main() {}");
                            response.result = Some(serde_json::json!({
                                "content": [
                                    {
                                        "type": "text",
                                        "text": format!("Indexed {} chunks.", chunks.len())
                                    }
                                ]
                            }));
                        } else {
                            response.error = Some(serde_json::json!({
                                "code": -32601,
                                "message": "Method not found"
                            }));
                        }
                    }
                }
                _ => {
                    response.error = Some(serde_json::json!({
                        "code": -32601,
                        "message": "Method not found"
                    }));
                }
            }

            println!("{}", serde_json::to_string(&response).unwrap());
        }
    }

    Ok(())
}
