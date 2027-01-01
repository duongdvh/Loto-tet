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

## Bước 5B

- Đã sửa vùng chứa/grid, co dòng và hạt bắp nhỏ lệch góc; trang chủ, Lobby, chọn tờ, Playing/Claiming, Viewer, Finished dùng design system hiện có.
- Client gửi đúng command CONTRACT, nhận `session_ready`, `state`, `ack`, `error`, `reaction`, `host_granted`, `claim_challenge`; dùng revision và lưu token riêng trên máy để vào lại, không đưa token vào URL/log.
- Mock chạy riêng bằng localStorage/Web Locks giữa các tab cùng origin, chỉ bật khi `?mock=1`. Không phải backend thật; timer tab nền có thể bị trình duyệt giới hạn.
- Kiểm thử JS: `node web/tests/mock-protocol.mjs` và `node web/tests/render-views.mjs`; luồng mock tạo/vào phòng/Viewer, quyền, chọn tờ, số quay, dằn, kinh sai/khóa, trùng kinh, chia điểm/hũ, ván mới, khôi phục và render các pha đã chạy trong Node.
- Chưa xác nhận console/đo tràn ngang trên browser thực tế, chưa chạy tích hợp với server Rust. Cần chủ dự án xem trang ở 375/320px và thử kết nối thật.

### Thiếu định nghĩa trong hợp đồng

- “Chờ kinh” trong lúc Playing/Claiming: chưa có command/event; chỉ nút mẫu khóa và giải thích. Chờ ở Lobby có `set_waiting`.
- Chọn hình thức vật dằn số, sao chép link phòng: không có message riêng, chỉ là tùy chọn/thao tác cục bộ; không gửi server.
- Không có lệnh rời phòng chủ động: “Rời giao diện” đóng socket, xóa phiên cục bộ; server giữ suất theo hợp đồng 30 phút. Không phát minh lệnh.


## PR #7 — chỉnh lề và sân khấu

- Dùng chung khoảng lề responsive, giữ grid co trong vùng chứa; thêm hai đèn lồng, màn nhung và tua rua theo styleguide vào trang chủ.
- Tách bốn bóng góc khỏi dãy bóng cạnh để không vẽ chồng; dùng lại cho bảng hiệu.
- Chrome headless: trang chủ và styleguide với `?mock=1`, viewport 320, 375, 1440 px. `clientWidth = scrollWidth` lần lượt 305, 360, 1425 px (thanh cuộn dọc 15 px); lề trái/phải bằng nhau. Không có lỗi console JavaScript, font cục bộ tải thành công. Kết quả này thay thế ghi chú chưa kiểm tra tràn ngang/console của hai trang ở trên.
- Chưa kiểm tra trực quan các màn chơi còn lại và tích hợp server Rust trong lần chỉnh này.
