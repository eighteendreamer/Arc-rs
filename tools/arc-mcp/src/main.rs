mod catalog;

use catalog::Catalog;
use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock},
    schemars, tool, tool_handler, tool_router,
    transport::stdio,
};
use serde::Deserialize;
use serde_json::Value;
use std::sync::Arc;

#[derive(Clone)]
struct ArcMcp {
    catalog: Arc<Catalog>,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct SearchArgs {
    /// 中文/English component name, ID or use-case keywords. Empty lists all. Not semantic/vector search.
    query: String,
    /// Optional exact stage: P0..P7, F0, G4. Read overview for available stages.
    stage: Option<String>,
    /// 1..30, defaults to 8.
    limit: Option<usize>,
    /// Pagination offset, defaults to 0.
    offset: Option<usize>,
}
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct ComponentArgs {
    /// A component ID returned by search_components, e.g. button or command-palette.
    id: String,
    /// all (default), api, examples or guidance. Request only what you need.
    section: Option<String>,
}
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct SourceArgs {
    /// Exact embedded relative path from get_component/list_sources. No local filesystem access.
    path: String,
    /// One-based starting line, defaults to 1.
    start_line: Option<usize>,
    /// 1..250 lines, defaults to 100.
    line_count: Option<usize>,
}
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct SourcesArgs {
    /// Relative path prefix, e.g. crates/arc-ui/src/inputs/. Defaults to crates/.
    prefix: Option<String>,
    offset: Option<usize>,
    /// 1..100, defaults to 30.
    limit: Option<usize>,
}

fn result(value: Result<Value, String>) -> CallToolResult {
    match value {
        Ok(v) => CallToolResult::success(vec![ContentBlock::text(v.to_string())]),
        Err(e) => CallToolResult::error(vec![ContentBlock::text(e)]),
    }
}

#[tool_router]
impl ArcMcp {
    #[tool(
        description = "Inspect Arc-rs SDK catalog version, component count, stages and recommended discovery workflow. Read-only, offline.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    fn get_sdk_overview(&self) -> CallToolResult {
        result(Ok(self.catalog.overview()))
    }

    #[tool(
        description = "Find native Rust/GPUI UI components by Chinese or English name, ID, or use-case keywords. Returns ranked summaries, not full docs. Start here, then get_component for exact API. Empty query lists components with pagination.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    fn search_components(&self, Parameters(p): Parameters<SearchArgs>) -> CallToolResult {
        if p.query.len() > 2000 {
            return result(Err("query exceeds 2000 bytes".into()));
        }
        let limit = p.limit.unwrap_or(8);
        if !(1..=30).contains(&limit) {
            return result(Err("limit must be 1..30".into()));
        }
        result(Ok(self.catalog.search(
            &p.query,
            p.stage.as_deref(),
            limit,
            p.offset.unwrap_or(0),
        )))
    }

    #[tool(
        description = "Read an Arc-rs component's real bilingual API, examples, when-to-use/not-use, accessibility, motion, performance and AI notes from Gallery metadata. Examples need host render state; not guaranteed standalone. Includes source paths for verification.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    fn get_component(&self, Parameters(p): Parameters<ComponentArgs>) -> CallToolResult {
        result(
            self.catalog
                .component(&p.id, p.section.as_deref().unwrap_or("all")),
        )
    }

    #[tool(
        description = "Read paginated line-numbered SDK/Story source from the embedded allowlist to verify builders, callbacks, helper types and imports. Does not read arbitrary user files. Use list_sources to discover paths.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    fn get_source(&self, Parameters(p): Parameters<SourceArgs>) -> CallToolResult {
        let count = p.line_count.unwrap_or(100);
        if !(1..=250).contains(&count) {
            return result(Err("line_count must be 1..250".into()));
        }
        result(
            self.catalog
                .source(&p.path, p.start_line.unwrap_or(1), count),
        )
    }

    #[tool(
        description = "Discover embedded SDK source paths by prefix, including UI helpers, design tokens, motion, flow, graph and 3D. Paginated; no filesystem browsing.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    fn list_sources(&self, Parameters(p): Parameters<SourcesArgs>) -> CallToolResult {
        let limit = p.limit.unwrap_or(30);
        if !(1..=100).contains(&limit) {
            return result(Err("limit must be 1..100".into()));
        }
        result(Ok(self.catalog.sources(
            p.prefix.as_deref().unwrap_or("crates/"),
            p.offset.unwrap_or(0),
            limit,
        )))
    }

    #[tool(
        description = "Get published SDK installation commands, facade imports, init_arc setup and integration caveats. Explains native GPUI (not React), controlled state, overlay layer and source-tree vs published version differences.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    fn get_setup_guide(&self) -> CallToolResult {
        result(Ok(self.catalog.setup()))
    }
}

#[tool_handler]
impl ServerHandler for ArcMcp {
    fn get_info(&self) -> rmcp::model::ServerConfig {
        rmcp::model::ServerConfig::new(rmcp::model::ServerCapabilities::builder().enable_tools().build())
            .with_server_info(rmcp::model::Implementation::new("arc-mcp", env!("CARGO_PKG_VERSION")))
            .with_instructions("Arc-rs native Rust UI SDK assistant. First search_components, then get_component(api/examples/guidance); use get_source to verify exact signatures and helper imports. Read get_setup_guide before integrating. All catalog data is a source-tree snapshot, which can be newer than the published SDK. Never invent an API or treat render snippets as standalone apps. All operations are offline and read-only.")
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // stdout 仅承载 MCP JSON-RPC；任何诊断只能写 stderr。
    let args: Vec<_> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        match args.as_slice() {
            [arg] if arg == "--version" => println!("arc-mcp {}", env!("CARGO_PKG_VERSION")),
            [arg] if arg == "--help" => println!(
                "arc-mcp: offline read-only Arc-rs UI catalog MCP server\nUsage: arc-mcp [--help | --version]\nNo arguments: MCP over stdin/stdout. Start from an MCP client, not a browser.\nNo filesystem/network permissions or GPU needed."
            ),
            _ => {
                eprintln!("Unknown arguments; use --help");
                std::process::exit(2);
            }
        }
        return Ok(());
    }
    let service = ArcMcp {
        catalog: Arc::new(Catalog::new()),
    }
    .serve(stdio())
    .await?;
    service.waiting().await?;
    Ok(())
}
