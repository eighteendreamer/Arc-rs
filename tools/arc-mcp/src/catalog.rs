use serde_json::{Value, json};
use std::collections::BTreeSet;

mod embedded {
    include!(concat!(env!("OUT_DIR"), "/catalog.rs"));
}

pub const SDK_VERSION: &str = embedded::SDK_VERSION;

pub struct Catalog {
    docs: Vec<Value>,
}

fn normalize(value: &str) -> String {
    value
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

fn terms(query: &str) -> Vec<String> {
    let mut terms = BTreeSet::new();
    for part in query.split(|c: char| !c.is_alphanumeric() && c != '-' && c != '_') {
        let normalized = normalize(part);
        if normalized.is_empty() {
            continue;
        }
        terms.insert(normalized.clone());
        // 中文长句通过二元词组召回；这是确定性关键词检索，不冒充语义模型。
        if normalized
            .chars()
            .any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))
        {
            let chars: Vec<_> = normalized.chars().collect();
            for pair in chars.windows(2) {
                terms.insert(pair.iter().collect());
            }
        }
    }
    terms.into_iter().collect()
}

impl Catalog {
    pub fn new() -> Self {
        let mut docs = embedded::generated_docs();
        docs.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
        let ids: BTreeSet<_> = docs
            .iter()
            .map(|d| d["id"].as_str().expect("doc id"))
            .collect();
        assert_eq!(ids.len(), docs.len(), "duplicate component IDs");
        Self { docs }
    }

    pub fn overview(&self) -> Value {
        json!({
            "server_version": env!("CARGO_PKG_VERSION"), "published_sdk_version": SDK_VERSION,
            "catalog_scope": "Embedded source-tree snapshot; API may be newer than the published SDK. Compile against your installed SDK; use a matching tag when exact parity is required.",
            "components": self.docs.len(), "source_files": embedded::SOURCES.len(),
            "stages": self.docs.iter().filter_map(|d| d["stage"].as_str()).collect::<BTreeSet<_>>(),
            "workflow": ["search_components", "get_component", "get_source", "get_setup_guide"],
            "security": "Offline, read-only embedded catalog. No filesystem browsing, shell execution, file writes, network calls or GPU initialization.",
            "not_indexed": ["viewport3d and graph_gpu are demo panels without ComponentDoc; use get_source for their SDK crates"]
        })
    }

    pub fn search(&self, query: &str, stage: Option<&str>, limit: usize, offset: usize) -> Value {
        let parts = terms(query);
        let whole = normalize(query);
        let mut hits = Vec::new();
        for doc in &self.docs {
            if stage.is_some_and(|s| !s.eq_ignore_ascii_case(doc["stage"].as_str().unwrap_or(""))) {
                continue;
            }
            let mut score = 0usize;
            let mut reasons = BTreeSet::new();
            if !whole.is_empty() && normalize(doc["id"].as_str().unwrap()) == whole {
                score += 1000;
                reasons.insert("id");
            }
            for (field, weight) in [
                ("id", 50),
                ("name", 35),
                ("description", 8),
                ("when_to_use", 10),
                ("usage_intro", 4),
                ("api_props", 2),
            ] {
                let text = normalize(&doc[field].to_string());
                for part in &parts {
                    if text.contains(part) {
                        score += weight;
                        reasons.insert(field);
                    }
                }
            }
            if parts.is_empty() || score > 0 {
                hits.push((score, doc, reasons));
            }
        }
        hits.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| a.1["id"].as_str().cmp(&b.1["id"].as_str()))
        });
        let total = hits.len();
        let results: Vec<_> = hits.into_iter().skip(offset).take(limit).map(|(score, d, reasons)| json!({
            "id": d["id"], "name": d["name"], "stage": d["stage"], "description": d["description"], "score": score, "matched_fields": reasons
        })).collect();
        let next = (offset.saturating_add(results.len()) < total)
            .then_some(offset.saturating_add(results.len()));
        json!({"query": query, "method": "weighted bilingual keyword + Chinese bigram search", "total": total, "results": results, "next_offset": next})
    }

    pub fn component(&self, id: &str, section: &str) -> Result<Value, String> {
        let id = normalize(id);
        let doc = self
            .docs
            .iter()
            .find(|d| normalize(d["id"].as_str().unwrap()) == id)
            .ok_or_else(|| "Unknown component ID; call search_components first.".to_owned())?;
        let keys: &[&str] = match section {
            "all" => &[],
            "api" => &["api_props"],
            "examples" => &["usage_intro", "usage_code", "preview_code"],
            "guidance" => &[
                "when_to_use",
                "when_not_to_use",
                "accessibility",
                "keyboard",
                "motion",
                "responsive",
                "performance",
                "ai_notes",
            ],
            _ => return Err("section must be all, api, examples or guidance".into()),
        };
        let mut result = if keys.is_empty() {
            doc.clone()
        } else {
            let mut result = json!({"id": doc["id"], "name": doc["name"], "stage": doc["stage"]});
            for key in keys {
                result[*key] = doc[*key].clone();
            }
            result
        };
        let filename = format!("/{}.rs", doc["id"].as_str().unwrap().replace('-', "_"));
        result["source_paths"] = json!(
            embedded::SOURCES
                .iter()
                .filter_map(|(p, _)| {
                    (p.starts_with("crates/") && p.ends_with(&filename)).then_some(*p)
                })
                .collect::<Vec<_>>()
        );
        result["story_path"] = doc["story_path"].clone();
        result["version_note"] = json!(
            "Source-tree snapshot, not a promise of published-crate API parity. Examples are render-context snippets, not standalone applications; this/self/cx/data values need host state. Preserve imports from the original crate or use arc_gpui::ui for UI helper types."
        );
        Ok(result)
    }

    pub fn source(&self, path: &str, start: usize, count: usize) -> Result<Value, String> {
        let (path, content) = embedded::SOURCES.iter().find(|(p, _)| *p == path)
            .ok_or_else(|| "Unknown embedded path. Use list_sources; arbitrary filesystem paths are not allowed.".to_owned())?;
        let lines: Vec<_> = content.lines().collect();
        if start == 0 || start > lines.len() {
            return Err(format!("start_line must be between 1 and {}", lines.len()));
        }
        let end = (start - 1).saturating_add(count).min(lines.len());
        Ok(
            json!({"path": path, "start_line": start, "end_line": end, "total_lines": lines.len(),
            "next_start_line": (end < lines.len()).then_some(end + 1),
            "content": lines[start-1..end].iter().enumerate().map(|(i,l)| format!("{}: {l}", start+i)).collect::<Vec<_>>().join("\n") }),
        )
    }

    pub fn sources(&self, prefix: &str, offset: usize, limit: usize) -> Value {
        let paths: Vec<_> = embedded::SOURCES
            .iter()
            .map(|(p, _)| *p)
            .filter(|p| p.starts_with(prefix))
            .collect();
        let total = paths.len();
        let entries: Vec<_> = paths.into_iter().skip(offset).take(limit).collect();
        json!({"total": total, "paths": entries, "next_offset": (offset.saturating_add(entries.len()) < total).then_some(offset.saturating_add(entries.len()))})
    }

    pub fn setup(&self) -> Value {
        json!({
            "published_sdk_version": SDK_VERSION,
            "cargo": format!("cargo add arc-gpui@{SDK_VERSION}"),
            "ui_only_toml": format!("[dependencies]\narc-gpui = {{ version = \"{SDK_VERSION}\", default-features = false }}"),
            "runtime_import": "use arc_gpui::gpui_kit; use arc_gpui::gpui_kit::prelude::*;",
            "component_import": "use arc_gpui::ui::{Button, ButtonSize, ButtonVariant};",
            "initialization": "Call arc_gpui::init_arc(ThemeMode::Light, Accent::Violet, Locale::ZhCn, cx) inside gpui_kit::application().run. This installs GPUI, Arc overlay portal, theme and locale. Read crates/arc-gpui/src/lib.rs for the exact API.",
            "source_paths": ["crates/arc-gpui/src/lib.rs", "crates/arc-tokens/src/lib.rs", "crates/arc-ui/src/lib.rs"],
            "rules": ["Native Rust / GPUI, NOT React, HTML or CSS.", "Reuse arc-tokens theme/spacing/motion; use unique stable component IDs.", "Controlled values require callbacks to update host state and cx.notify().", "Gallery examples may reference host state; do not assume they are standalone compilable programs.", "Flow/graph are default facade features; UI-only use default-features=false. 3D is a separate arc-graphics3d dependency.", "Catalog tracks the current source tree. Match the SDK tag or compile-check before using newer APIs against a published version.", "Do not assume all arc_ui helper types are exported at the arc_gpui root; arc_gpui::ui preserves their original exports."]
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_docs_and_shared_p7_constants_are_embedded() {
        let c = Catalog::new();
        assert!(c.docs.len() >= 120, "{}", c.docs.len());
        for d in &c.docs {
            for key in [
                "id",
                "name",
                "description",
                "usage_code",
                "api_props",
                "ai_notes",
            ] {
                assert!(!d[key].is_null(), "{} {key}", d["id"]);
            }
        }
        let p7 = c.component("notification-center", "all").unwrap();
        assert_eq!(p7["stage"], "P7");
        assert!(!p7["api_props"].as_array().unwrap().is_empty());
    }
    #[test]
    fn bilingual_search_prioritizes_names_and_handles_camel_case() {
        let c = Catalog::new();
        for (query, expected) in [
            ("Button", "button"),
            ("command_palette", "command-palette"),
            ("按钮", "button"),
            ("AnnouncementBar", "announcement-bar"),
        ] {
            let r = c.search(query, None, 5, 0);
            assert_eq!(r["results"][0]["id"], expected, "{query}");
        }
        assert!(
            c.search("我想做一个带搜索的下拉选择框", None, 10, 0)["total"]
                .as_u64()
                .unwrap()
                > 0
        );
        assert_eq!(
            c.search("zzzz_nonexistent_component", None, 10, 0)["total"],
            0
        );
    }
    #[test]
    fn filters_pagination_and_read_only_allowlist() {
        let c = Catalog::new();
        let r = c.search("", Some("P7"), 2, 0);
        assert_eq!(r["total"], 8); // 七个区块 + command-palette。
        assert_eq!(r["next_offset"], 2);
        assert!(c.source("../../secrets", 1, 10).is_err());
        assert!(
            c.source("crates/arc-ui/src/actions/button.rs", 0, 10)
                .is_err()
        );
        let s = c
            .source("crates/arc-ui/src/actions/button.rs", 1, 10)
            .unwrap();
        assert_eq!(s["next_start_line"], 11);
        assert!(c.component("button", "bad").is_err());
        assert!(c.component("invented", "all").is_err());
    }
}
