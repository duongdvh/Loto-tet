# Ghi chú Agent A

## Bước 8

- `README.md` hướng dẫn cài gói và chạy bản release trên Termux, dùng wake lock và đặt MP3 tại `target/release/so/`.
- `run.sh` build với một tác vụ biên dịch, kiểm tra `/health` trước khi bật Quick Tunnel và thu dọn cả hai tiến trình khi script dừng.
- `notes/agent-a.md` ghi phạm vi và cách kiểm tra.

Kiểm tra cú pháp bằng `bash -n run.sh`. Khi chạy, đợi URL tunnel, mở trang và kiểm tra `/health` cùng `/so/1.mp3` nếu đã có tệp. Bấm Ctrl+C để kiểm tra cổng 3000 đã được giải phóng và tiến trình tunnel đã dừng.
