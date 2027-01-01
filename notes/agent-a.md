# Ghi chú Agent A

## Bước 8

- `README.md` hướng dẫn cài gói và chạy bản release trên Termux, dùng wake lock và đặt MP3 tại `target/release/so/`.
- `run.sh` build với một tác vụ biên dịch, kiểm tra `/health` trước khi bật Quick Tunnel và thu dọn cả hai tiến trình khi script dừng.
- `notes/agent-a.md` ghi phạm vi và cách kiểm tra.

Kiểm tra cú pháp bằng `bash -n run.sh`. Khi chạy, đợi URL tunnel, mở trang và kiểm tra `/health` cùng `/so/1.mp3` nếu đã có tệp. Bấm Ctrl+C để kiểm tra cổng 3000 đã được giải phóng và tiến trình tunnel đã dừng.

## Rà mốc thời gian và quyền WebSocket

- Bổ sung Ping/Pong cho kết nối TCP không báo đóng khi mất mạng. Server gửi Ping mỗi 15 giây và đóng kết nối nếu không nhận Pong khớp trong 15 giây tiếp theo. Mốc chuyển Host và hết hạn phiên tính từ lúc server phát hiện ngắt kết nối.
- Thêm kiểm thử WebSocket qua TCP thật cho mốc 30 phút và 60 giây, dọn phòng hết phiên, giới hạn 50 suất Host/Player và 3 Viewer, đủ 90 số và khoảng chờ cuối, phạm vi token giữa phòng và socket. Test heartbeat giữ TCP mở nhưng ngừng gửi Pong hợp lệ.
- Kiểm tra hồi quy thứ tự lệnh và timer, giới hạn báo kinh, bộ đếm của ván mới và dữ liệu riêng theo phiên. Các mốc dài được chạy bằng đồng hồ phòng điều khiển trong test.

Chạy `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings` và `cargo test --locked --workspace`. Lần này kiểm thử trên Linux. Chưa thử router di động/Cloudflare bằng thiết bị thật, chưa chờ các mốc dài theo thời gian thực và chưa chạy Windows.

Luồng `node web/tests/real-integration.mjs http://127.0.0.1:3000 --pause-only` cũng đạt trên binary Rust thường, với lịch quay tạm dừng khi Host đóng socket, nối lại, đổi token, từ chối token cũ và chuyển quyền thủ công.

## Tự cài giọng hô và rà hồi quy WebSocket

- `run.sh` dùng `unzip -n` để cài các MP3 còn thiếu vào `target/release/so/`. Đã thử ZIP thật đủ 90 tệp, giữ nguyên một MP3 đặt trước, và chạy thử với tiến trình server/tunnel giả lập khi thiếu `unzip` hoặc ZIP lỗi.
- Sửa lỗi phản hồi `RATE_LIMITED` mất `request_id` khi JSON có ID hợp lệ nhưng command thiếu trường. Test WebSocket mới tái hiện giá trị `null` trên main, kiểm tra ID sau sửa và kiểm tra giới hạn tự nhả sau 1 giây.
- Chạy lại các ca timer giữa hai ván, lệnh đến sát hạn, token theo phòng/socket, dữ liệu riêng, giới hạn kích thước và tần suất. Không sửa core trong lần này.

Kiểm tra trên Linux với `bash -n run.sh`, `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings` và `cargo test --locked --workspace`. Chưa chạy trên Termux qua Cloudflare hoặc kiểm tra tiếng hô trên iPhone.

## Tiếp quản giao diện và backend

Chủ dự án giao Agent A phụ trách cả backend và giao diện, bao gồm `web/` và `design-system/`; Agent B đã dừng. Tiếp tục dùng một nhánh và một PR riêng cho mỗi bước. Chỉ squash-merge sau khi fmt, Clippy, test Rust, test Node và kiểm thử trình duyệt đều đạt. CONTRACT.md giữ nguyên; đề xuất riêng khi cần thêm message.

Chủ dự án chỉ có iPhone. Kiểm thử máy chủ Rust trên Linux và ghi riêng các kiểm tra cần thiết bị iPhone thật.

## Đề xuất Chờ kinh trong ván

Hợp đồng chỉ có `set_waiting` ở phòng chờ. Nếu cần cờ Chờ kinh khi đang quay, chủ dự án cần chốt người được giơ cờ, thời hạn và việc cờ có ảnh hưởng đến nhịp quay hay không. Sau khi chốt mới đề xuất message và kiểm thử riêng.

## Rà phiên và quyền WebSocket trong PR #20

Đã rà cách lưu token, quyền WebSocket, khôi phục phiên và thao tác khi giao diện nhận trạng thái mới. Kiểm thử trình duyệt dùng WebKit trên Linux với máy chủ Rust thật. Ghi chú kiểm thử: chưa thử Safari iPhone thật.
