//! 构建期复用 Gallery 的真实 Rust 常量，不用正则解析字符串，也不链接 GPUI。
use quote::ToTokens;
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::{Path, PathBuf},
};
use syn::{Item, Type};

fn read(path: &Path) -> String {
    println!("cargo:rerun-if-changed={}", path.display());
    fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .replace("\r\n", "\n")
}

fn files(dir: &Path) -> Vec<PathBuf> {
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut result = Vec::new();
    for entry in fs::read_dir(dir)
        .expect("source directory")
        .map(Result::unwrap)
    {
        let path = entry.path();
        if path.is_dir() {
            result.extend(files(&path));
        } else if path.extension().is_some_and(|e| e == "rs") {
            result.push(path);
        }
    }
    result.sort();
    result
}

fn is_doc(ty: &Type) -> bool {
    matches!(ty, Type::Path(p) if p.path.is_ident("ComponentDoc"))
}

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.join("../..");
    let snapshot = manifest.join("data/catalog.rs");
    let output = PathBuf::from(env::var("OUT_DIR").unwrap()).join("catalog.rs");
    println!("cargo:rerun-if-env-changed=ARC_MCP_UPDATE_SNAPSHOT");
    println!("cargo:rerun-if-changed={}", snapshot.display());
    // crates.io 包不依赖外层仓库；仅维护者在 checkout 中重新生成快照。
    if !root.join("apps/arc-gallery/src/doc_page.rs").is_file() {
        fs::copy(&snapshot, &output).expect("package must contain data/catalog.rs");
        return;
    }
    let mut generated = String::new();
    let model = syn::parse_file(&read(&root.join("apps/arc-gallery/src/doc_page.rs"))).unwrap();
    for item in model.items {
        if let Item::Struct(mut s) = item
            && ["Bilingual", "ApiPropDoc", "KeyBindingDoc", "ComponentDoc"]
                .contains(&s.ident.to_string().as_str())
        {
            s.attrs.clear();
            generated.push_str("#[derive(Clone, Copy, Debug, serde::Serialize)]\n");
            generated.push_str(&s.into_token_stream().to_string());
        }
    }
    generated.push_str("impl Bilingual { pub const fn new(zh: &'static str, en: &'static str) -> Self { Self { zh, en } } }\n");
    let stories = files(&root.join("apps/arc-gallery/src/stories"));
    let mut modules = Vec::new();
    let mut source_entries = BTreeMap::new();
    for (index, path) in stories.iter().enumerate() {
        let source = read(path);
        let ast = syn::parse_file(&source).expect("valid Gallery Rust");
        let mut items = BTreeMap::new();
        let mut docs = Vec::new();
        for item in ast.items {
            let (name, ty) = match &item {
                Item::Const(c) => (Some(c.ident.to_string()), Some(c.ty.as_ref())),
                Item::Static(s) => (Some(s.ident.to_string()), Some(s.ty.as_ref())),
                Item::Fn(f) if f.sig.constness.is_some() => (Some(f.sig.ident.to_string()), None),
                _ => (None, None),
            };
            if let Some(name) = name {
                if ty.is_some_and(is_doc) {
                    docs.push(name.clone());
                }
                items.insert(name, item.into_token_stream().to_string());
            }
        }
        if docs.is_empty() {
            continue;
        }
        // 只带入文档常量依赖到的 const / const fn，隔离 Story 渲染和 GPU 代码。
        let mut selected = BTreeSet::new();
        let mut pending = docs.clone();
        while let Some(name) = pending.pop() {
            if !selected.insert(name.clone()) {
                continue;
            }
            let code = &items[&name];
            let tokens: BTreeSet<_> = code
                .split(|c: char| !c.is_alphanumeric() && c != '_')
                .collect();
            for candidate in items.keys() {
                if !selected.contains(candidate) && tokens.contains(candidate.as_str()) {
                    pending.push(candidate.clone());
                }
            }
        }
        let module = format!("story_{index}");
        let relative = path
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        generated.push_str(&format!("mod {module} {{ use super::*;\n"));
        for name in selected {
            generated.push_str(&items[&name]);
            generated.push('\n');
        }
        generated.push_str("pub fn append(out: &mut Vec<serde_json::Value>) {\n");
        for name in docs {
            generated.push_str(&format!("let mut value = serde_json::to_value({name}).unwrap(); value[\"story_path\"] = serde_json::json!({relative:?}); out.push(value);\n"));
        }
        generated.push_str("} }\n");
        modules.push(module);
        source_entries.insert(relative, source);
    }
    generated.push_str(
        "pub fn generated_docs() -> Vec<serde_json::Value> { let mut out = Vec::new();\n",
    );
    for module in modules {
        generated.push_str(&format!("{module}::append(&mut out);\n"));
    }
    generated.push_str("out }\n");
    for entry in fs::read_dir(root.join("crates"))
        .unwrap()
        .map(Result::unwrap)
    {
        for path in files(&entry.path().join("src")) {
            let relative = path
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            source_entries.insert(relative, read(&path));
        }
    }
    generated.push_str("pub const SOURCES: &[(&str, &str)] = &[\n");
    for (path, source) in source_entries {
        generated.push_str(&format!("({path:?}, {source:?}),\n"));
    }
    generated.push_str("];\n");
    // 版本来源与 Gallery 的 SDK 安装入口保持一致，不能把应用版本当作已发布 SDK 版本。
    let home = syn::parse_file(&read(&root.join("apps/arc-gallery/src/home.rs"))).unwrap();
    let sdk = home
        .items
        .into_iter()
        .find_map(|i| match i {
            Item::Const(c) if c.ident == "SDK_VERSION" => Some(c),
            _ => None,
        })
        .expect("SDK_VERSION");
    generated.push_str(&sdk.into_token_stream().to_string());
    if env::var_os("ARC_MCP_UPDATE_SNAPSHOT").is_some() {
        fs::write(&snapshot, &generated).expect("write package snapshot");
    } else {
        assert_eq!(
            fs::read_to_string(&snapshot).expect("missing snapshot; set ARC_MCP_UPDATE_SNAPSHOT=1"),
            generated,
            "Catalog snapshot is stale; run ARC_MCP_UPDATE_SNAPSHOT=1 cargo build -p arc-mcp"
        );
    }
    fs::write(output, generated).unwrap();
}
