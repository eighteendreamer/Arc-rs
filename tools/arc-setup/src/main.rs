//! 原生 Windows 安装与卸载程序（单文件自解压、带 Arc-rs Logo 图标）。
//!
//! - 默认双击运行：安装到 `%LOCALAPPDATA%\Programs\Arc-rs Gallery`，写入开始菜单与桌面快捷方式，
//!   注册 Windows「应用和功能」卸载项，并在安装完成后启动 `arc-gallery.exe`。
//! - 传入 `--uninstall`：清理快捷方式、卸载注册表项与安装目录。

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use std::env;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use flate2::read::GzDecoder;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    IDYES, MB_ICONERROR, MB_ICONINFORMATION, MB_ICONQUESTION, MB_OK, MB_YESNO, MessageBoxW,
};
use winreg::RegKey;
use winreg::enums::HKEY_CURRENT_USER;

const APP_NAME: &str = "Arc-rs Gallery";
const APP_VER: &str = env!("CARGO_PKG_VERSION");
const UNINST_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\ArcRsGallery";

const PAYLOAD_EXE_GZ: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/arc-gallery.exe.gz"));
const PAYLOAD_ICO: &[u8] = include_bytes!("../../../apps/arc-gallery/assets/arc-rs-logo.ico");
const PAYLOAD_LICENSE: &[u8] = include_bytes!("../../../LICENSE");
const PAYLOAD_NOTICES: &[u8] = include_bytes!("../../../THIRD_PARTY_NOTICES.md");
const PAYLOAD_README: &[u8] = include_bytes!("../../../README.md");
const PAYLOAD_README_ZH: &[u8] = include_bytes!("../../../README.zh-CN.md");

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn msg_box(title: &str, text: &str, flags: u32) -> i32 {
    let t = to_wide(title);
    let m = to_wide(text);
    unsafe { MessageBoxW(std::ptr::null_mut(), m.as_ptr(), t.as_ptr(), flags) }
}

fn install_dir() -> Result<PathBuf, String> {
    let local = env::var("LOCALAPPDATA").map_err(|e| format!("无法读取 LOCALAPPDATA: {e}"))?;
    Ok(PathBuf::from(local).join("Programs").join(APP_NAME))
}

fn start_menu_lnk() -> Result<PathBuf, String> {
    let appdata = env::var("APPDATA").map_err(|e| format!("无法读取 APPDATA: {e}"))?;
    Ok(PathBuf::from(appdata)
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs")
        .join("Arc-rs Gallery.lnk"))
}

fn desktop_lnk() -> Result<PathBuf, String> {
    let profile = env::var("USERPROFILE").map_err(|e| format!("无法读取 USERPROFILE: {e}"))?;
    Ok(PathBuf::from(profile)
        .join("Desktop")
        .join("Arc-rs Gallery.lnk"))
}

fn create_shortcut(
    target: &Path,
    workdir: &Path,
    icon: &Path,
    link_path: &Path,
) -> Result<(), String> {
    let esc = |p: &Path| p.to_string_lossy().replace('\'', "''");
    let ps_cmd = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}');\
         $s.TargetPath='{}';\
         $s.WorkingDirectory='{}';\
         $s.IconLocation='{}';\
         $s.Description='Arc-rs Gallery - Native Rust GPUI Component Library Showcase';\
         $s.Save()",
        esc(link_path),
        esc(target),
        esc(workdir),
        esc(icon),
    );
    let status = Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps_cmd])
        .status()
        .map_err(|e| format!("创建快捷方式失败: {e}"))?;
    if !status.success() {
        return Err(format!("创建快捷方式退出码异常: {status}"));
    }
    Ok(())
}

fn do_install() -> Result<(), String> {
    let dir = install_dir()?;
    let prompt = format!(
        "即将安装 {APP_NAME} v{APP_VER}\n\n安装位置：\n{}\n\n将在开始菜单和桌面创建快捷方式。是否继续？",
        dir.display()
    );
    if msg_box(
        &format!("{APP_NAME} 安装程序"),
        &prompt,
        MB_YESNO | MB_ICONQUESTION,
    ) != IDYES
    {
        return Ok(());
    }

    fs::create_dir_all(&dir).map_err(|e| format!("创建安装目录失败: {e}"))?;

    // 解压最新 Release 版 arc-gallery.exe
    let exe_path = dir.join("arc-gallery.exe");
    let mut decoder = GzDecoder::new(PAYLOAD_EXE_GZ);
    let mut raw_exe = Vec::new();
    decoder
        .read_to_end(&mut raw_exe)
        .map_err(|e| format!("解压主程序失败: {e}"))?;
    let mut f = File::create(&exe_path).map_err(|e| format!("写入主程序失败: {e}"))?;
    f.write_all(&raw_exe)
        .map_err(|e| format!("保存主程序失败: {e}"))?;
    drop(f);

    let ico_path = dir.join("arc-rs-logo.ico");
    fs::write(&ico_path, PAYLOAD_ICO).map_err(|e| format!("写入图标失败: {e}"))?;
    fs::write(dir.join("LICENSE"), PAYLOAD_LICENSE)
        .map_err(|e| format!("写入 LICENSE 失败: {e}"))?;
    fs::write(dir.join("THIRD_PARTY_NOTICES.md"), PAYLOAD_NOTICES)
        .map_err(|e| format!("写入第三方声明失败: {e}"))?;
    fs::write(dir.join("README.md"), PAYLOAD_README)
        .map_err(|e| format!("写入 README.md 失败: {e}"))?;
    fs::write(dir.join("README.zh-CN.md"), PAYLOAD_README_ZH)
        .map_err(|e| format!("写入 README.zh-CN.md 失败: {e}"))?;

    // 复制自身为卸载程序
    let uninst_exe = dir.join("uninstall.exe");
    if let Ok(curr) = env::current_exe() {
        let _ = fs::copy(curr, &uninst_exe);
    }

    // 创建开始菜单与桌面快捷方式
    if let Ok(lnk) = start_menu_lnk() {
        let _ = create_shortcut(&exe_path, &dir, &ico_path, &lnk);
    }
    if let Ok(lnk) = desktop_lnk() {
        let _ = create_shortcut(&exe_path, &dir, &ico_path, &lnk);
    }

    // 写入 Windows「应用和功能」卸载注册表
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey(UNINST_SUBKEY)
        .map_err(|e| format!("写入卸载注册表失败: {e}"))?;
    let _ = key.set_value("DisplayName", &APP_NAME);
    let _ = key.set_value("DisplayVersion", &APP_VER);
    let _ = key.set_value("Publisher", &"Arc-rs Contributors");
    let _ = key.set_value("InstallLocation", &dir.to_string_lossy().to_string());
    let _ = key.set_value("DisplayIcon", &ico_path.to_string_lossy().to_string());
    let _ = key.set_value(
        "UninstallString",
        &format!("\"{}\" --uninstall", uninst_exe.display()),
    );
    let _ = key.set_value("NoModify", &1u32);
    let _ = key.set_value("NoRepair", &1u32);
    let size_kb = (raw_exe.len() / 1024) as u32;
    let _ = key.set_value("EstimatedSize", &size_kb);

    msg_box(
        &format!("{APP_NAME} 安装完成"),
        &format!("{APP_NAME} v{APP_VER} 已成功安装！\n\n点击“确定”立即启动应用。"),
        MB_OK | MB_ICONINFORMATION,
    );

    let _ = Command::new(&exe_path).current_dir(&dir).spawn();
    Ok(())
}

fn do_uninstall() -> Result<(), String> {
    if msg_box(
        &format!("卸载 {APP_NAME}"),
        &format!("确定要卸载 {APP_NAME} v{APP_VER} 吗？"),
        MB_YESNO | MB_ICONQUESTION,
    ) != IDYES
    {
        return Ok(());
    }

    let _ = Command::new("taskkill")
        .args(["/F", "/IM", "arc-gallery.exe"])
        .status();

    if let Ok(lnk) = start_menu_lnk() {
        let _ = fs::remove_file(lnk);
    }
    if let Ok(lnk) = desktop_lnk() {
        let _ = fs::remove_file(lnk);
    }

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let _ = hkcu.delete_subkey_all(UNINST_SUBKEY);

    if let Ok(dir) = install_dir() {
        for name in [
            "arc-gallery.exe",
            "arc-rs-logo.ico",
            "LICENSE",
            "THIRD_PARTY_NOTICES.md",
            "README.md",
            "README.zh-CN.md",
        ] {
            let _ = fs::remove_file(dir.join(name));
        }
        // 延迟删除卸载程序自身与空目录
        let _ = Command::new("powershell")
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &format!(
                    "Start-Sleep -Milliseconds 600; Remove-Item -Recurse -Force -LiteralPath '{}' -ErrorAction SilentlyContinue",
                    dir.to_string_lossy().replace('\'', "''")
                ),
            ])
            .spawn();
    }

    msg_box(
        &format!("卸载 {APP_NAME}"),
        &format!("{APP_NAME} 已卸载完成。"),
        MB_OK | MB_ICONINFORMATION,
    );
    Ok(())
}

fn main() {
    let uninstall = env::args().any(|a| a.eq_ignore_ascii_case("--uninstall"));
    let res = if uninstall {
        do_uninstall()
    } else {
        do_install()
    };
    if let Err(err) = res {
        msg_box(
            &format!("{APP_NAME} 安装程序错误"),
            &err,
            MB_OK | MB_ICONERROR,
        );
        std::process::exit(1);
    }
}
