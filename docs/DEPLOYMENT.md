<div align="right">
  <a href="DEPLOYMENT.md">Tiếng Việt</a> ·
  <a href="DEPLOYMENT.en.md">English</a>
</div>

# Hướng dẫn triển khai Loto-tet

[← README tiếng Việt](../README.md)

Chọn một thiết bị làm máy chủ. Các thiết bị khác chỉ cần trình duyệt và URL kết nối tới máy chủ. Không cần cài npm, database hay Rust trên máy chỉ dùng để chơi.

## Chọn môi trường

| Môi trường | Cách chạy | Mức xác minh |
| --- | --- | --- |
| Android / Termux | Script `run.sh`, chia sẻ bằng Quick Tunnel | Môi trường dự án nhắm tới; lần kiểm thử server thật qua tunnel có ghi trong notes; chưa xác minh lại toàn bộ trên Termux trong lần cập nhật tài liệu này |
| Linux PC / Ubuntu / Debian | Build Rust, chạy binary | Có kiểm thử Linux ghi trong [notes](../notes/agent-a.md) |
| Windows 10/11 | Ubuntu trong WSL 2 | Hướng dẫn dựa trên Linux; chưa kiểm thử WSL trực tiếp |
| macOS (Intel/Apple Silicon) | Build từ mã nguồn bằng Rust | Hướng dẫn dự kiến; chưa kiểm thử trên macOS |
| VPS Ubuntu/Debian | systemd + HTTPS reverse proxy | Cấu hình mẫu; chưa triển khai lên VPS thực |
| Windows native | Không chạy server trực tiếp | Mã hiện đọc `/dev/urandom`; xem [ghi chú](../notes/agent-b.md) |

Cấu hình tối thiểu CPU/RAM và phiên bản Rust tối thiểu chưa được đo. Dùng Rust stable mới, build theo `Cargo.lock` và giảm số tác vụ biên dịch xuống một trên máy hạn chế RAM. Server dùng TCP 3000 cố định; dữ liệu phòng lưu RAM, mất khi khởi động lại.

## 1. Android / Termux

Mở Termux, chạy trong thư mục home nội bộ. Các lệnh dưới đây dành cho lần cài đầu tiên.

```sh
pkg update
pkg install rust git cloudflared unzip
cd ~
git clone https://github.com/duongdvh/Loto-tet.git
cd Loto-tet
termux-wake-lock
./run.sh
```

Khi URL HTTPS `*.trycloudflare.com` xuất hiện, gửi cho mọi người. Khi chỉ chơi cùng Wi-Fi, có thể bỏ qua tunnel và dùng [cách build/chạy chung](#5-build-và-chạy-chung). Ctrl+C dừng script; chạy `termux-wake-unlock` để nhả wake lock. URL Quick Tunnel tạm thời, không dùng như địa chỉ ổn định sản xuất.

## 2. Linux PC / Ubuntu / Debian

Cài công cụ trong terminal của tài khoản thường có quyền sudo:

```sh
sudo apt update
sudo apt install -y build-essential curl git unzip ca-certificates
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
. "$HOME/.cargo/env"
rustc --version
cargo --version
```

Xem [hướng dẫn cài Rust](https://rust-lang.org/install/). Sau đó làm [bước 5](#5-build-và-chạy-chung). Các distro khác cần cài công cụ build, Git và unzip tương đương; lệnh apt chỉ dành cho Ubuntu/Debian.

## 3. Windows 10/11 (WSL 2)

Không chạy binary server trực tiếp bằng PowerShell/CMD vì backend hiện cần `/dev/urandom`. Cài WSL theo [hướng dẫn Microsoft](https://learn.microsoft.com/windows/wsl/install) (Windows 10 phiên bản 2004/build 19041 trở lên hoặc Windows 11).

Mở PowerShell với quyền quản trị, chạy:

```powershell
wsl --install -d Ubuntu
```

Khởi động lại nếu Windows yêu cầu, mở Ubuntu và tạo tài khoản Linux. Nếu đã có Ubuntu trong WSL, chọn distro hiện có. Trong terminal Ubuntu, dùng [bước 2](#2-linux-pc--ubuntu--debian) rồi [bước 5](#5-build-và-chạy-chung). Trên trình duyệt Windows cùng máy, mở `http://localhost:3000/`. Không mặc định thiết bị LAN khác vào được WSL 2: NAT, phiên bản WSL và firewall có thể ảnh hưởng. Xem [mạng WSL](https://learn.microsoft.com/windows/wsl/networking) hoặc dùng [tunnel](#6-chia-sẻ-qua-mạng).

## 4. macOS

Trong Terminal, cài Xcode Command Line Tools; nếu đã cài, bỏ qua lệnh đầu. Đợi hộp thoại cài hoàn tất rồi chạy khối tiếp theo.

```sh
xcode-select --install
```
```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
. "$HOME/.cargo/env"
git --version
cargo --version
```

Tiếp tục [bước 5](#5-build-và-chạy-chung). Hướng dẫn dựa trên toolchain Unix/macOS tương thích, **chưa được xác nhận chạy trên macOS**.

## 5. Build và chạy chung

Sau khi môi trường có Cargo, Git và unzip, chạy khối dưới. Nếu đã clone repo, vào `~/Loto-tet` hoặc thư mục checkout tương ứng rồi bắt đầu từ `cargo build`; không clone đè thư mục cũ. Khi thiếu unzip, có thể bỏ qua lệnh giải nén; trò chơi vẫn hiển thị số.

```sh
cd ~
git clone https://github.com/duongdvh/Loto-tet.git
cd Loto-tet
cargo build --locked --release -j 1 -p loto-server --target-dir target
mkdir -p target/release/so
unzip -n crates/server/assets/loto-tet-giong-ho-1-90.zip -d target/release/so
```

Chạy máy chủ (giữ terminal đang mở):

```sh
cd ~/Loto-tet
./target/release/loto-server
```

Giao diện `web/` được nhúng trong binary khi build. `so/` chứa MP3, nằm cạnh binary và không bị ghi đè khi giải nén với `-n`. Mở [http://127.0.0.1:3000/](http://127.0.0.1:3000/). Dừng bằng Ctrl+C.

Trong terminal khác, nếu có curl:

```sh
curl -sS -o /dev/null -w '%{http_code}\n' http://127.0.0.1:3000/health
curl -sS -o /dev/null -w '%{http_code}\n' http://127.0.0.1:3000/so/1.mp3
```

Kết quả mong đợi: 204 cho health, 200 cho MP3 đã cài, 404 nếu chưa có MP3. Để thử kết nối thật, mở hai tab/thiết bị riêng để tạo và vào phòng. Không thêm `?mock=1` khi chơi thật.

## 6. Chia sẻ qua mạng

- **Cùng máy:** `http://localhost:3000/`.
- **LAN tin cậy:** tìm IP LAN của máy chủ (Linux: `hostname -I`), dùng IP LAN đó và cổng 3000 trên trình duyệt thiết bị khác. Cho phép TCP 3000 chỉ trên mạng cần thiết nếu firewall chặn. Trên WSL, xem lưu ý ở bước 3.
- **Internet tạm thời:** cài `cloudflared` theo [tài liệu cài đặt](https://developers.cloudflare.com/tunnel/downloads/) phù hợp hệ điều hành. Khi server đang chạy, mở terminal khác và chạy:

```sh
cloudflared tunnel --url http://127.0.0.1:3000
```

Sao chép URL trả về, Ctrl+C để dừng tunnel. Bất kỳ ai có URL đều có thể truy cập trong thời gian tunnel chạy; không đưa token vào link. Quick Tunnel chỉ phù hợp thử nghiệm. Xem [Cloudflare Quick Tunnels](https://developers.cloudflare.com/tunnel/get-started/quick-tunnels/).

## 7. VPS Ubuntu/Debian — systemd và HTTPS

Đây là cấu hình mẫu cho VPS riêng có quyền sudo; chưa kiểm thử trên VPS thật. Cần có kết nối SSH, địa chỉ IP VPS và tên miền nếu muốn HTTPS công khai. Dùng người dùng thường để build, không dùng root vận hành tiến trình game.

### 7.1 Chuẩn bị và chạy nền

SSH vào VPS bằng thông tin nhà cung cấp. Thực hiện [bước 2](#2-linux-pc--ubuntu--debian) và khối build ở [bước 5](#5-build-và-chạy-chung), **không chạy binary foreground**. Nếu đang chạy, Ctrl+C trước khi cài service. Những lệnh sau tạo user dịch vụ riêng, đặt binary và MP3 cạnh nhau, rồi đăng ký systemd:

```sh
cd ~/Loto-tet
id -u loto-tet >/dev/null 2>&1 || sudo useradd --system --no-create-home --shell /usr/sbin/nologin loto-tet
sudo install -d -m 0755 /opt/loto-tet/so
sudo install -m 0755 target/release/loto-server /opt/loto-tet/loto-server
sudo unzip -n crates/server/assets/loto-tet-giong-ho-1-90.zip -d /opt/loto-tet/so
sudo chmod 0644 /opt/loto-tet/so/*.mp3
sudo tee /etc/systemd/system/loto-tet.service >/dev/null <<'EOF'
[Unit]
Description=Loto-tet multiplayer web server
After=network.target

[Service]
Type=simple
User=loto-tet
WorkingDirectory=/opt/loto-tet
ExecStart=/opt/loto-tet/loto-server
Restart=on-failure
RestartSec=3
NoNewPrivileges=true
PrivateTmp=true

[Install]
WantedBy=multi-user.target
EOF
sudo systemctl daemon-reload
sudo systemctl enable --now loto-tet
sudo systemctl status loto-tet --no-pager
```

Kiểm tra `/health` nội bộ ở bước 5. Xem log hoặc dừng/khởi động lại dịch vụ khi cần (không chạy cả hai server cùng cổng):

```sh
sudo journalctl -u loto-tet -n 50 --no-pager
sudo systemctl stop loto-tet
sudo systemctl start loto-tet
```

Máy chủ sẽ tự chạy sau khi VPS khởi động lại, nhưng phòng và điểm cũ không được khôi phục.

### 7.2 Tên miền HTTPS (Caddy)

Trước khi mở Internet, cấu hình firewall VPS và firewall nhà cung cấp: giữ SSH cho người quản trị, cho phép TCP 80/443 khi dùng proxy công khai, không mở TCP 3000 ra Internet. Máy chủ bind mọi địa chỉ IPv4 nên việc giới hạn 3000 bằng firewall rất quan trọng. Theo chính sách mạng của bạn, bảo đảm SSH vẫn hoạt động trước khi thay đổi firewall.

1. Cấu hình bản ghi DNS A (và AAAA chỉ nếu có IPv6 hoạt động) trỏ tên miền thực về VPS.
2. Cài Caddy theo [hướng dẫn chính thức cho Debian/Ubuntu](https://caddyserver.com/docs/install#debian-ubuntu-raspbian).
3. Chỉnh `/etc/caddy/Caddyfile`: ví dụ bên dưới dùng tên miền minh họa; thay `loto.example.com` bằng tên miền của bạn. Nếu có website khác, thêm riêng block này, không ghi đè cấu hình hiện có.

```caddyfile
loto.example.com {
    reverse_proxy 127.0.0.1:3000
}
```

Caddy chuyển tiếp WebSocket `/ws` và tự quản lý HTTPS khi DNS và cổng truy cập đúng. Xác minh cấu hình rồi reload Caddy:

```sh
sudo caddy validate --config /etc/caddy/Caddyfile --adapter caddyfile
sudo systemctl reload caddy
```

Nhập tên miền thật khi kiểm tra:

```sh
read -r -p 'Domain: ' DOMAIN
curl -sS -o /dev/null -w '%{http_code}\n' "https://$DOMAIN/health"
```

Kết quả mong đợi 204. Mở URL HTTPS của bạn, thử Host/Player/Viewer, trong DevTools Network xác nhận WebSocket `/ws` kết nối thành công (101). Không dùng HTTP công khai cho phiên thực. Không có tên miền? Dùng Quick Tunnel chỉ để thử hoặc thiết lập [Cloudflare Tunnel có tên](https://developers.cloudflare.com/tunnel/) theo tài khoản/tên miền của bạn; không cần mở trực tiếp cổng 3000.

Tham khảo [Caddy reverse proxy](https://caddyserver.com/docs/caddyfile/directives/reverse_proxy) và [HTTPS tự động](https://caddyserver.com/docs/automatic-https).

## 8. Cập nhật và khắc phục sự cố

Kết thúc các ván trước khi cập nhật vì khởi động lại làm mất trạng thái. Trên PC/Termux dừng server trước bằng Ctrl+C; VPS có thể build khi service cũ còn chạy, rồi dừng ngắn để thay binary.

```sh
cd ~/Loto-tet
git switch main
git pull --ff-only origin main
cargo build --locked --release -j 1 -p loto-server --target-dir target
mkdir -p target/release/so
unzip -n crates/server/assets/loto-tet-giong-ho-1-90.zip -d target/release/so
```

PC: chạy lại binary theo bước 5. Termux: chạy lại `./run.sh` nếu dùng tunnel. VPS đã thiết lập systemd: tiếp tục các lệnh bên dưới để thay binary cài sẵn:

```sh
cd ~/Loto-tet
sudo systemctl stop loto-tet
sudo install -m 0755 target/release/loto-server /opt/loto-tet/loto-server
sudo unzip -n crates/server/assets/loto-tet-giong-ho-1-90.zip -d /opt/loto-tet/so
sudo chmod 0644 /opt/loto-tet/so/*.mp3
sudo systemctl start loto-tet
sudo systemctl status loto-tet --no-pager
```

Nếu lỗi:
- Cổng 3000 đang dùng: dừng bản server cũ hoặc dịch vụ đang chiếm cổng. Port cố định trong mã hiện tại, không có biến `PORT`.
- Không nghe giọng: kiểm tra `so/1.mp3` cạnh binary, nút bật tiếng và chế độ Siêu tốc.
- Thiết bị khác không kết nối: kiểm tra IP, firewall, cùng mạng, DNS/HTTPS hoặc tunnel còn hoạt động.
- Chỉ muốn thử giao diện không cần Rust: nếu có Python 3, chạy web tĩnh cục bộ:

```sh
cd ~/Loto-tet/web
python3 -m http.server 8000 --bind 127.0.0.1
```

Mở [http://127.0.0.1:8000/?mock=1](http://127.0.0.1:8000/?mock=1). Mock chỉ mô phỏng giữa tab cùng origin, không phải server nhiều thiết bị.

Đối chiếu kết quả và giới hạn đã ghi trong [notes Agent A](../notes/agent-a.md), [notes Agent B](../notes/agent-b.md). Không xem các cấu hình mẫu chưa chạy là đã đạt kiểm thử.
