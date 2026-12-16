# Báo cáo giao diện — Office Kit

Thời điểm: 11:39:35 16/12/2026
Chế độ: **phần mới**. Phạm vi gồm 9 tệp giao diện chưa commit: `src/pages/review/{Panel,Paper,index}.tsx`, `review/api.ts`, `review/review.css`, `src/pages/settings/{index,AiSection}.tsx`, `settings/settings.css`, `src/store/ai.ts`. Hai phần mới là "Kiểm nội dung hợp đồng" (Soát văn bản) và "Nhà cung cấp AI" (Cài đặt).
Chuẩn đối chiếu: `DESIGN.md`. Chưa có `PRODUCT.md`.

## Tóm tắt

| Hạng mục | Điểm (0–4) | Ghi chú |
|---|---|---|
| Khả năng truy cập | 3 | Thẻ kiểm dùng được bằng bàn phím (Tab, Enter), mức nói bằng icon + chữ chứ không chỉ bằng màu, ô key có `aria-label`. Đã thêm `role="button"` (Enter / Space, `aria-current`) cho thẻ kiểm và phần chữ của thẻ lỗi chính tả. |
| Theme sáng / tối | 4 | Mọi màu giao diện đi qua biến; đã xem cả hai theme. |
| Đồng bộ với DESIGN.md | 4 (sau khi sửa) | Trước khi sửa: 1 cảnh báo, 4 màu ngoài bảng màu, vài khoảng cách lệch nhịp. |
| Bố cục, thứ bậc | 3 | Ô đếm thứ ba ở cột kết quả xuống 3 dòng trong cột 360px; vẫn đọc được. |
| Chữ hiển thị | 4 | Song ngữ đủ khoá; lời lẽ đời thường, có câu nhắc "không phải ý kiến pháp lý". |

Số lỗi tìm thấy: nghiêm trọng 0, cao 1, trung bình 2, thấp 3. Đã sửa hết.

## Bảng lỗi

| Mức | Vị trí | Mô tả | Vi phạm | Lệnh gợi ý | Trạng thái |
|---|---|---|---|---|---|
| Cao | `src/pages/review/review.css` (`.rv-check`) | Thẻ kiểm báo mức bằng viền trái dày 3px. Đây là mẫu trang trí hay bị lạm dụng, và lệch với quy ước thẻ trạng thái của dự án. | Components → Thẻ trạng thái (nền `*-tint` + viền `*-border`) | `polish` | Đã sửa: nền và viền theo mức, viền 1px |
| Trung bình | `review.css` (`.rv-mark.ck-yellow`, `.ck-note`) | 4 mã màu không có trong bảng màu (#fef3c7, #d97706, #e0ecff, #2563eb). | Quy tắc Giấy luôn trắng / bảng màu | `extract` | Đã sửa: dùng `warn-soft`/`warn`, `accent-soft`/`accent` |
| Trung bình | `src/pages/settings/AiSection.tsx` (nút "Thêm nhà cung cấp") | Icon dính sát chữ: nhãn trong `Picker` không có khoảng icon–chữ. Trang Tạo phụ lục từng vá riêng bằng `.ax-quick-label` (4px). | Buttons → icon cách chữ 7px; Tái sử dụng trước khi tạo mới | `extract` | Đã sửa: lớp dùng chung `.picker-label` ở `ui/ui.css`, áp cho cả hai chỗ, bỏ `.ax-quick-label` |
| Thấp | `review.css` (`.rv-list > .rv-list-head`) | Khoảng cách 10px / 2px / 6px lệch nhịp 4/8/12/16. | Quy ước 1 — nhịp khoảng cách | `layout` | Đã sửa: 12px / 4px / 8px |
| Thấp | `src/pages/settings/settings.css` (`.st-ai-*`) | Khoảng cách 10px, 14px, 6px lệch nhịp. | Quy ước 1 | `layout` | Đã sửa: 8px, 16px, 8px |
| Thấp | `src/pages/review/Panel.tsx` (`CheckCard`) | Thẻ tĩnh (không có vị trí) mang `tabIndex=-1` thừa. | Quy ước 4 — trạng thái | `harden` | Đã sửa: bỏ `tabIndex` ở thẻ tĩnh |

## Giá trị cứng nên gom

Không có giá trị nào lặp lại cần gom thêm. Màu tô trên trang giấy cố định theo quy tắc "Giấy luôn trắng" và đã ghi vào DESIGN.md.

## DESIGN.md đã cập nhật

- Tên hệ thiết kế: "Office Kit".
- Thêm mô tả thẻ kiểm nội dung (`.rv-check`) và màu tô chỗ kiểm trên trang Word.
- Thêm lớp dùng chung `.picker-label` vào danh sách lớp CSS dùng chung.
- Ghi rõ: thẻ trạng thái dùng viền 1px đều bốn cạnh, không dùng viền trái dày.

## Việc nên làm tiếp

- Chạy `/impeccable init` để có `PRODUCT.md` (đối tượng người dùng, giọng văn).
