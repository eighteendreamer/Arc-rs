use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=setup.rc");
    println!("cargo:rerun-if-changed=../../apps/arc-gallery/assets/arc-rs-logo.ico");
    println!("cargo:rerun-if-changed=../../target/release/arc-gallery.exe");
    println!("cargo:rerun-if-changed=../../LICENSE");
    println!("cargo:rerun-if-changed=../../THIRD_PARTY_NOTICES.md");
    println!("cargo:rerun-if-changed=../../README.md");
    println!("cargo:rerun-if-changed=../../README.zh-CN.md");

    #[cfg(target_os = "windows")]
    {
        embed_resource::compile("setup.rc", embed_resource::NONE)
            .manifest_optional()
            .unwrap();
    }

    // 在构建期将最新 Release 版的 arc-gallery.exe 压缩进 OUT_DIR/payload.gz，保证绝不含任何历史/debug 产物
    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR");
    let exe_src = Path::new("../../target/release/arc-gallery.exe");
    let mut raw = Vec::new();
    File::open(exe_src)
        .expect("missing target/release/arc-gallery.exe")
        .read_to_end(&mut raw)
        .expect("read release exe");

    let gz_path = Path::new(&out_dir).join("arc-gallery.exe.gz");
    let out_file = File::create(&gz_path).expect("create payload gz");
    let mut enc = flate2::write::GzEncoder::new(out_file, flate2::Compression::best());
    enc.write_all(&raw).expect("compress exe");
    enc.finish().expect("finish gz");
}
