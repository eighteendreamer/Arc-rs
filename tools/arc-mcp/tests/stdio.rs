//! 通过真实子进程握手和调用，验证不是只有本地函数能跑。
use rmcp::{ServiceExt, model::CallToolRequestParams, transport::TokioChildProcess};
use serde_json::{Value, json};
use tokio::{
    process::Command,
    time::{Duration, timeout},
};

fn text_json(result: &rmcp::model::CallToolResult) -> Value {
    serde_json::from_str(&result.content[0].as_text().expect("text content").text).unwrap()
}

#[tokio::test(flavor = "current_thread")]
async fn real_stdio_handshake_discovery_search_details_and_errors() {
    timeout(Duration::from_secs(30), async {
        let binary = std::env::var_os("ARC_MCP_TEST_BINARY")
            .unwrap_or_else(|| env!("CARGO_BIN_EXE_arc-mcp").into());
        let mut command = Command::new(binary);
        command.current_dir(std::env::temp_dir());
        let transport = TokioChildProcess::new(command).unwrap();
        let client = ().serve(transport).await.unwrap();
        let tools = client.list_all_tools().await.unwrap();
        assert_eq!(tools.len(), 6);
        for tool in &tools {
            assert_eq!(tool.annotations.as_ref().unwrap().read_only_hint, Some(true));
        }
        let overview = client.call_tool(CallToolRequestParams::new("get_sdk_overview")).await.unwrap();
        assert!(text_json(&overview)["components"].as_u64().unwrap() >= 120);
        let search = client.call_tool(CallToolRequestParams::new("search_components")
            .with_arguments(json!({"query": "复制按钮", "limit": 3}).as_object().unwrap().clone())).await.unwrap();
        let search = text_json(&search);
        assert!(search["results"].as_array().unwrap().iter().any(|v| v["id"] == "copy-button"));
        let details = client.call_tool(CallToolRequestParams::new("get_component")
            .with_arguments(json!({"id": "button", "section": "api"}).as_object().unwrap().clone())).await.unwrap();
        assert!(!text_json(&details)["api_props"].as_array().unwrap().is_empty());
        let source = client.call_tool(CallToolRequestParams::new("get_source")
            .with_arguments(json!({"path": "crates/arc-ui/src/actions/button.rs", "start_line": 1, "line_count": 5}).as_object().unwrap().clone())).await.unwrap();
        assert_eq!(text_json(&source)["end_line"], 5);
        let setup = client.call_tool(CallToolRequestParams::new("get_setup_guide")).await.unwrap();
        assert!(text_json(&setup)["cargo"].as_str().unwrap().contains("arc-gpui@"));
        for args in [json!({"path": "C:/Users/private.txt"}), json!({"path": "../Cargo.toml"}), json!({"path": "crates/arc-ui/src/actions/button.rs", "line_count": 999})] {
            let failure = client.call_tool(CallToolRequestParams::new("get_source").with_arguments(args.as_object().unwrap().clone())).await.unwrap();
            assert_eq!(failure.is_error, Some(true));
        }
        client.cancel().await.unwrap();
    }).await.expect("stdio integration timed out");
}
