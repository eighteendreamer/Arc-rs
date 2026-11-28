fn main() {
    println!("cargo:rerun-if-changed=arc-gallery.rc");
    println!("cargo:rerun-if-changed=assets/arc-rs-logo.ico");

    #[cfg(target_os = "windows")]
    {
        // 将多尺寸 Logo 图标以 Win32 资源 ID 1 嵌入可执行文件，
        // 供 GPUI (LoadImageW PCWSTR(1)) 自动加载到窗口标题栏、任务栏与 exe 图标。
        embed_resource::compile("arc-gallery.rc", embed_resource::NONE)
            .manifest_optional()
            .unwrap();
    }
}
