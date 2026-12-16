//! Icon ở khay hệ thống (system tray) — theo DevStation (`D:\devstation\src-tauri\src\tray.rs`), gọn hơn vì chỉ có một cửa sổ.
//!
//! - **Bấm X = thu xuống khay** (không thoát): `on_window_event` chặn `CloseRequested` rồi ẩn cửa sổ `main`. App vẫn chạy
//!   (tải bản cập nhật ngầm…). Bấm icon = hiện lại. Tắt hẳn: menu "Thoát Office Kit". Tắt tuỳ chọn → bấm X là thoát như cũ.
//!   Lưu ở `<data_dir>/tray.json`.
//! - **Menu chuột phải**: mở Office Kit · mở thẳng một trang (cửa sổ nhận `vp-tray-go` → `useNav.go`) · bấm X = thu xuống
//!   khay · khởi động cùng Windows (chạy ẩn `--tray`, chỉ bản cài) · thoát.
//! - Ngôn ngữ menu theo app (`tray_set_lang`, UI gọi khi mở / đổi Việt–Anh).

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};

const TRAY_ID: &str = "officekit";
/// Đối số khi Windows tự chạy app lúc đăng nhập: mở ẩn dưới khay.
pub const ARG_TRAY: &str = "--tray";
#[cfg(windows)]
pub(crate) const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
#[cfg(windows)]
/// Trùng productName: trình gỡ NSIS xoá giá trị Run tên `${PRODUCTNAME}` khi gỡ hẳn (giữ lại khi cập nhật).
pub(crate) const RUN_NAME: &str = "Office Kit";
/// Tên cũ (0.1.3) — trình gỡ bản "OfficeKit" xoá giá trị này → `update::remove_old_install` chuyển sang tên mới.
#[allow(dead_code)] // chỉ dùng ở bản phát hành (update::remove_old_install)
pub(crate) const OLD_RUN_NAME: &str = "OfficeKit";

/// (trang, tên EN, tên VI) — cùng thứ tự menu trái (App.tsx).
const PAGES: &[(&str, &str, &str)] = &[
    ("home", "Home", "Trang chủ"),
    ("pdf", "PDF", "PDF"),
    ("review", "Review document", "Soát văn bản"),
    ("appendix", "Contract appendix", "Tạo phụ lục"),
    ("settings", "Settings", "Cài đặt"),
];

pub struct TrayState {
    vi: AtomicBool,
    close_to_tray: AtomicBool,
}

impl Default for TrayState {
    fn default() -> Self {
        Self { vi: AtomicBool::new(true), close_to_tray: AtomicBool::new(read_close_to_tray()) }
    }
}

fn settings_file() -> std::path::PathBuf {
    crate::pdf::data_dir().join("tray.json")
}

fn read_close_to_tray() -> bool {
    std::fs::read_to_string(settings_file())
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.get("closeToTray").and_then(|b| b.as_bool()))
        .unwrap_or(true)
}

fn write_close_to_tray(on: bool) {
    let f = settings_file();
    if let Some(d) = f.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(f, serde_json::json!({ "closeToTray": on }).to_string());
}

#[cfg(windows)]
fn autostart_on() -> bool {
    crate::pdf::winreg::get(RUN_KEY, Some(RUN_NAME)).is_some()
}

#[cfg(windows)]
pub(crate) fn set_autostart(on: bool) {
    if on {
        if let Ok(exe) = std::env::current_exe() {
            let _ = crate::pdf::winreg::set(RUN_KEY, Some(RUN_NAME), &format!("\"{}\" {ARG_TRAY}", exe.display()));
        }
    } else {
        crate::pdf::winreg::del_value(RUN_KEY, RUN_NAME);
    }
}

/// Chuỗi menu theo ngôn ngữ (menu native, không qua locales của UI).
fn tx(vi: bool, key: &str) -> &'static str {
    match (key, vi) {
        ("open", false) => "Open Office Kit",
        ("open", true) => "Mở Office Kit",
        ("closeToTray", false) => "Closing the window keeps Office Kit in the tray",
        ("closeToTray", true) => "Bấm X = thu xuống khay (không tắt app)",
        ("autostart", false) => "Start with Windows (hidden in tray)",
        ("autostart", true) => "Khởi động cùng Windows (ẩn dưới khay)",
        ("quit", false) => "Quit Office Kit",
        ("quit", true) => "Thoát Office Kit",
        _ => "",
    }
}

fn build_menu(app: &AppHandle, vi: bool) -> tauri::Result<Menu<Wry>> {
    let open = MenuItem::with_id(app, "open", tx(vi, "open"), true, None::<&str>)?;
    let pages: Vec<MenuItem<Wry>> = PAGES
        .iter()
        .map(|(id, en, v)| MenuItem::with_id(app, format!("go:{id}"), if vi { *v } else { *en }, true, None::<&str>))
        .collect::<tauri::Result<_>>()?;
    let close = CheckMenuItem::with_id(
        app,
        "close-to-tray",
        tx(vi, "closeToTray"),
        true,
        app.state::<TrayState>().close_to_tray.load(Ordering::Relaxed),
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(app, "quit", tx(vi, "quit"), true, None::<&str>)?;
    let (s1, s2, s3) = (PredefinedMenuItem::separator(app)?, PredefinedMenuItem::separator(app)?, PredefinedMenuItem::separator(app)?);

    let mut items: Vec<&dyn IsMenuItem<Wry>> = vec![&open, &s1];
    items.extend(pages.iter().map(|m| m as &dyn IsMenuItem<Wry>));
    items.push(&s2);
    items.push(&close);
    // Bản dev: KHÔNG cho đăng ký chạy cùng Windows (sẽ ghi đường dẫn exe trong target/debug).
    #[cfg(all(windows, not(debug_assertions)))]
    let auto = CheckMenuItem::with_id(app, "autostart", tx(vi, "autostart"), true, autostart_on(), None::<&str>)?;
    #[cfg(all(windows, not(debug_assertions)))]
    items.push(&auto);
    items.push(&s3);
    items.push(&quit);
    Menu::with_items(app, &items)
}

pub(crate) fn refresh(app: &AppHandle) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else { return };
    let vi = app.state::<TrayState>().vi.load(Ordering::Relaxed);
    if let Ok(menu) = build_menu(app, vi) {
        let _ = tray.set_menu(Some(menu));
    }
}

/// Hiện lại cửa sổ chính (đang ẩn dưới khay hoặc thu nhỏ).
pub fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

pub fn init(app: &AppHandle) -> tauri::Result<()> {
    // Đổi tên sản phẩm = đổi thư mục cài → exe mới ở chỗ khác: ghi lại đường dẫn "Khởi động cùng Windows" nếu đang bật.
    #[cfg(all(windows, not(debug_assertions)))]
    if autostart_on() {
        set_autostart(true);
    }
    let vi = app.state::<TrayState>().vi.load(Ordering::Relaxed);
    let menu = build_menu(app, vi)?;
    let mut b = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("Office Kit")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, ev| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = ev {
                show_main(tray.app_handle());
            }
        })
        .on_menu_event(|app, ev| on_menu(app, ev.id().as_ref()));
    if let Some(icon) = app.default_window_icon() {
        b = b.icon(icon.clone());
    }
    b.build(app)?;
    Ok(())
}

fn on_menu(app: &AppHandle, id: &str) {
    match id {
        "open" => show_main(app),
        "quit" => app.exit(0),
        "close-to-tray" => {
            let st = app.state::<TrayState>();
            let on = !st.close_to_tray.load(Ordering::Relaxed);
            st.close_to_tray.store(on, Ordering::Relaxed);
            write_close_to_tray(on);
            refresh(app);
        }
        #[cfg(windows)]
        "autostart" => {
            set_autostart(!autostart_on());
            refresh(app);
        }
        _ => {
            if let Some(page) = id.strip_prefix("go:") {
                show_main(app);
                let _ = app.emit_to("main", "vp-tray-go", page);
            }
        }
    }
}

/// Cửa sổ chính sắp đóng (nút X / Alt+F4): bật "thu xuống khay" và có icon khay → ẩn thay vì đóng. Trả true nếu đã chặn.
pub fn on_close_requested(window: &tauri::Window) -> bool {
    let app = window.app_handle();
    if window.label() != "main"
        || !app.state::<TrayState>().close_to_tray.load(Ordering::Relaxed)
        || app.tray_by_id(TRAY_ID).is_none()
    {
        return false;
    }
    let _ = window.hide();
    true
}

/// Ngôn ngữ menu khay theo ngôn ngữ app.
#[tauri::command]
pub fn tray_set_lang(app: AppHandle, lang: String) {
    let st = app.state::<TrayState>();
    let vi = lang != "en";
    if st.vi.swap(vi, Ordering::Relaxed) != vi {
        refresh(&app);
    }
}
