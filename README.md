# Loto-tet

Web lô tô Tết nhiều người chơi. [Hợp đồng giao tiếp](CONTRACT.md) mô tả giao thức WebSocket, luật chơi và quyền của từng vai.

- `crates/core/` chứa luật chơi thuần và không thực hiện I/O.
- `crates/server/` chứa máy chủ Axum. Nội dung `web/` được nhúng vào binary khi build.
- `design-system/` và `notes/` dành cho tài liệu giao diện và ghi chú phối hợp.

## Chạy trên Termux

Cài các gói, clone dự án trong thư mục nội bộ của Termux và bật wake lock trước khi chạy.

```sh
pkg install rust git cloudflared unzip
cd ~
git clone https://github.com/duongdvh/Loto-tet.git
cd Loto-tet
termux-wake-lock
./run.sh
```

Script build bản release với một tác vụ biên dịch, khởi động server ở cổng `3000` và mở Cloudflare Quick Tunnel. Chia sẻ URL `*.trycloudflare.com` do `cloudflared` in ra. URL dùng cho phiên chạy hiện tại. Bấm **Ctrl+C** để dừng cả server lẫn tunnel, sau đó chạy `termux-wake-unlock` để nhả wake lock. [Tài liệu Quick Tunnels](https://developers.cloudflare.com/tunnel/get-started/quick-tunnels/)

### Chạy nội bộ

Từ thư mục gốc của repo, dùng các lệnh sau để build và chạy server trực tiếp.

```sh
cargo build --locked --release -j 1 -p loto-server --target-dir target
./target/release/loto-server
```

Mở `http://127.0.0.1:3000/` trên điện thoại. Thiết bị cùng Wi-Fi có thể truy cập qua địa chỉ IP LAN của điện thoại ở cổng `3000`. `/health` trả HTTP 204 và giao diện kết nối WebSocket tại `/ws`.

### Đặt tệp giọng hô

Trong cả hai cách chạy trên, binary nằm tại `target/release/loto-server`. Đặt các tệp `1.mp3` đến `90.mp3` vào **`target/release/so/`**. Ví dụ, `GET /so/1.mp3` đọc `target/release/so/1.mp3`. Nếu di chuyển binary, đặt `so/` cạnh binary tại vị trí mới. Siêu tốc vẫn hiển thị số và không phát câu hô.

Bộ giọng hô gồm 90 MP3 tạo trên TTSFree. HoaiMy hô số lẻ và NamMinh hô số chẵn. `./run.sh` tự giải nén tệp còn thiếu và giữ các MP3 đã có. Game vẫn khởi động nếu thiếu `unzip`. Nếu chạy binary trực tiếp, cài bộ giọng bằng các lệnh sau.

```sh
pkg install unzip
cd ~/Loto-tet
mkdir -p target/release/so
unzip -n crates/server/assets/loto-tet-giong-ho-1-90.zip -d target/release/so
```

Câu rao ngắn được viết mới dựa trên các hình ảnh dân gian. [Nguồn tham khảo](https://lotovui.com/blogs/cau-rao-loto-dan-gian-vui-nhon) · [TTSFree](https://ttsfree.com/vn)

## Kiểm tra

```sh
bash -n run.sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```
