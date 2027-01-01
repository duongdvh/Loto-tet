# Loto-tet

Web lô tô Tết nhiều người chơi. [Hợp đồng giao tiếp](CONTRACT.md) mô tả giao thức dự kiến, luật chơi và quyền của từng vai.

- `crates/core/` chứa luật chơi thuần và không thực hiện I/O.
- `crates/server/` chứa máy chủ Axum. Nội dung `web/` được nhúng vào binary khi build.
- `design-system/` và `notes/` dành cho tài liệu giao diện và ghi chú phối hợp.

## Chạy trên Termux

Đặt bản sao repo trong thư mục nội bộ của Termux. Từ thư mục gốc của repo, chạy:

```sh
pkg install rust clang git
cargo build --locked -p loto-server
./target/debug/loto-server
```

Mở `http://localhost:3000/` trên điện thoại chạy server. Thiết bị cùng mạng truy cập qua IP LAN của điện thoại, cổng 3000. `/health` trả HTTP 204. Khung hiện tại phục vụ trang giữ chỗ. `/ws` trả HTTP 501 trong bước này.

Để thử giọng hô, đặt `1.mp3` đến `90.mp3` trong thư mục `so/` cạnh binary. Với lệnh build trên, đó là `target/debug/so/`. Ví dụ, `GET /so/1.mp3` phục vụ `target/debug/so/1.mp3`.

## Kiểm tra Rust

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```
