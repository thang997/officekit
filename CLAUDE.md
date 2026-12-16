# Office Kit (trước đây: OfficeKit, Văn Phòng / VanPhong)

App desktop cho **nhân viên văn phòng** (không phải lập trình viên): xem & kiểm chữ ký PDF, soát hợp đồng Word, tạo phụ lục hợp đồng.
Giao tiếp với người dùng bằng tiếng Việt. Giao diện **song ngữ Việt / Anh** (mặc định tiếng Việt), chữ dễ hiểu, không thuật ngữ kỹ thuật.

Đổi tên Văn Phòng → OfficeKit (0.1.3) → **Office Kit** (0.1.4, tên hiển thị + `productName`; 12/2026). Giữ tên cũ ở chỗ nội bộ để máy đã cài không mất dữ liệu: identifier `vn.pontea.vanphong` (localStorage của WebView), khoá localStorage `vanphong.*`, khoá registry `Software\VanPhong` + ProgId `VanPhong.PDF` (giữ lựa chọn app mặc định mở PDF), key ký `~/.tauri/vanphong.key`. Dữ liệu app ở `%LOCALAPPDATA%/OfficeKit` (KHÔNG đổi theo tên mới; `pdf::migrate_data_dir` chuyển từ `VanPhong` lúc mở app). Thư mục cài theo `productName` → `%LOCALAPPDATA%/Office Kit`; bản cài mới gỡ ngầm bản cài tên cũ ở `VanPhong` và `OfficeKit` (`update::remove_old_install`, trình gỡ `/S _?=` chờ xong, không xoá dữ liệu), rồi tạo lại lối tắt Start Menu (thiếu là tạo) + Desktop (nếu trước có; khôi phục một lần cho máy 0.1.4, mốc `shortcuts-v1`) và chuyển giá trị Run `OfficeKit` → `Office Kit` — vì trình gỡ bản cũ xoá lối tắt/Run tên cũ còn trình cài ở chế độ tự cập nhật (`/UPDATE`) KHÔNG tạo lối tắt. exe: `officekit.exe` (`mainBinaryName`). Tên nội bộ còn giữ `OfficeKit`: thư mục dữ liệu, `app` trong file xuất cài đặt. Giá trị HKCU Run = `Office Kit` (trùng productName để trình gỡ dọn khi gỡ hẳn). File cài có dấu cách → `release.mjs` upload tên `Office-Kit_<ver>_x64-setup.exe`.

Tách từ DevStation (D:\devstation): phần PDF chép sang (repo riêng, không dùng chung code). Sửa lỗi PDF ở một bên
thì cân nhắc sửa cả bên kia.

## Stack
Tauri 2 (Rust) + React 19 + TypeScript + Vite + Zustand. Một cửa sổ duy nhất (không đa cửa sổ, không phân quyền theo cửa sổ như DevStation).
Việc nặng (đọc/ghi file, kiểm chữ ký, xử lý .docx) chạy phía Rust qua `invoke`.

## Giao diện — hướng "Bàn làm việc"
- Font Segoe UI 14px, bo góc mềm (thẻ 10–14px, nút 8px), đổ bóng nhẹ. KHÁC DevStation (tối, vuông, kiểu IDE) — đây là app
  cho dân văn phòng. Sáng: nền `#f5f6f8`, thẻ trắng. Tối: than chì ấm (`--bg #16191f`, thẻ `#1f232b`), cùng bố cục bo mềm.
- Menu trái: Trang chủ / PDF / Soát văn bản / Tạo phụ lục; cuối menu: nút "Có bản mới vX" (khi đã tải xong bản cập nhật), **Cài đặt**,
  số phiên bản nhỏ. Menu rộng (có chữ) hoặc thu gọn (icon + chữ nhỏ) do người dùng bấm nút "Thu gọn / Mở rộng menu" ở cuối menu, nhớ ở localStorage `vanphong.navWide` — không tự đổi khi chuyển trang.
- Mọi nút có chữ kèm icon `lucide-react` đứng trước. Không emoji làm icon.
- Lời lẽ đời thường: "Che thông tin" (không phải "Redact"), "Chữ ký hợp lệ", "Lưu bản đã soát"…
- Thông báo trạng thái bằng dải `.banner ok|warn|bad|info`; lỗi hiển thị tại chỗ.
- Xoá / ghi đè / thao tác không hoàn tác phải hỏi xác nhận.
- Không bao giờ ghi đè file gốc của người dùng — luôn lưu ra file mới.

## Ngôn ngữ (Việt / Anh) — `src/store/lang.ts`, `src/locales/{vi,en}.json`
- **KHÔNG viết chuỗi giao diện thẳng trong code** (kể cả title, aria-label, placeholder, toast, confirmDialog, banner).
  Thêm khoá vào CẢ HAI file JSON (cùng cấu trúc, khoá `<nhóm>.<tên>`: common, nav, app, home, settings, update, keys,
  pdf, sig, redact, review, appx). Test `src/store/lang.test.ts` bắt lệch khoá / lệch biến `{tên}` giữa hai file.
- `vi.json` là gốc, nằm sẵn trong bundle; kiểu `TKey` sinh từ vi.json → gõ sai/thiếu khoá là lỗi build. `en.json` tải lười
  (`loadLang()` ở main.tsx trước lần vẽ đầu). Thiếu bản dịch thì lùi về tiếng Việt.
- Trong component: `const tr = useT(); tr("pdf.find")`, biến `tr("pdf.pageN", { n })` (`tr` cố định theo ngôn ngữ — đưa vào
  deps an toàn). Ngoài component: `t(...)` (đọc lúc gọi; gọi trong lúc render của component có useT thì vẫn đổi theo).
  Chuỗi chứa phần tử React: `rich(tr("review.closeText"), { name: <b>…</b> })`. Ngày/số: `locale()` (vi-VN / en-GB).
- Lưu localStorage `vanphong.lang`; đổi ở Cài đặt → vẽ lại ngay. Tiếng Anh: lời lẽ văn phòng đơn giản.
- Còn tiếng Việt phía Rust (lỗi trả về từ `docx*.rs`, `pdf*.rs`, `mupdf.rs`, `files.rs`, ghi chú/nhãn trong báo cáo soát
  `reason`/`changes.label`/`notes`) — chưa dịch.

## Theme Sáng / Tối / Theo Windows — `src/store/theme.ts`
- Lựa chọn lưu localStorage `vanphong.theme` (`light` | `dark` | `system`); `system` theo `prefers-color-scheme` (đổi ngay khi
  Windows đổi). `public/theme-init.js` (script đồng bộ trong `<head>`; CSP chặn script inline) đặt `<html data-theme>` trước lần
  vẽ đầu; `initTheme()` thêm thanh tiêu đề native (`setTheme`, quyền `core:window:allow-set-theme`) + lệnh Rust `ui_theme_set`
  (đổi màu nền cửa sổ + nhớ ở `%LOCALAPPDATA%/OfficeKit/theme`; `files::apply_saved_theme` áp lúc setup → mở app theme tối
  không nháy nền sáng).
- **Mọi màu trong CSS đi qua biến** ở `src/styles.css` (khối `:root` + `:root[data-theme="dark"]`, thêm màu mới thì khai báo ở
  CẢ HAI). Nút chính dùng `--accent-solid` + `--on-solid` (chữ trắng ≥4.5:1), chữ/link dùng `--accent`. Trạng thái: `--ok/-soft/-tint/-text/-border`
  (tương tự warn, danger). `--canvas` = nền quanh trang giấy. `--bg` phải khớp `theme_bg()` trong `files.rs`.
- Ngoại lệ màu cố định: **trang PDF và trang Word xem trước luôn trắng như giấy thật** (màu bên trong `.rv-paper` cố định),
  toast (luôn nền tối), ảnh xem trước theme trong Cài đặt, bản in.

## Cài đặt — `src/pages/settings/` (trang nạp lười, ghim cuối menu trái)
- Giao diện (3 thẻ có ảnh xem trước), Ngôn ngữ, Phím tắt (`ShortcutTable`), Giới thiệu (version `getVersion()` + "Kiểm tra
  cập nhật"), Nhà cung cấp AI (xem dưới), Dữ liệu (xuất/nhập cài đặt).
- **Bảng phím tắt** `src/ui/ShortcutsSheet.tsx`: F1 ở mọi trang mở hộp thoại; thêm phím tắt mới thì ghi vào `SHORTCUT_GROUPS` (khoá `keys.*`).
- **Xuất / nhập cài đặt** `src/ui/configTransfer.ts`: dump toàn bộ localStorage ra JSON `{app:"OfficeKit",format:1,data}` (nhập vẫn nhận file cũ `app:"VanPhong"`); hộp thoại
  Lưu/Mở do Rust mở (`files::config_export` / `config_import`). Nhập: hỏi xác nhận → ghi đè khoá trùng → `location.reload()`.
  Không gồm chứng thư tin cậy (Rust lưu `pdf-trust.json`) và key AI (ở keyring).

## Nhà cung cấp AI — `src/store/ai.ts`, `src/pages/settings/AiSection.tsx`, `src-tauri/src/aikeys.rs` (port từ Dev Kit)
- Để sẵn cho soát rủi ro hợp đồng bằng AI (chưa dùng). `AI_PROVIDERS` (Gemini, DeepSeek, Kimi, Groq, OpenRouter, Mistral,
  Cerebras, Hugging Face, Custom tương thích OpenAI); danh sách `AiEntry {id, provider, label, baseUrl?, model?}` ở localStorage
  `vanphong.settings.aiKeys` (`readAiEntries()`, `aiEndpoint()`, `aiModel()` — model trống thì lấy gợi ý của nhà cung cấp).
- **Key ở keyring service `"Office Kit AI"`, tài khoản = id mục**, KHÔNG trả về UI: `ai_key_save / ai_key_has / ai_key_forget /
  ai_key_test` (thử key vừa gõ hoặc key đã lưu: `GET <base>/models` + hỏi thử một câu nếu có model; lỗi che key). Crate `keyring` v3
  khai báo theo từng nền tảng trong Cargo.toml. Link "Lấy key" mở bằng `pdf_open_url`. Xoá mục / xoá key đều hỏi xác nhận.
- **"Lấy từ Dev Kit"** → `ai_import_devkit(existing)` (chỉ Windows, OS khác trả rỗng): `CredEnumerateW` tìm credential generic tên
  `<id>.DevStation AI` (định dạng target của keyring v3), đọc key qua keyring `"DevStation AI"`, bỏ id đã có + **bỏ key trùng**
  (giữa các mục Dev Kit và với key Office Kit đã có), lưu vào `"Office Kit AI"` (giữ id cũ, trùng thì id mới), trả mục mới không kèm
  key. Provider đoán theo tiền tố id trước dấu `-`. Tên gợi nhớ/model của Dev Kit nằm trong LevelDB WebView của nó → không lấy.

## Tự cập nhật (tauri-plugin-updater) — port từ DevStation
- App đọc `https://github.com/thang997/officekit/releases/latest/download/latest.json` (repo phải public), kiểm chữ ký bằng
  `plugins.updater.pubkey` trong `tauri.conf.json`; `bundle.createUpdaterArtifacts: true`; NSIS `installMode: "quiet"`.
  Repo cũ tên `thang997/vanphong` (đổi 12/2026): bản ≤0.1.2 vẫn đọc URL cũ nhờ GitHub tự chuyển hướng → KHÔNG tạo lại repo tên `vanphong`.
- **Private key: `~/.tauri/vanphong.key` (không mật khẩu), NGOÀI repo** (`*.key` đã gitignore); public key `~/.tauri/vanphong.key.pub`.
  Mất khoá = máy đã cài không nhận cập nhật nữa → phải sao lưu.
- `src-tauri/src/update.rs` giữ bản đã tải phía Rust: `update_check` (UI gọi 3s sau khi mở + mỗi 30 phút, `startUpdater()` ở
  App; bỏ qua ở `app:dev`) tải ngầm → phát `vp-update` → nút "Có bản mới vX" → hộp thoại ghi chú: **Khởi động lại ngay**
  (`update_install`) / **Để sau** = tắt hẳn app là cài (`install_on_exit` ở `RunEvent::Exit`). `defer_if_installing()` chạy đầu
  `main` (chỉ bản cài): mở lại app khi trình cài ngầm (`office*kit-*-installer`, cả tên cũ `vanphong-*-installer`) chưa xong → chờ rồi mở bản mới, không nháy cửa sổ.
  UI: `src/ui/updater.tsx`. Quyền: `updater:default`, `process:allow-restart`.
- Phát hành: `npm run ship -- --notes-file <file>` (chỉ trên `main`: tăng version ở tauri.conf.json + package.json +
  package-lock.json + Cargo.toml → test → commit + push → `release.mjs`), hoặc tăng version tay rồi
  `npm run release -- --notes-file <file>` (build có ký → `release/v<version>/` gồm setup.exe + latest.json; có token
  `GITHUB_TOKEN` hoặc `~/.tauri/github-token` thì tự tạo GitHub Release `v<version>` + upload, không thì upload tay, KHÔNG tick pre-release).
- Bản 0.1.0 chưa có updater → máy cài 0.1.0 phải cài tay bản kế tiếp một lần.

## Khay hệ thống — `src-tauri/src/tray.rs`, `src/ui/tray.ts` (theo DevStation)
- Bấm X = ẩn cửa sổ xuống khay (`on_window_event` chặn `CloseRequested`), app vẫn chạy; bấm icon = hiện lại. Tắt hẳn: menu chuột phải → "Thoát OfficeKit" (bản cập nhật "Để sau" cài lúc thoát).
- Menu: Mở OfficeKit · các trang (phát `vp-tray-go` → `useNav.go`) · "Bấm X = thu xuống khay" (lưu `<data>/tray.json`) · "Khởi động cùng Windows" (chỉ bản cài, HKCU Run `Office Kit` với `--tray` → mở ẩn) · Thoát. Chữ menu ở Rust theo ngôn ngữ app (`tray_set_lang`).
- Cửa sổ `main` khai báo `visible: false`; setup hiện nó trừ khi có `--tray`.

## Icon
- `npm run icons` (`scripts/make-icons.mjs`, vẽ bằng code: chồng tài liệu không nền — tờ đỏ, tờ xanh, tờ trắng gấp góc viền tối; bản thiết kế `docs/logo/c-variants.html`, phương án C0) sinh
  `src-tauri/icons/*` (ico, png, icns) + `public/favicon.png` (cũng là logo ở menu trái và Cài đặt).

## Cấu trúc
- `src/App.tsx` — khung: menu trái + các trang (trang đã mở giữ trong DOM).
- `src/store/nav.ts` — trang hiện tại, `openFile(path)` (theo đuôi file → đúng trang), `pickFiles`, kéo-thả `openDropped`;
  mỗi trang gọi `registerOpener(kind, fn)` / `registerDropper(kind, fn)` khi nạp.
- `src/store/recent.ts` — file mở gần đây dùng chung (PDF + Word), hiện ở Trang chủ. Trang mở file xong gọi `addRecent`.
- `src/pages/Home.tsx` — Trang chủ. `src/pages/pdf/` — PDF. `src/pages/review/` — Soát văn bản. `src/pages/appendix/` — Tạo phụ lục.
- `src/ui/` — component dùng chung (Modal, confirm, Loading, toast, updater, ShortcutsSheet, configTransfer…).
- `src/store/lang.ts` (ngôn ngữ), `src/store/theme.ts` (theme), `src/pages/settings/` (Cài đặt).
- Rust: `src-tauri/src/pdf*.rs` (PDF), `docx*.rs` (Soát văn bản; `docx/appendix.rs` + `docx/xlsx.rs` = Tạo phụ lục), `files.rs` (file mở từ Explorer, theme cửa sổ, xuất/nhập cài đặt), `update.rs` (tự cập nhật), `main.rs` đăng ký lệnh.

## Kiểm nội dung hợp đồng (Soát văn bản) — `src-tauri/src/docx/content.rs`, thẻ "Kiểm nội dung" trong `review/Panel.tsx`
- Không dùng AI, chạy trên máy, kết quả cố định (ý tưởng khung báo cáo từ skill contract-review của Anthropic, viết lại theo luật VN).
  `content::check(paras, texts)` → `Report.checks` `{id, level: red|yellow|note, kind, args, para?, start, end}`; chữ hiển thị ở locale
  `review.ck.<kind>` (+ `review.ck.clause.*`, `review.ckLevel.*`) — Rust chỉ trả mã + tham số. Chỗ có vị trí được tô trên trang
  (`paperMarks()` gộp với lỗi chính tả, class `rv-mark ck-<level>`, màu cố định như giấy).
- Phép kiểm: tiền bằng chữ ≠ bằng số (`parse_words` đọc chữ → số, khớp `money_words`); ngày không có thật (ngày D tháng M năm Y, D/M/YYYY);
  phạt > 8% (Luật TM Đ301; > 12% = đỏ, bỏ qua %/ngày, lãi, VAT…); "Điều N" không có trong hợp đồng (bỏ dẫn chiếu luật/NĐ/TT, cần ≥ 3
  tiêu đề Điều); số hợp đồng ở "Số:" đầu văn bản ≠ "Hợp đồng số …" trong thân (bỏ dòng "Căn cứ"); bảng có cột KL + đơn giá + thành tiền:
  từng dòng, dòng cộng (chấp nhận cộng nhóm), VAT (dòng có % và không bắt đầu "Tổng/Cộng"), tổng sau thuế — dòng tổng/thuế lấy ô số
  cuối dòng (ô gộp); thiếu điều khoản (chỉ văn bản trông như hợp đồng, không phải phụ lục). Sai lệch ≤ 1 đồng bỏ qua.
- Test: `cargo test content` (gồm chạy trên phụ lục do app sinh ra: bản đúng không báo gì, sửa số VAT → báo VAT + tổng).

## Tạo phụ lục — `src/pages/appendix/`, `src-tauri/src/docx/appendix.rs`, `docx/xlsx.rs`
- Vào: hợp đồng gốc .docx (đọc số HĐ, loại HĐ, ngày ký, căn cứ, hai bên từ bảng/đoạn "BÊN …: tên", giá trị HĐ, % VAT, thứ tự
  ô ký) + bảng khối lượng (.xlsx tự đọc bằng zip+XML, hoặc dán bảng Tab từ Excel). Dòng tiêu đề nhận theo tên cột (TT, Nội dung,
  Ký mã hiệu, Hãng, Xuất xứ, ĐVT, KL/SL, Đơn giá, Thành tiền); lấy dòng tới "Tổng/Cộng/Thuế"; số làm tròn (khử nhiễu 2069999.99…).
- Ra: file .docx MỚI theo mẫu PL01 (TNR 13, lề 2/2/2/3 cm, bảng 12): quốc hiệu, PHỤ LỤC nn, căn cứ, hai bên, Điều 1 bảng + tổng/VAT,
  Điều 2 giá trị trước/sau + bằng chữ (`money_words`), Điều 3 điều khoản chung, khối ký. Cột ký mã hiệu/hãng/xuất xứ trống hết thì bỏ.
- Tiền tính giống nhau ở TS (`api.ts` amount/totals) và Rust: thành tiền = round(KL × đơn giá), VAT = round(tổng × %).
- Lời văn trong phụ lục (căn cứ hay dùng, điều khoản chung, câu dẫn Điều 1) là nội dung văn bản → luôn tiếng Việt, nằm phía Rust.
- Lưu: gợi ý `<tên hợp đồng>-PL<số>.docx` cạnh hợp đồng; chặn lưu đè hợp đồng gốc. Test thật:
  `VP_DOCX=… VP_XLSX=… VP_OUT=… cargo test appendix_real -- --ignored --nocapture`.

## Sửa chữ PDF — `src/pages/pdf/EditText.tsx`, `src-tauri/src/pdftext.rs` (khoá locale `pedit.*`)
- Dùng PDFium (crate `pdfium-render`, gọi thẳng hàm `FPDF_*`, khoá chung `GATE`). `pdfium.dll` (bblanchon/pdfium-binaries
  chromium/8179, kiểm SHA-256) do `scripts/get-pdfium.mjs` tải về `src-tauri/pdfium/` (gitignore; chạy ở postinstall,
  beforeDev/BuildCommand), đóng gói qua `bundle.resources` kèm `pdfium-LICENSE.txt`.
- Sửa từng dòng (không dàn lại đoạn). Danh sách sửa luôn áp lại từ file gốc → bản xem trước ở `%TEMP%\officekit-pdf\edit-*.pdf`;
  Hoàn tác = bỏ sửa cuối rồi áp lại. Mỗi sửa tìm lại dòng bằng chữ cũ + vị trí.
- Font: ưu tiên dùng lại object chữ gốc của dòng (giữ font nhúng; mã ký tự lấy từ ToUnicode đảo ngược → `FPDFText_SetCharcodes`,
  vì `SetText` không mã hoá được tiếng Việt vào font Identity-H của Word). Không được thì nhúng font Windows cùng họ, **đổi tên
  thêm "-VP"** (PDFium gộp font trùng tên khi sinh nội dung → trỏ nhầm font). Sau khi sửa đọc lại để kiểm chữ.
- Lưu: file chưa ký → lưu đầy đủ rồi lopdf dọn object mồ côi; file **có chữ ký → lưu nối thêm** (chữ ký bản cũ vẫn kiểm được,
  app báo sửa sau khi ký). Không ghi đè file gốc. Hạn chế: dòng nhiều kiểu chữ gộp về một kiểu; nhúng nguyên font hệ thống
  (+~0,7 MB/kiểu); không hỗ trợ PDF scan, font TCVN3/VNI, chữ xoay. Đang sửa chữ thì khoá Che thông tin.
- Test thật: `VP_PDF=… VP_OUT=… cargo test pdftext_real -- --ignored --nocapture`.

## Lệnh
- `npm run app:dev` — chạy app (Vite port 1440).
- `npm run build` — typecheck + build frontend. `npm test` — vitest. `cargo test` trong `src-tauri`.
- `npm run release` / `npm run ship` — phát hành bản tự cập nhật (xem trên). `npm run icons` — sinh lại icon. `npm run pdfium` — tải pdfium.dll.
- Chụp màn hình khi chạy: `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9333 npm run app:dev` rồi `node scripts/cdp-shot.mjs out.png "<js>"`.
