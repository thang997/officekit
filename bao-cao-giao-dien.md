# Báo cáo rà soát giao diện — Văn Phòng

**Thời điểm:** 14/12/2026 · **Chế độ:** kiểm tra (đã có DESIGN.md, không có thay đổi chưa commit)
**Phạm vi:** toàn dự án, tập trung vào phần viết sau lần rà trước (11/12/2026): trang **Tạo phụ lục** (`src/pages/appendix/`), chế độ **Sửa chữ PDF** (`src/pages/pdf/EditText.tsx`, `PdfView.tsx`, `pdf.css`), vùng chữ ký trên trang PDF, nút **Thu gọn / Mở rộng menu** (`src/App.tsx`).
**Cách kiểm:**
- trình dò tự động của impeccable trên mã nguồn và trên app đang chạy;
- đọc mã, đo độ tương phản các màu mới;
- chụp màn hình app ở 900 × 600 và 1280 × 820, theme tối và sáng;
- một lượt đánh giá trải nghiệm độc lập.

Lượt đánh giá trải nghiệm chạy sau khi trình dò đã chạy ở luồng chính, nên không hoàn toàn tách biệt.

## Kết quả sửa (14/12/2026) — đã sửa cả 15 mục

| # | Đã làm |
|---|---|
| 1 | Bấm vào dòng PDF: con trỏ đặt đúng chỗ bấm (đo theo phông của ô gõ). Mở bằng phím thì con trỏ ở cuối dòng. Không còn chọn cả dòng. Thêm `focus({ preventScroll })` để ô gõ không lệch khỏi dòng khi dòng nằm sát mép. |
| 2 | Ô trong bảng hàng hoá có viền `input-border` ngay lúc nghỉ; ô Nội dung có chữ gợi ý "Nhập nội dung…". |
| 3 | Vùng PDF < 1000px: vào Sửa chữ thì tạm đóng bảng bên (thoát sửa thì mở lại, không ghi nhớ). Hướng dẫn gộp vào thanh sửa, thành một dòng cắt bớt khi hẹp. Dải thông tin chỉ còn khi file có chữ ký số. |
| 4 | Nút xoá dòng luôn thấy (mờ 50%). Dòng đã có nội dung thì hỏi xác nhận; dòng trống xoá ngay. Đoạn căn cứ / điều khoản có chữ cũng hỏi trước khi bỏ. |
| 5 | Bảng hàng hoá: độ rộng cột cố định. Cột KL / Đơn giá / Thành tiền / Xoá ghim bên phải khi cuộn ngang. Câu "Chưa có dòng nào" đưa ra dưới bảng, không bị cắt nữa. |
| 6 | `Field` có kiểu `group` (`div role="group" aria-labelledby`) cho nhóm Tăng/Giảm và 8%/10%; `radiogroup` có `aria-label`. |
| 7 | Dòng đã sửa được tô nhạt cố định trên trang (`.pdf-edit-line.edited`), nhãn đọc màn hình "Dòng đã sửa: …". |
| 8 | Thanh sửa: "Hoàn tác" và "Thoát" là nút có chữ; bỏ tiêu đề "Sửa chữ" lặp lại. Chữ phụ trên thanh dùng `info-text`. |
| 9 | Thẻ theo thứ tự văn bản in ra: Hợp đồng gốc → Căn cứ → Hai bên → Điều 1 → Điều 2 → Điều 3. Căn cứ, Hai bên, Điều khoản chung thu gọn được (một dòng tóm tắt + nút "Sửa"); đã có nội dung thì thu gọn sẵn. |
| 10 | Nút "Mở rộng" ở menu thu gọn có chữ nhỏ như các mục khác, thêm `aria-label`. |
| 11 | Ctrl+Z chỉ hoàn tác khi đã có dòng sửa và không đang chạy. |
| 12 | Bỏ `!important` ở `appendix.css` (thêm tuỳ chọn `fit` cho `Picker`) và ở `pdf.css` (biểu tượng chữ ký trong dải thông báo). |
| 13 | Biến `--font-mono` (dùng cho `.mono` và hộp dán), `--focus-ring-w` (thay 7 chỗ viết `3px`). |
| 14 | Khoảng cách về nhịp 4/8 (thanh sửa, cột Thành tiền, nút Thêm căn cứ chỉ thụt khi có danh sách); ô "Trước khi ký" rộng tối đa 240px; tiêu đề cột thẳng hàng. |
| 15 | DESIGN.md cập nhật: màu `appx` / `paper*`, menu do người dùng chọn, lưới 240px, trang biểu mẫu, thanh chế độ, bảng nhập liệu, trường nhóm, `Picker fit`, quy ước xoá phải hỏi, không dùng `!important`. `.impeccable/config.json`: ngoại lệ `#555` (viền bảng trong giấy). |

**Kiểm lại:**
- `npm run build` qua; `npm test` 7/7 qua.
- `impeccable detect src` không còn phát hiện nào.
- Chụp màn hình ở 900px và 1280px:
  - Tạo phụ lục: thẻ thu gọn; bảng có dữ liệu với cột ghim bên phải; hộp hỏi khi xoá dòng.
  - Sửa chữ PDF: thanh một dòng; con trỏ ở vị trí 5 và 9 sau khi bấm; dòng đã sửa được tô nhạt.
  - Menu thu gọn.

**Còn lại / gợi ý tiếp:**
- Hộp xác nhận chung (`confirmDialog`) đặt focus sẵn vào nút nguy hiểm, nên nhấn Enter là xoá ngay. Có thể đổi focus sang nút "Huỷ" cho các hộp `danger`.
- Nút "Xoá danh sách" ở Trang chủ vẫn xoá ngay, không hỏi (đã ghi từ lần rà trước).

## Tóm tắt (lúc rà soát, trước khi sửa)

### Điểm kỹ thuật (audit, thang 0–4)

| Hạng mục | Điểm | Nhận xét |
|---|---|---|
| Khả năng truy cập | 3 | Nút icon có nhãn, nhóm Tăng/Giảm và VAT có `role="radio"`. Màu mới đạt chuẩn: `--appx` 5.04 (sáng) / 7.27 (tối); chữ trắng trên `--appx-solid` 5.04 / 4.54; viền ô sửa chữ 4.51. Trừ điểm vì ba lỗi: ô trong bảng hàng hoá không có viền lúc nghỉ; nhóm nút chọn bị bọc trong `<label>`, nên bấm vào nhãn sẽ chọn nút đầu và nhóm không có tên; nút thu gọn menu ở dạng hẹp chỉ có `title`. |
| Hiệu năng | 4 | Trang Tạo phụ lục nạp lười. Dòng sửa chữ chỉ tải cho trang đang thấy và lưu đệm theo file. |
| Theme sáng / tối | 4 | Màu mới khai báo ở cả hai khối theme. Màu ô sửa chữ (`--paper*`) cố định theo quy tắc "giấy luôn trắng". |
| Cỡ màn hình | 2 | Từ khi menu mặc định mở rộng ở mọi trang, cửa sổ 900px bị chật: chế độ Sửa chữ chỉ còn khoảng 385px cho trang giấy; bảng hàng hoá giấu các cột KL / Đơn giá / Thành tiền sau thanh cuộn ngang. |
| Đồng bộ với DESIGN.md | 3 | Còn ba chỗ: `!important` (2 chỗ); font đơn cách viết thẳng; DESIGN.md chưa ghi màu `--appx`, `--paper*`, trang Tạo phụ lục và cách menu mới. |
| **Tổng** | **16 / 20** | Tốt. Không có lỗi chặn; cần sửa cách chọn chữ khi sửa PDF và bố cục ở cửa sổ nhỏ. |

### Điểm trải nghiệm (critique, 10 tiêu chí Nielsen, thang 0–4): 27 / 40

| Tiêu chí | Điểm | Tiêu chí | Điểm |
|---|---|---|---|
| Báo trạng thái | 3 | Ngăn lỗi | 3 |
| Khớp đời thực | 3 | Nhận ra hơn là nhớ | 2 |
| Người dùng làm chủ | 2 | Linh hoạt | 2 |
| Nhất quán | 3 | Tối giản | 3 |
| Gỡ lỗi | 3 | Trợ giúp | 3 |

**Tải nhận thức:** trung bình (3/8 mục không đạt).
- Thẻ Điều 1 có khoảng 8 lựa chọn trước khi tới bảng.
- Căn cứ, Hai bên và Điều 3 ít khi sửa nhưng luôn mở hết.
- Sau vài lần sửa chữ PDF, người dùng phải tự nhớ đã sửa dòng nào.

### Số lỗi theo mức độ

| Nghiêm trọng | Cao | Trung bình | Thấp |
|---|---|---|---|
| 0 | 4 | 5 | 6 |

## Bảng lỗi

| # | Mức | Vị trí | Mô tả | Vi phạm quy ước DESIGN.md | Lệnh gợi ý |
|---|---|---|---|---|---|
| 1 | Cao | `src/pages/pdf/EditText.tsx:83` | Bấm vào một dòng thì cả dòng được chọn sẵn (`select()`), nên gõ một phím là mất cả dòng. Ví dụ: muốn sửa một số trong số điện thoại, gõ "6" thì cả dòng thành "6". | Quy ước 3 (trạng thái an toàn) | `harden` — đặt con trỏ ở chỗ bấm (hoặc cuối dòng), không chọn hết |
| 2 | Cao | `src/pages/appendix/appendix.css:69-73` | Ô nhập trong bảng hàng hoá không viền, không nền lúc nghỉ. Dòng trống chỉ thấy số "1", người dùng không biết bấm vào đâu để gõ. | Inputs / Fields (viền `input-border`) | `polish` — viền nhạt lúc nghỉ, hoặc chữ gợi ý ở ô Nội dung |
| 3 | Cao | `src/pages/pdf/PdfView.tsx` (thanh sửa chữ + dải hướng dẫn), `src/App.tsx` | Cửa sổ 900px: menu mở rộng (200px) + bảng chữ ký (~300px) + hai dải xanh chồng nhau → trang giấy chỉ còn khoảng 385 × 355px, dòng cần sửa bị cắt. | Layout › Mốc chiều rộng ("dùng được ở 900px") | `adapt` — đóng bảng bên khi vào chế độ sửa ở cửa sổ hẹp; gộp hướng dẫn vào thanh sửa |
| 4 | Cao | `src/pages/appendix/index.tsx:207-209`, `appendix.css:88-89` | Nút xoá dòng chỉ hiện khi rê chuột. Bấm là xoá ngay, không hỏi, không hoàn tác được. | Do: hỏi xác nhận trước khi xoá | `harden` — toast "Đã xoá dòng · Hoàn tác", hoặc hỏi khi dòng có nội dung |
| 5 | Trung bình | `src/pages/appendix/appendix.css:61` (`min-width: 860px`) | Ở 900px, cột KL / Đơn giá / Thành tiền nằm sau thanh cuộn ngang. Câu "Chưa có dòng nào…" bị cắt. | Quy ước 4 (mốc 900px) | `adapt` — cho cột Ký mã hiệu / Hãng / Xuất xứ co lại trước |
| 6 | Trung bình | `src/pages/appendix/index.tsx:34-41` (`Field` là `<label>`) | Nhóm nút Tăng/Giảm và 8%/10% nằm trong `<label>`: bấm vào chữ nhãn sẽ chọn nút đầu tiên, và `radiogroup` không có tên cho trình đọc màn hình. | Quy ước 3 | `harden` — dùng `div` + `aria-labelledby` cho các trường không phải ô nhập |
| 7 | Trung bình | `src/pages/pdf/EditText.tsx:118` | Dòng đã sửa không được đánh dấu trên trang; chỉ có số đếm "Đã sửa N dòng". | Quy ước 3 (trạng thái đang chọn / đã đổi) | `polish` — tô nhạt `--paper-edit-soft` cho dòng đã sửa |
| 8 | Trung bình | `src/pages/pdf/EditText.tsx:182,184` | Nút Hoàn tác và Thoát trên thanh sửa chữ chỉ có icon. Tên chế độ "Sửa chữ" lặp ba lần (nút, tiêu đề thanh, dải hướng dẫn). | Do: mọi nút có chữ kèm icon; `.icon-btn` chỉ cho đóng / xoá nhỏ | `clarify` |
| 9 | Trung bình | `src/pages/appendix/index.tsx:401-406` | Thứ tự thẻ (Hợp đồng → Điều 1 → Điều 2 → Căn cứ → Hai bên → Điều 3) khác thứ tự trong phụ lục in ra (Căn cứ → Hai bên → Điều 1–3). | Khớp đời thực | `layout` |
| 10 | Thấp | `src/App.tsx:81` | Menu thu gọn: nút "Mở rộng menu" chỉ có icon + `title`. Các mục khác đều có chữ nhỏ bên dưới. Thiếu `aria-label`. | Navigation | `clarify` |
| 11 | Thấp | `src/pages/pdf/EditText.tsx:173` | Ctrl+Z khi chưa sửa dòng nào vẫn gọi hoàn tác (nút đã bị vô hiệu nhưng phím tắt thì không). | Quy ước 3 (vô hiệu) | `harden` |
| 12 | Thấp | `src/pages/appendix/appendix.css:47,96` | Dùng `!important` (`.picker-btn` min-width, `.ax-empty-row` padding). | Inputs › "Không dùng `!important`" | `extract` |
| 13 | Thấp | `src/pages/appendix/appendix.css:124` | Hộp dán viết thẳng `font-family: Consolas…` thay vì dùng font đơn cách chung. | Typography (font đơn cách qua `.mono`) | `extract` |
| 14 | Thấp | `appendix.css` (`.c-amount` 9px, `.ax-line-add` 36px), `pdf.css` (`.pdf-edit-bar` 10px) | Một số khoảng cách lệch nhịp 4/8. Tiêu đề cột "Thành tiền" thấp hơn các cột khác. Nút "Thêm căn cứ" thụt 36px khi danh sách trống. | Layout › Nhịp khoảng cách | `layout` |
| 15 | Thấp | `DESIGN.md` | Chưa ghi các phần mới: màu `--appx` / `--appx-solid` / `--paper*`; trang Tạo phụ lục; thanh Sửa chữ. Vẫn ghi "menu rộng ở Trang chủ / Cài đặt, thu gọn ở trang làm việc" và lưới thẻ việc `minmax(280px)` — nay là menu do người dùng chọn và `240px`. | — | `document` (chế độ `cap-nhat` của skill này) |

**Không tính là lỗi:**
- `#555` viền bảng trong trang Word xem trước (`review.css:48`): thuộc "giấy luôn trắng". Nên ghi ngoại lệ vào `.impeccable/config.json`.
- Trình dò báo "sọc gradient" trên `body`: từ CSS của trình xem PDF, không có trong mã của app.
- Trình dò báo "ô icon trên tiêu đề" ở ba thẻ việc Trang chủ: đây là nhận diện đã ghi trong DESIGN.md.

## Giá trị cứng nên gom vào biến

| Giá trị | Số lần | Nơi dùng | Đề xuất |
|---|---|---|---|
| `font-family: Consolas, "Cascadia Mono", monospace` | 1 (+ `.mono`) | hộp dán bảng Excel | biến `--font-mono` dùng chung với `.mono` |
| `0 0 0 3px <màu>` (quầng focus) | 3+ | ô nhập chung, ô sửa chữ PDF | biến `--focus-ring-w: 3px` |

## Điểm tốt nên giữ

- Bám đúng quy tắc an toàn: không ghi đè file gốc, gợi ý tên file mới. File có chữ ký số được cảnh báo bằng lời đời thường trước và sau khi lưu.
- Trang Tạo phụ lục:
  - tổng tiền và VAT tính ngay khi gõ;
  - "Sau khi ký" tự tính;
  - cảnh báo khi tổng trong Excel lệch;
  - liệt kê những gì không đọc được từ hợp đồng.
- Ô sửa chữ hiện đúng font, cỡ, độ đậm của dòng gốc, trên nền giấy trắng. Khi phải đổi font hoặc dòng dài ra, app báo rõ.
- Màu mới đều qua biến và đạt độ tương phản ở cả hai theme.
