//! Pattern: Conformance kit – the rmcp adapter over a real JSON-RPC stream: a refusal is a tool error, never a protocol error.

mod support;

use std::sync::Arc;

use fs_connection_mcp::RmcpServer;
use rmcp::ServiceExt;
use serde_json::{Value, json};
use support::{Mother, actor};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

async fn exchange(mother: Mother, calls: Vec<Value>) -> Vec<Value> {
    let f = mother.build();
    let (client, server) = tokio::io::duplex(65536);
    let handler = RmcpServer::new(Arc::new(f.gate), actor());
    let running = tokio::spawn(async move { handler.serve(server).await.unwrap().waiting().await });
    let (read, mut write) = tokio::io::split(client);
    let mut lines = BufReader::new(read).lines();
    let init = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"0"}}});
    write
        .write_all(format!("{init}\n").as_bytes())
        .await
        .unwrap();
    lines.next_line().await.unwrap().unwrap();
    write
        .write_all(b"{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n")
        .await
        .unwrap();
    let mut answers = Vec::new();
    for c in calls {
        write.write_all(format!("{c}\n").as_bytes()).await.unwrap();
        answers.push(serde_json::from_str(&lines.next_line().await.unwrap().unwrap()).unwrap());
    }
    drop(write);
    drop(lines);
    let _ = running.await;
    answers
}

#[tokio::test(flavor = "current_thread")]
async fn list_shows_the_allowed_read_command_with_its_typed_params() {
    let a = exchange(
        Mother::default(),
        vec![json!({"jsonrpc":"2.0","id":2,"method":"tools/list"})],
    )
    .await;
    let tools = &a[0]["result"]["tools"];
    assert_eq!(tools.as_array().unwrap().len(), 1);
    assert_eq!(tools[0]["name"], "workflow.list");
    assert_eq!(
        tools[0]["inputSchema"]["properties"]["query"]["type"],
        "string"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_refusal_is_a_tool_error_with_its_code_not_a_protocol_error() {
    let call = json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"person.list","arguments":{}}});
    let a = exchange(
        Mother {
            allow: vec!["person.list"],
            ..Mother::default()
        },
        vec![call],
    )
    .await;
    assert!(a[0].get("error").is_none(), "{}", a[0]);
    assert_eq!(a[0]["result"]["isError"], true);
    assert_eq!(a[0]["result"]["content"][0]["text"], "people-only");
}

#[tokio::test(flavor = "current_thread")]
async fn an_allowed_call_shows_the_outcome() {
    let call = json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"workflow.list","arguments":{"query":"x"}}});
    let m = Mother {
        fields: vec![
            support::field("title", "hello", false),
            support::field("token", "no", true),
        ],
        ..Mother::default()
    };
    let a = exchange(m, vec![call]).await;
    assert_eq!(a[0]["result"]["isError"], false);
    let text = a[0]["result"]["content"][0]["text"].as_str().unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(text).unwrap(),
        json!({"title":"hello"})
    );
}
