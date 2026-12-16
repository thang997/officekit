//! Tự cập nhật (port từ DevStation), giữ bản đã tải ở phía Rust (tauri-plugin-updater API Rust).
//!
//! - `update_check` (UI gọi 3s sau khi mở + mỗi 30 phút, hoặc người dùng bấm "Kiểm tra cập nhật"): đọc latest.json trên
//!   GitHub Releases → có bản mới thì tải ngầm (kiểm chữ ký bằng pubkey trong tauri.conf.json) → giữ trong `UpdState`;
//!   phát `vp-update` → menu trái hiện nút "Có bản mới vX".
//! - `update_install`: "Khởi động lại ngay" → cài (NSIS quiet) + mở lại app.
//! - `install_on_exit` (RunEvent::Exit): đã tải mà người dùng chọn "Để sau" → tắt hẳn app là cài luôn, KHÔNG mở lại
//!   app → lần mở sau là bản mới. `defer_if_installing`: mở lại app khi trình cài ngầm chưa xong → chờ rồi mở bản mới.

use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_updater::{Update, UpdaterExt};

#[derive(Default)]
pub struct UpdState {
    inner: Mutex<Inner>,
}

#[derive(Default)]
struct Inner {
    /// Đang tải bản này (version) — không kiểm tra/tải lại song song.
    downloading: Option<UpdInfo>,
    done: u64,
    total: u64,
    /// Bản đã tải xong, chờ cài.
    ready: Option<(Update, Vec<u8>)>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UpdInfo {
    version: String,
    current_version: String,
    body: Option<String>,
}

/// Trạng thái cho UI: `phase` = idle | downloading | ready.
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UpdStatus {
    phase: &'static str,
    info: Option<UpdInfo>,
    done: u64,
    total: u64,
}

fn info_of(u: &Update) -> UpdInfo {
    UpdInfo { version: u.version.clone(), current_version: u.current_version.clone(), body: u.body.clone() }
}

fn status_of(i: &Inner) -> UpdStatus {
    if let Some((u, _)) = &i.ready {
        return UpdStatus { phase: "ready", info: Some(info_of(u)), done: i.total, total: i.total };
    }
    if let Some(info) = &i.downloading {
        return UpdStatus { phase: "downloading", info: Some(info.clone()), done: i.done, total: i.total };
    }
    UpdStatus { phase: "idle", info: None, done: 0, total: 0 }
}

#[tauri::command]
pub fn update_status(state: State<'_, UpdState>) -> UpdStatus {
    status_of(&state.inner.lock().unwrap())
}

/// Kiểm tra + tải ngầm. Trả trạng thái sau cùng (idle = đã là bản mới nhất). Lỗi mạng trả Err (UI tự kiểm tra thì im lặng).
#[tauri::command]
pub async fn update_check(app: AppHandle, state: State<'_, UpdState>) -> Result<UpdStatus, String> {
    {
        let i = state.inner.lock().unwrap();
        if i.ready.is_some() || i.downloading.is_some() {
            return Ok(status_of(&i));
        }
    }
    let update = app.updater().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())?;
    let Some(update) = update else {
        return Ok(status_of(&state.inner.lock().unwrap()));
    };
    {
        let mut i = state.inner.lock().unwrap();
        i.downloading = Some(info_of(&update));
        i.done = 0;
        i.total = 0;
    }
    let _ = app.emit("vp-update", status_of(&state.inner.lock().unwrap()));
    let res = update
        .download(
            |chunk, total| {
                let mut i = state.inner.lock().unwrap();
                i.done += chunk as u64;
                if let Some(t) = total {
                    i.total = t;
                }
            },
            || {},
        )
        .await;
    let st = {
        let mut i = state.inner.lock().unwrap();
        i.downloading = None;
        match res {
            Ok(bytes) => i.ready = Some((update, bytes)),
            Err(e) => {
                drop(i);
                let _ = app.emit("vp-update", status_of(&state.inner.lock().unwrap()));
                return Err(e.to_string());
            }
        }
        status_of(&i)
    };
    let _ = app.emit("vp-update", st.clone());
    Ok(st)
}

/// "Khởi động lại ngay": cài bản đã tải rồi mở lại app (Windows: trình cài NSIS quiet tự mở lại; app thoát ngay).
#[tauri::command]
pub fn update_install(app: AppHandle, state: State<'_, UpdState>) -> Result<(), String> {
    let Some((update, bytes)) = state.inner.lock().unwrap().ready.take() else {
        return Err("Chưa có bản cập nhật đã tải".into());
    };
    update.restart_after_install(true).install(&bytes).map_err(|e| e.to_string())?;
    // macOS / Linux: install xong thì tự khởi động lại (Windows không tới đây — install() đã thoát tiến trình).
    app.restart();
}

/// Tắt hẳn app (RunEvent::Exit) khi đã có bản tải sẵn (người dùng chọn "Muộn hơn") → cài luôn, KHÔNG mở lại app.
/// Ghi mốc `update-installing` (version đang cài) để lần mở lại TRONG LÚC trình cài còn chạy biết mà chờ
/// (`defer_if_installing`).
pub fn install_on_exit(state: &UpdState) {
    let Some((update, bytes)) = state.inner.lock().ok().and_then(|mut i| i.ready.take()) else { return };
    #[cfg(windows)]
    {
        let m = install_marker();
        if let Some(d) = m.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(&m, &update.version);
    }
    let _ = update.restart_after_install(false).install(&bytes);
}

/// App đã đổi tên "VanPhong" → "OfficeKit" → "Office Kit" (thư mục cài theo productName): trình cài mới cài vào thư mục
/// mới, bản cũ (`%LOCALAPPDATA%\VanPhong`, `%LOCALAPPDATA%\OfficeKit`) vẫn còn trong Apps & features. Bản cài mới mở lên
/// → gỡ ngầm bản cũ bằng chính trình gỡ của nó (`/S`: không hỏi, không xoá dữ liệu — dữ liệu ở `pdf::migrate_data_dir`).
///
/// Trình gỡ bản cũ xoá lối tắt Desktop / Start Menu tên cũ, còn trình cài khi TỰ CẬP NHẬT (`/UPDATE`) không tạo lối tắt
/// → máy cập nhật qua lần đổi tên mất hết lối tắt. Nên sau khi gỡ xong: tạo lại lối tắt tên mới (Desktop nếu trước đó có),
/// chuyển "Khởi động cùng Windows" sang tên mới (trình gỡ 0.1.3 xoá giá trị Run "OfficeKit"). Start Menu thiếu thì luôn
/// tạo lại; Desktop khôi phục thêm một lần cho máy đã lên 0.1.4 (bị mất lối tắt), mốc `shortcuts-v1`.
#[cfg(all(windows, not(debug_assertions)))]
pub fn remove_old_install(app: tauri::AppHandle) {
    std::thread::spawn(move || {
        use crate::pdf::winreg;
        use crate::tray::{OLD_RUN_NAME, RUN_KEY};
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let Ok(exe) = std::env::current_exe() else { return };
        let data = crate::pdf::data_dir();
        let marker = data.join("shortcuts-v1");
        let first_run = !marker.exists();
        // Người dùng cũ (đã có dữ liệu từ bản trước) — để biết có nên khôi phục lối tắt Desktop không.
        let old_user = ["theme", "tray.json", "pdf-trust.json"].iter().any(|f| data.join(f).exists());
        let Some((desktop, programs)) = shell_folders() else { return };
        let lnk = |dir: &std::path::Path, name: &str| dir.join(format!("{name}.lnk"));

        let olds: Vec<_> = [crate::pdf::old_data_dir(), data.clone()]
            .into_iter()
            .filter(|d| d.join("uninstall.exe").is_file() && !exe.starts_with(d))
            .collect();
        let had_desktop = ["VanPhong", "OfficeKit"].iter().any(|n| lnk(&desktop, n).exists());
        let had_run = winreg::get(RUN_KEY, Some(OLD_RUN_NAME)).is_some();
        for d in &olds {
            // `_?=<thư mục>`: trình gỡ chạy tại chỗ (không tự chép ra thư mục tạm) → chờ được nó xong. Phải là đối số cuối,
            // không ngoặc kép (đường dẫn có dấu cách vẫn được) → raw_arg.
            let _ = std::process::Command::new(d.join("uninstall.exe"))
                .raw_arg(format!("/S _?={}", d.display()))
                .creation_flags(CREATE_NO_WINDOW)
                .status();
            let _ = std::fs::remove_file(d.join("uninstall.exe"));
            let _ = std::fs::remove_dir(d); // chỉ xoá được khi trống (thư mục dữ liệu thì còn)
        }
        // Mục "Open with" trỏ exe cũ (bản mới tự đăng ký lại bằng officekit.exe).
        winreg::del_tree("Software\\Classes\\Applications\\vanphong.exe");

        if had_run {
            winreg::del_value(RUN_KEY, OLD_RUN_NAME);
            crate::tray::set_autostart(true);
            crate::tray::refresh(&app);
        }
        let name = crate::pdf::winreg::APP_NAME;
        let mut make = Vec::new();
        if !lnk(&programs, name).exists() {
            make.push(lnk(&programs, name));
        }
        let want_desktop = (!olds.is_empty() && had_desktop) || (first_run && old_user);
        if want_desktop && !lnk(&desktop, name).exists() {
            make.push(lnk(&desktop, name));
        }
        if !make.is_empty() {
            make_shortcuts(&make, &exe);
        }
        let _ = std::fs::create_dir_all(&data);
        let _ = std::fs::write(&marker, "");
    });
}

/// Thư mục Desktop + Start Menu\Programs của người dùng (theo Windows — Desktop có thể nằm trong OneDrive).
#[cfg(all(windows, not(debug_assertions)))]
fn shell_folders() -> Option<(std::path::PathBuf, std::path::PathBuf)> {
    use std::os::windows::process::CommandExt;
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command",
            "[Environment]::GetFolderPath('Desktop'); [Environment]::GetFolderPath('Programs')"])
        .creation_flags(0x0800_0000)
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let mut it = text.lines().map(str::trim).filter(|l| !l.is_empty());
    Some((it.next()?.into(), it.next()?.into()))
}

/// Tạo lối tắt .lnk trỏ tới exe (WScript.Shell). Đường dẫn truyền qua biến môi trường — không phải lo dấu nháy.
#[cfg(all(windows, not(debug_assertions)))]
fn make_shortcuts(links: &[std::path::PathBuf], exe: &std::path::Path) {
    use std::os::windows::process::CommandExt;
    let list = links.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("|");
    let script = "$w=New-Object -ComObject WScript.Shell; foreach($p in $env:OK_LNK.Split('|')){ \
        $s=$w.CreateShortcut($p); $s.TargetPath=$env:OK_EXE; \
        $s.WorkingDirectory=[IO.Path]::GetDirectoryName($env:OK_EXE); $s.Save() }";
    let _ = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("OK_LNK", list)
        .env("OK_EXE", exe)
        .creation_flags(0x0800_0000)
        .status();
}

#[cfg(windows)]
fn install_marker() -> std::path::PathBuf {
    crate::pdf::data_dir().join("update-installing")
}

/// Mở lại app khi trình cài cập nhật (chạy ngầm sau khi tắt app) CHƯA xong. Nếu cứ mở bản cũ thì trình cài
/// (Restart Manager) kill nó rồi tự mở lại → người dùng thấy cửa sổ nháy tắt rồi bật. Gọi ĐẦU TIÊN trong `main`,
/// trước khi tạo cửa sổ: còn đang cài → giao cho một PowerShell ẩn chờ trình cài xong rồi mở bản mới (cùng tham số
/// dòng lệnh, vd. file .pdf); tiến trình này thoát ngay, không hiện cửa sổ nào.
#[cfg(all(windows, not(debug_assertions)))]
pub fn defer_if_installing() {
    use std::os::windows::process::CommandExt;
    use std::time::Duration;
    let m = install_marker();
    let Ok(meta) = std::fs::metadata(&m) else { return };
    let ver = std::fs::read_to_string(&m).unwrap_or_default();
    let age = meta.modified().ok().and_then(|t| t.elapsed().ok()).unwrap_or(Duration::MAX);
    // Đã là bản vừa cài (cài xong) hoặc mốc quá cũ (trình cài lỗi / bị huỷ) → bỏ mốc, mở bình thường.
    if ver.trim() == env!("CARGO_PKG_VERSION") || age > Duration::from_secs(600) {
        let _ = std::fs::remove_file(&m);
        return;
    }
    let Ok(exe) = std::env::current_exe() else { return };
    // Chuỗi PowerShell trong nháy đơn: ' → ''.
    let q = |s: &str| format!("'{}'", s.replace('\'', "''"));
    let args: Vec<String> =
        std::env::args_os().skip(1).map(|a| q(&format!("\"{}\"", a.to_string_lossy()))).collect();
    let start = if args.is_empty() {
        format!("Start-Process -FilePath {}", q(&exe.to_string_lossy()))
    } else {
        format!("Start-Process -FilePath {} -ArgumentList @({})", q(&exe.to_string_lossy()), args.join(","))
    };
    // Trình cài của tauri-plugin-updater tên `<app>-<version>-installer.exe` (thư mục tạm). Chờ nó xuất hiện tối đa 5s
    // (vừa tắt app xong mở lại ngay), rồi chờ nó chạy xong (tối đa 5 phút); bỏ mốc trước khi mở để không lặp lại.
    let script = format!(
        "$f={{@(Get-Process -EA 0 | ? {{ $_.Name -like 'office*kit-*-installer' -or $_.Name -like 'vanphong-*-installer' }}).Count -gt 0}}; \
         $d=(Get-Date).AddSeconds(5); while(-not (& $f) -and (Get-Date) -lt $d){{Start-Sleep -m 150}}; \
         $d=(Get-Date).AddMinutes(5); while((& $f) -and (Get-Date) -lt $d){{Start-Sleep -m 150}}; \
         Remove-Item -LiteralPath {} -EA 0; {}",
        q(&m.to_string_lossy()),
        start
    );
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let ok = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .is_ok();
    if ok {
        std::process::exit(0);
    }
    let _ = std::fs::remove_file(&m);
}
