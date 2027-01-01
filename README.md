<div align="right">
  <a href="README.md"><img src="https://img.shields.io/badge/Tiếng_Việt-red" alt="Tiếng Việt"></a>
  <a href="README.en.md"><img src="https://img.shields.io/badge/English-blue" alt="English"></a>
</div>

<div align="center">
  <img src="web/assets/goat.webp" width="320" alt="Loto-tet mascot">
  <h1>Loto-tet</h1>
  <p>Web lô tô Tết nhiều người chơi, mang không khí gánh lô tô hội chợ đến trình duyệt.</p>
  <img src="https://img.shields.io/badge/Rust-2021-orange" alt="Rust 2021">
  <img src="https://img.shields.io/badge/Axum-0.8-blue" alt="Axum 0.8">
  <img src="https://img.shields.io/badge/WebSocket-real--time-2E6B3F" alt="WebSocket">
  <img src="https://img.shields.io/badge/Android-Termux-black" alt="Android / Termux">
</div>

**Chỉ sử dụng điểm vui, không có tiền thật.**

## Demo

Sau khi [khởi động máy chủ](#cài-đặt), mở [trò chơi](http://127.0.0.1:3000/), [styleguide](http://127.0.0.1:3000/styleguide.html) hoặc [chế độ mô phỏng](http://127.0.0.1:3000/?mock=1) trên thiết bị chạy server. Khi dùng Termux với Quick Tunnel, chia sẻ URL HTTPS được in trong terminal để chơi từ thiết bị khác.

- Ảnh/GIF giao diện thực tế: **[CẦN BỔ SUNG]**. Hình phía trên là linh vật có sẵn trong repo, không phải ảnh chụp màn hình.
- URL demo công khai cố định: **[CẦN BỔ SUNG]**. Quick Tunnel chỉ cung cấp URL cho phiên chạy hiện tại.

## Mục lục

- [Giới thiệu](#giới-thiệu)
- [Tính năng](#tính-năng)
- [Công nghệ](#công-nghệ)
- [Yêu cầu hệ thống](#yêu-cầu-hệ-thống)
- [Cài đặt](#cài-đặt)
- [Cách chơi](#cách-chơi)
- [Chơi trên iPhone](#chơi-trên-iphone)
- [Cấu hình](#cấu-hình)
- [Cấu trúc thư mục](#cấu-trúc-thư-mục)
- [Kiểm thử](#kiểm-thử)
- [Lộ trình](#lộ-trình)
- [Đóng góp](#đóng-góp)
- [Câu hỏi thường gặp](#câu-hỏi-thường-gặp)
- [Giấy phép và liên hệ](#giấy-phép-và-liên-hệ)

## Giới thiệu

Loto-tet số hóa trò chơi lô tô ngày Tết để gia đình, bạn bè và nhóm người chơi có thể tạo phòng, dò số và theo dõi kết quả đồng thời trên trình duyệt. Chủ xị điều hành ván; người chơi chọn tờ và báo kinh; khán giả xem mà không cần tờ.

Máy chủ giữ trạng thái, quay số và chấm điểm; trình duyệt cập nhật theo WebSocket. Luật và giao thức được mô tả trong [CONTRACT.md](CONTRACT.md).

## Tính năng

- Phòng có mã 6 ký tự, link chia sẻ, tối đa 50 suất Host/Player (gồm chủ xị) và 3 khán giả.
- Mỗi người chọn 1–3 trong 6 tờ được cấp. Tờ 9×9 có 45 số; quay không lặp từ 1 đến 90.
- Ba điều kiện thắng, hai tùy chọn độc lập, xét trùng kinh trong 5 giây, điểm, hũ lộc và danh hiệu cuối buổi.
- Dằn số bằng hạt bắp hoặc con cờ gỗ; Chờ ở phòng chờ; thử thách khi kinh sai và biểu cảm.
- Hiệu ứng lồng cầu quay, vật dằn rơi, pháo giấy; hỗ trợ giảm chuyển động theo tùy chọn hệ thống.
- Hỗ trợ bộ 90 MP3 hô số. Tiếng hô và âm hiệu ứng có nút bật/tắt riêng trên mỗi thiết bị; mặc định chủ xị bật tiếng hô.
- Khôi phục phiên trong 30 phút từ khi ngắt kết nối được server phát hiện; tạm dừng lịch quay khi chủ xị mất kết nối và hỗ trợ chuyển quyền.

- QR mời phòng tạo cục bộ không token, Viewer TV bảng 1–90, thiệp PNG 1080×1080 cho người thắng, chế độ chữ to, wake lock/rung nếu thiết bị hỗ trợ.

| Điều kiện / tùy chọn | Luật |
| --- | --- |
| Truyền thống | Đủ một hàng (5 số). |
| Kinh đôi | Đủ hai hàng trên cùng một tờ. |
| Full tờ | Đủ cả 45 số; người thắng chia hũ lộc. |
| Siêu tốc | Quay mỗi 3 giây, không hô số. |
| Dê Vàng | Thêm điểm bằng điểm cơ bản nếu số vàng tạo chiến thắng. |

Điều kiện kinh phải vừa đạt ở số hiện tại. Dấu dằn chỉ giúp theo dõi, không quyết định kết quả. Siêu tốc và Dê Vàng có thể bật riêng hoặc cùng nhau với mọi điều kiện thắng.

## Công nghệ

| Thành phần | Công nghệ |
| --- | --- |
| Luật chơi | Rust 2021, crate `loto-core` |
| Máy chủ | Axum 0.8, Tokio, Serde/JSON |
| Giao tiếp thời gian thực | WebSocket |
| Giao diện | HTML, CSS, JavaScript thuần, RustEmbed |
| Thiết kế | Lobster, Be Vietnam Pro, tài nguyên cục bộ |
| Triển khai | Termux (Android), Cloudflare Quick Tunnel |

## Yêu cầu hệ thống

- Máy chủ: Android/Termux hoặc Linux; Windows qua WSL 2 và macOS có hướng dẫn riêng (chưa xác minh trực tiếp), VPS Ubuntu/Debian có cấu hình triển khai mẫu. Cần Rust/Cargo tương thích `Cargo.lock`, Git và Bash; phiên bản Rust tối thiểu: [CẦN BỔ SUNG].
- `cloudflared` để mở tunnel Internet, `unzip` để giải nén bộ giọng hô.
- Người chơi: trình duyệt hiện đại hỗ trợ WebSocket và JavaScript modules, kết nối tới máy chủ. Không cần cài Rust trên thiết bị chỉ chơi.
- Phát triển: Node.js 22+ để chạy bộ kiểm thử JavaScript; Rustfmt và Clippy để kiểm tra Rust.

Windows native chưa được hỗ trợ để chạy server: mã nguồn hiện đọc `/dev/urandom`. Xem [ghi chú Agent B](notes/agent-b.md).

## Cài đặt

**Hướng dẫn đầy đủ:** [Triển khai đa môi trường](docs/DEPLOYMENT.md).

| Môi trường | Hướng dẫn |
| --- | --- |
| Android / Termux | [Quick Tunnel](docs/DEPLOYMENT.md#1-android--termux) hoặc LAN |
| Linux PC (Ubuntu/Debian) | [Cài Rust và build](docs/DEPLOYMENT.md#2-linux-pc--ubuntu--debian) |
| Windows 10/11 | [WSL 2](docs/DEPLOYMENT.md#3-windows-1011-wsl-2), không chạy server native |
| macOS | [Build từ mã nguồn](docs/DEPLOYMENT.md#4-macos), chưa kiểm thử |
| VPS Ubuntu/Debian | [systemd, HTTPS với Caddy](docs/DEPLOYMENT.md#7-vps-ubuntudebian--systemd-và-https), cấu hình mẫu chưa triển khai thật |


### Android / Termux — chơi qua Internet

Chạy trong thư mục nội bộ Termux:

```sh
pkg install rust git cloudflared unzip
cd ~
git clone https://github.com/duongdvh/Loto-tet.git
cd Loto-tet
termux-wake-lock
./run.sh
```

Script build release với một tác vụ biên dịch, cài các MP3 còn thiếu, chạy server cổng 3000, đợi kiểm tra sức khỏe và mở Quick Tunnel. Sao chép URL `*.trycloudflare.com` được in ra. Bấm Ctrl+C để dừng server và tunnel, rồi chạy `termux-wake-unlock`. Xem [tài liệu Quick Tunnel](https://developers.cloudflare.com/tunnel/get-started/quick-tunnels/).

### Linux / Termux — chạy nội bộ

Cài Git, Rust/Cargo và unzip trước (xem [Linux PC](docs/DEPLOYMENT.md#2-linux-pc--ubuntu--debian)). Nếu chưa clone, chạy hai dòng đầu; nếu đã clone, vào thư mục gốc repo rồi chạy từ dòng `cargo build`.

```sh
git clone https://github.com/duongdvh/Loto-tet.git
cd Loto-tet
cargo build --locked --release -j 1 -p loto-server --target-dir target
mkdir -p target/release/so
unzip -n crates/server/assets/loto-tet-giong-ho-1-90.zip -d target/release/so
./target/release/loto-server
```

Lệnh giải nén cần `unzip`; có thể bỏ qua nếu chỉ muốn chơi không tiếng. Mở [http://127.0.0.1:3000/](http://127.0.0.1:3000/) trên máy chạy server. Các thiết bị cùng Wi-Fi có thể dùng địa chỉ IP LAN của máy chủ, cổng 3000.

Không cần npm install để chạy giao diện. Nội dung `web/` được nhúng vào binary khi build.

## Cách chơi

1. Chủ xị nhập tên rồi nhấn **Tạo phòng**.
2. Gửi mã phòng hoặc nhấn **Chia sẻ link**. Bạn bè nhập tên, mã phòng và chọn **Người chơi** hoặc **Khán giả**.
3. Chủ xị chọn luật ván, nhịp quay và tùy chọn. Người chơi bấm xác nhận 1–3 tờ.
4. Khi có ít nhất hai người kết nối, không Chờ và đã chọn tờ (mọi người đang kết nối và không Chờ đều phải chọn tờ), chủ xị nhấn **Bắt đầu**.
5. Dằn những số đã quay trên tờ của mình. Khi vừa đủ điều kiện thắng, chọn tờ muốn báo rồi nhấn **KINH!**.
6. Xem kết quả; chủ xị chọn **Ván mới** hoặc **Chốt buổi**.

Ví dụ: ở luật Truyền thống, khi số mới hoàn thành hàng gồm 5 số trên tờ, chọn tờ đó và báo KINH ngay. Các báo hợp lệ cùng lượt trong cửa sổ xét kinh được tính đồng thắng.

### Chơi trên iPhone

1. Mở link HTTPS của phòng trong Safari. Nếu chủ xị đưa mã QR, quét bằng Camera rồi mở link.
2. Nhập tên và chọn **Người chơi**. Chọn từ 1 đến 3 tờ, hoặc chọn **Khán giả** để xem bảng số chung.
3. Nếu cần, bấm **Chữ to**. Trong phòng, nút **Bật tiếng hô** điều khiển giọng MP3, nút **Bật âm hiệu ứng** điều khiển tiếng báo kinh. Safari cần thao tác chạm để mở âm thanh.
4. Khi mất mạng, để tab mở để tự vào lại. Nếu đã đóng tab, mở lại cùng địa chỉ và bấm **Vào lại phiên** trong vòng 30 phút kể từ lúc server phát hiện mất kết nối.

iPhone chạy giao diện trong Safari. Máy Linux hoặc Android có Termux chạy máy chủ Rust. Nếu cùng Wi-Fi, mở IP nội bộ của máy chủ kèm cổng `3000`. Nếu khác mạng, dùng URL HTTPS của tunnel.

## Cấu hình

| Thiết lập | Giá trị / vị trí |
| --- | --- |
| Địa chỉ server | `0.0.0.0:3000`, cố định trong `crates/server/src/main.rs` |
| Kiểm tra sức khỏe | `GET /health`, HTTP 204 |
| WebSocket | `/ws`, cùng origin; dùng WSS khi trang chạy HTTPS |
| Nhịp thường | 5–10 giây, mặc định 7 giây; chủ xị chỉnh ở Lobby |
| Siêu tốc / Dê Vàng | Mặc định tắt; chủ xị bật trong Lobby |
| Giọng hô | `so/1.mp3` đến `so/90.mp3` cạnh binary; mặc định `target/release/so/` khi build release |
| Mock | Thêm `?mock=1` vào URL; cùng trình duyệt, không kết nối server thật |

Không có biến môi trường ứng dụng hay file `.env` được khai báo trong repo. Phòng, điểm và phiên lưu trong RAM; khởi động lại server sẽ mất dữ liệu. Token phiên/chủ xị không được đưa vào URL chia sẻ.

Bộ giọng hô dùng HoaiMy cho số lẻ, NamMinh cho số chẵn. Khi di chuyển binary, chuyển cả thư mục `so/` đi cùng; MP3 thiếu không ngăn trò chơi chạy.

## Cấu trúc thư mục

```text
Loto-tet/
├── crates/
│   ├── core/           # Luật chơi, không I/O
│   └── server/         # Axum, WebSocket, bộ giọng hô
├── web/
│   ├── assets/         # Minh họa
│   ├── fonts/          # Font và giấy phép
│   ├── js/             # Ứng dụng và mock server
│   ├── tests/          # Kiểm thử JavaScript
│   ├── index.html
│   ├── styleguide.html
│   ├── app.css
│   └── tokens.css
├── design-system/      # Tài liệu thiết kế
├── docs/               # Triển khai đa môi trường (VN/EN)
├── notes/              # Ghi chú Agent A/B
├── Cargo.toml
├── Cargo.lock
├── CONTRACT.md
├── CONTRIBUTING.md
├── RULES.md
└── run.sh
```

## Kiểm thử

Từ thư mục gốc, với Rust và Node.js đã cài:

```sh
bash -n run.sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
node web/tests/mock-protocol.mjs
node web/tests/mock-modes.mjs
node web/tests/audio-events.mjs
node web/tests/game-sounds.mjs
node web/tests/render-views.mjs
node web/tests/state-effects.mjs
node web/tests/room-experience.mjs
```

Sau khi server thật đã chạy (ở terminal khác), kiểm thử tích hợp:

```sh
node web/tests/real-integration.mjs http://127.0.0.1:3000
```

Có thể thêm `--mode=double_kinh`, `--mode=full_ticket`, `--golden` hoặc `--pause-only` tùy ca kiểm thử. Xem [notes/agent-a.md](notes/agent-a.md) và [notes/agent-b.md](notes/agent-b.md) để biết phạm vi đã xác minh và còn thiếu.

## Lộ trình

- [x] Luật chơi, phòng, kết nối WebSocket và khôi phục phiên.
- [x] Giao diện, mock server, tiếng hô, biểu cảm và hiệu ứng Tết.
- [x] QR mời phòng, Viewer TV, thiệp khoe kinh và hỗ trợ thiết bị — [PR #16](https://github.com/duongdvh/Loto-tet/pull/16) đã merge.
- [ ] Xác minh thêm trên thiết bị thật, gồm 90 MP3 và các chế độ thắng qua tunnel (xem [ghi chú](notes/agent-b.md)).

## Đóng góp

Đọc [CONTRIBUTING.md](CONTRIBUTING.md#tiếng-việt) để biết cách báo lỗi, mở PR và kiểm thử. Tuân thủ [RULES.md](RULES.md), [CONTRACT.md](CONTRACT.md) và ghi chú của agent.

- Bắt đầu từ main mới nhất, tạo nhánh riêng, chỉ sửa file thuộc phạm vi được giao.
- Chạy kiểm thử tương ứng, ghi rõ file thay đổi và cách kiểm tra rồi mở Pull Request vào main.
- Không push thẳng lên main hoặc force-push. Không đưa token/mật khẩu vào repo.
- Không tự thay các file đã khóa hoặc mở rộng giao thức khi chưa được chủ dự án duyệt.

## Câu hỏi thường gặp

**Có cần cài phần mềm trên điện thoại của người chơi không?**  
Không. Chỉ cần trình duyệt và URL máy chủ.

**Tại sao không nghe tiếng hô?**  
Kiểm tra nút bật tiếng hô, tương tác với trang nếu trình duyệt chặn tự phát và kiểm tra tệp trong `so/`. Siêu tốc và mock không phát tiếng hô. Âm hiệu ứng có nút bật/tắt riêng.

**Mất mạng có phải chọn lại tờ không?**  
Nếu khôi phục phiên hợp lệ trong thời gian lưu phiên 30 phút, server giữ tờ, dấu dằn và điểm. Khởi động lại server sẽ mất phiên.

**Vì sao nút Chờ trong ván bị khóa?**  
Chờ chỉ được định nghĩa trong Lobby; nút Chờ kinh trong ván chưa có lệnh trong hợp đồng.

**Có thể mở file HTML trực tiếp hoặc dùng GitHub Pages để chơi thật không?**  
Chơi thật cần server Rust và WebSocket. Có thể xem mock qua HTTP với `?mock=1`; mock chỉ mô phỏng giữa các tab cùng origin, không thay thế backend thật.

## Giấy phép và liên hệ

- **Giấy phép dự án:** [CẦN BỔ SUNG] — chưa có LICENSE ở thư mục gốc; chờ xác nhận loại giấy phép trước khi thêm.
- **Chủ repo / liên hệ GitHub:** [@duongdvh](https://github.com/duongdvh). Báo lỗi và đề xuất qua [GitHub Issues](https://github.com/duongdvh/Loto-tet/issues). Email hoặc kênh liên hệ riêng: [CẦN BỔ SUNG].
- **Cảm ơn:** Agent A/B (xem [notes/](notes/)), [TTSFree](https://ttsfree.com/vn) và [nguồn tham khảo câu rao](https://lotovui.com/blogs/cau-rao-loto-dan-gian-vui-nhon).
- Font đi kèm giấy phép OFL riêng: [Lobster](web/fonts/Lobster-OFL.txt), [Be Vietnam Pro](web/fonts/BeVietnamPro-OFL.txt).
