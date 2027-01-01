# Lô tô Tết — Design system

## 1. Định hướng

- Tinh thần: đêm gánh lô tô hội chợ ngày Tết, vui nhộn, gần gũi, có chất thủ công Việt Nam. Không mô phỏng giao diện trò chơi có sẵn.
- Sân khấu màn nhung đỏ có nếp, tua rua vàng thành từng chùm, bảng hiệu với bóng đèn tròn tĩnh và đèn lồng hai bên. Nội dung đọc trên giấy điệp sáng, các tờ dò là giấy màu.
- Linh vật dê là minh họa mới theo tinh thần in khắc gỗ Đông Hồ, không sao chép tác phẩm có sẵn. Minh họa không lấn át dữ liệu trò chơi. Tài nguyên `web/assets/goat.webp` (1200×800, 193.088 byte, dưới 200 KB).
- Một hệ thống nhất quán cho desktop và điện thoại. Đây chỉ là styleguide, không phải màn hình trò chơi.

## 2. Màu sắc

| Token | Mã | Mục đích |
| --- | --- | --- |
| `--color-red` | #B3121F | Nút chính, sân khấu |
| `--color-red-deep` | #7A0B14 | Bảng hiệu, tiêu đề, lỗi |
| `--color-gold` | #FFC72C | Đèn, hành động báo kinh, Dê Vàng, hũ điểm |
| `--color-pink` | #F2789F | Điểm nhấn dân gian |
| `--color-green` | #2E6B3F | Trạng thái thành công, focus |
| `--color-paper` | #FFF4DC | Nền giấy điệp, chữ sáng trên đỏ/xanh |
| `--color-ink` | #2B1608 | Chữ nội dung và số |

- Tờ dò: vàng nhạt #FCE5A0, hồng nhạt #FBD1DE và xanh nhạt #D8E8C6. Sắc màu không thay đổi luật.
- Màu phụ dành cho bề mặt, đường kẻ, phản hồi và vật liệu trong `web/tokens.css`.
- Chữ nâu trên giấy/vàng/hồng; giấy sáng trên đỏ/xanh. Không đặt chữ trắng trên vàng hoặc hồng. Mọi trạng thái có nhãn hoặc ký hiệu, không chỉ dùng màu.

## 3. Typography

| Vai trò | Font | Weight | Kích thước |
| --- | --- | --- | --- |
| Tiêu đề/biển hiệu | Lobster | 400 | 28–56 px, bảng hiệu đặc biệt tối đa 88 px |
| Nội dung | Be Vietnam Pro | 400 | 16 px, line-height 1.6 |
| Nhãn, nút | Be Vietnam Pro | 600–700 | 14–16 px |
| Số | Be Vietnam Pro | 700 | co theo tờ dò, tabular numbers |

- Font WOFF2 lưu cục bộ ở `web/fonts/`: `Lobster-Regular.woff2`, `BeVietnamPro-Regular.woff2`, `BeVietnamPro-SemiBold.woff2`, `BeVietnamPro-Bold.woff2`. Không subset; giữ đầy đủ bảng ánh xạ Unicode và glyph của font gốc, gồm tiếng Việt. Giữ hai file giấy phép OFL. Không tải CDN khi chạy.
- Lobster chỉ dùng ở tiêu đề ngắn, không dùng cho đoạn văn hoặc số tờ.

## 4. Spacing, shape, motion

- Thang khoảng cách 4, 8, 12, 16, 20, 24, 32, 40, 48 px. Sử dụng `--space-*`.
- Bo nhẹ 6 / 12 / 16 px; tờ dò có mép răng cưa và vân giấy in, không bo tròn. Bóng giấy thấp, bảng hiệu có chiều sâu.
- Nút và trường nhập tối thiểu 44 px. Focus rõ ràng bằng viền xanh, nền đỏ dùng focus vàng.
- Đèn bảng hiệu tĩnh, không nhấp nháy. Chuyển tiếp nút 150 ms; chuyển cảnh tương lai 250 ms, không quá ba lần chớp/giây, tôn trọng `prefers-reduced-motion`.
- Lề trái/phải dùng chung token `--space-page-gutter` (tối thiểu 12 px); không che tràn ngang toàn trang. Mobile-first: mẫu khung 375 px đặt con cờ và tờ dò theo cột, lưới giữ đủ chín cột; grid minmax(0,1fr), vùng chứa min-width:0 và tiêu đề co dòng để tránh tràn phải ở 320 px. Không tắt zoom. Kiểm tra thực tế trên trình duyệt trước khi chốt.

## 5. Các thành phần giao diện

| Thành phần | Quy tắc |
| --- | --- |
| Bảng hiệu | Màn nhung đỏ có nếp, viền bóng đèn tròn tĩnh, bốn góc mỗi góc một bóng riêng và dãy cạnh dừng trước góc; tua rua vàng từng chùm, đèn lồng hai bên |
| Nút chính | Đỏ sân khấu, chữ giấy; nút báo kinh dùng vàng, chữ nâu |
| Nút phụ | Viền đỏ đậm, nền sáng; nút bị khóa ghi “Chưa thể bấm” |
| Vai trò | Chủ phòng (host), Người chơi (player), Khán giả (viewer), Chờ ván sau (waiting) |
| Chờ! | Nút xanh có biểu tượng cờ, chỉ là mẫu thị giác; không đồng nghĩa nút khóa hoặc tạm dừng. CONTRACT chỉ có `set_waiting` trong Lobby; chưa có lệnh Chờ kinh riêng trong ván. |
| Tờ dò | Lưới 9×9, mép răng cưa, giấy có vân; ba khối ngang, mỗi khối ba hàng, đường phân chia đậm; mỗi hàng 5 số, 45 số phân biệt |
| Ô trống | Màu đặc đậm tương ứng giấy, khác hẳn ô có số, không tương tác |
| Ô đã quay | Gạch chân số để không phụ thuộc màu |
| Ô đã dằn | Hạt bắp dạt góc phải, tối đa khoảng 1.15rem cao và 32% bề rộng ô, không che tâm chữ; số nằm phía trên, có gạch chân và tên truy cập |
| Bóng số | Viền nâu, số to; số hiện tại đỏ; số Dê Vàng có màu vàng khi đã quay |
| Con cờ gỗ | Con cờ hiện tại cỡ lớn bằng gỗ sơn đỏ có vân, số kem lớn; lồng cầu minh họa SVG nhẹ bên cạnh; là điểm nhìn chính, không tự quay số |
| Điểm và hũ | Số nguyên, luôn ghi rõ điểm vui, không dùng hình hoặc ký hiệu tiền thật |
| Phản hồi | Thành công, lỗi và tạm dừng có chữ và viền phân biệt. Chủ phòng mất kết nối dùng “Tạm dừng” |
| Linh vật | Minh họa dê bên hoa mai, không dùng làm nền phía dưới chữ đọc |

## 6. Ràng buộc CONTRACT.md v1

- Client không tự tạo tờ, quay số, kiểm tra kinh, cộng điểm; dữ liệu thật đến từ server. Các ví dụ styleguide là dữ liệu trình bày tĩnh, không phải mock server.
- Trong giao diện thật, số tờ 9×9 và mỗi hàng đúng 5 số. Cột số 1–9, 10–19, …, 80–90. Dấu bắp hiển thị `markers` riêng của phiên.
- Giữ nguyên các trường JSON snake_case, gồm `phase`, `draw_index`, `number`, `is_golden`, `pot_points`, `claim_window`, `revision`.
- Hiển thị `lobby`, `playing`, `claiming`, `finished` theo vai. Viewer không có PrivateState, không báo kinh và không gửi biểu cảm. Người đang chờ không được báo kinh.
- Chỉ báo kinh theo `round_id`, `draw_index`, `ticket_ids`; báo kinh hợp lệ mở cửa sổ 5 giây. UI không tự quyết định kết quả.
- Nhịp mặc định 7 giây, Siêu tốc 3 giây và không phát câu hô. Dê Vàng không lộ số sớm. UI không phát lại lịch sử khi nối lại.
- Không đưa token phiên/Host vào URL, log hoặc trạng thái dùng chung. Chỉ điểm vui, không tiền thật.

## 7. Kiểm tra & duyệt

- Mở `web/styleguide.html?mock=1` (styleguide không kết nối server).
- Kiểm tra responsive, keyboard focus, font local, tương phản, cấu trúc tờ và console. Khung 375 px là mẫu co giãn, chưa phải màn chơi.
- Agent B đưa bản thiết kế lên nhánh riêng và Pull Request để chủ dự án duyệt; không merge hoặc triển khai màn hình trong bước này.

## 8. Áp dụng bước 5B

- Trang chủ dùng bảng hiệu, linh vật, hai đèn lồng, tua rua vàng và biểu mẫu tạo/vào phòng. Lobby dùng danh sách vai trò, cấu hình mode và 6 tờ giấy màu, chọn 1–3 tờ.
- Màn chơi ưu tiên con cờ gỗ đỏ và lồng cầu, lịch sử số, tờ đã chọn, nút KINH và điểm/hũ. Viewer không có tờ riêng, quyền báo kinh hay biểu cảm.
- Vật dằn số cho phép chọn hạt bắp hoặc con cờ gỗ trên máy; hình thức chỉ là tùy chọn hiển thị, không làm thay đổi NumberMarker hoặc luật chấm.
- Nút Chờ! ở Lobby sử dụng `set_waiting`. Nút Chờ! trong ván chỉ là mẫu bị khóa có giải thích do CONTRACT chưa có message tương ứng; không tự tạo message.
- Kết quả hiển thị người thắng, trùng kinh, điểm cơ bản, Dê Vàng, hũ; chủ xị dùng `return_to_lobby` hoặc `end_session`.
- Kết nối thật dùng WebSocket cùng origin; mô phỏng chỉ được import khi URL có `?mock=1`. Không tải font hoặc ảnh qua CDN.
