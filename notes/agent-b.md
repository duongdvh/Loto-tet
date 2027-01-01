# Agent B — Styleguide

## Kết quả bước này

- Đọc RULES.md và CONTRACT.md v1 trên main. Chỉ cập nhật mục B của RULES.md theo duyệt một lần của chủ dự án.
- Giữ nguyên bảy màu, Lobster, Be Vietnam Pro và minh họa dê đã duyệt. Bổ sung sân khấu, đèn lồng, tua rua, tờ in, hạt bắp, con cờ gỗ sơn đỏ, lồng cầu và khung 375 px.
- Các mẫu là trình bày tĩnh; chưa làm màn hình, chưa kết nối WebSocket, chưa làm mock server.
- Kiểm tra tĩnh: hai tờ mẫu đều 9×9, mỗi hàng đủ 5 số, đúng miền cột, 45 số khác nhau; ID HTML không trùng; đường dẫn tài nguyên hợp lệ, không CDN; Bản đầu của ảnh, 4 font và 2 giấy phép đã khớp file gốc. Bản tối ưu: WebP 1200×800, 193.088 byte, webpinfo không lỗi; bốn WOFF2 giải nén giữ nguyên bảng `cmap` và số glyph so với TTF, kiểm tra 134 ký tự tiếng Việt không thiếu. Hai giấy phép OFL giữ nguyên.

## Chưa kiểm tra

- Chưa chạy được trình duyệt/console ở `web/styleguide.html?mock=1` do môi trường local trước đó chặn Chrome. Cần mở từ bản nhánh PR và kiểm tra console, font tải thực tế, keyboard focus, hình ảnh và kích thước viewport 375/320 px (kiểm tra cuộn ngang, độ rõ của số khi hạt bắp phủ). Không tuyên bố đã pass các kiểm tra này.
- Nút “Chờ!” có cờ chỉ là mẫu. CONTRACT có `set_waiting` ở Lobby, chưa định nghĩa lệnh Chờ kinh riêng trong ván; không thêm message hoặc logic ngoài hợp đồng. Cần chủ dự án chốt nếu muốn chức năng đó ở bước màn chơi.
- Không tự merge; chờ chủ dự án xem xét PR.
