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


## Bước 6 — lần thử đầu trên Windows (bị chặn tại khởi động)

- Base main: `903cb84b643cb5c0130c4269e3d6c757db2c596b`. Đã đọc RULES.md, CONTRACT.md, code giao diện và server; không thay đổi file ngoài quyền Agent B.
- Build thật trên Windows x64 bằng Rust GNU 1.101.0: `cargo build --offline --locked -p loto-server` thành công (toolchain, MinGW và cache 93 crate kiểm checksum trong thư mục tạm; không sửa Cargo.toml/Cargo.lock).
- Chạy binary `loto-server.exe` thất bại: `Error: Os { code: 3, kind: NotFound, message: "The system cannot find the path specified." }`, exit 1. `GET http://127.0.0.1:3000/health` không kết nối được (ECONNREFUSED).
- **Ghi cho Agent A:** `crates/server/src/game/mod.rs`, hàm `Game::new()`, mở trực tiếp `std::fs::File::open("/dev/urandom")?` trước khi bind HTTP trong `main.rs`. Windows không có thiết bị Unix này và WSL không được cài; README hiện mô tả môi trường Termux/Linux. Cần server Rust chạy thật trên Linux/Termux với URL thử nghiệm, hoặc nếu muốn hỗ trợ Windows thì Agent A đề xuất CSPRNG đa nền tảng theo CONTRACT và xin duyệt các file khóa nếu cần. Không tạo nguồn ngẫu nhiên giả, không thay backend. Đây là blocker môi trường/khả năng chạy Windows, chưa kết luận lỗi giao thức trên Linux.
- Thêm `web/tests/real-integration.mjs`: Node 22+ dùng HTTP và WebSocket thật, không nhập mock, không sửa state server. Kiểm tra health/assets, tạo/vào phòng, 3 vai và dữ liệu riêng, luật tờ, quyền, chọn tờ, cấu hình Siêu tốc, quay số, kinh sai/khóa/thử thách, kinh hợp lệ tính từ các số server đã quay, điểm/hũ, ván mới, resume và chuyển chủ xị. Bài test chấm theo kết quả server, không cố định thứ tự quay; có thể chờ tối đa gần 5 phút. Không log token.
- Cú pháp test mới đạt; đã thử chạy, dừng ngay tại HTTP prerequisite với ECONNREFUSED. Tại lần thử Windows chưa chạy được WebSocket thật; xem kết quả chạy qua tunnel bên dưới. Regression: `node web/tests/render-views.mjs` và `node web/tests/mock-protocol.mjs` đều đạt trên main. Không sửa logic UI khi chưa tái hiện lỗi.

### Cách tiếp tục kiểm thử khi có server thật

1. Agent A chạy từ main trên Linux/Termux: `cargo build --locked -p loto-server`, rồi chạy binary; xác nhận `/health` trả 204.
2. Từ checkout PR (Node 22+): `node web/tests/real-integration.mjs http://127.0.0.1:3000` hoặc URL thử nghiệm do chủ dự án cung cấp. Test tạo phòng riêng, không thay dữ liệu phòng khác.
3. Chrome mở URL server **không có `?mock=1`**; DevTools Network xác nhận WebSocket `/ws` status 101 và không tải `mock-server.js`. Mở riêng Host/Player/Viewer, dùng mã phòng thật; chọn 1–3 tờ, thử cấu hình, Chờ ở Lobby, bắt đầu, dằn, báo kinh, kiểm tra kết quả và ván mới/chốt buổi.
4. Kiểm tra ngắt mạng Host/Player, nối lại, token riêng, trường hợp link chia sẻ, lỗi theo mã; đối chiếu trạng thái giữa các vai và đo tràn ở 320/375/1440px, console không lỗi. Siêu tốc không gọi audio, thiếu MP3 không ngăn hiển thị số.
5. Khi có kết quả thực tế, cập nhật notes và PR; không tự đánh dấu tích hợp đạt hoặc merge trước khi chủ dự án duyệt.

### File đổi trong bước này

- `web/tests/real-integration.mjs`
- `notes/agent-b.md`


### Kết quả bổ sung — server Rust thật qua tunnel (01/01/2027)

- Chủ dự án đã cung cấp URL HTTPS thử nghiệm; tạo các phòng riêng, không sửa trạng thái của phòng người dùng khác và không log token. `GET /health` trả 204; 11 tài nguyên UI (index, styleguide, CSS, JS, WebP, WOFF2) trả 200 và SHA-256 trùng với main `903cb84b`. Tuyến audio ngoài miền `/so/0.mp3` trả 404.
- `node web/tests/real-integration.mjs <URL-server>` (bản kiểm thử ban đầu) chạy thành công: Host/Player/Viewer, 6 tờ riêng và luật 9×9/45 số, chọn 3 tờ, Chờ, quyền, cấu hình, Siêu tốc, quay thật không lặp, dằn số, kinh sai, khóa kinh, thử thách toàn phòng, kinh hợp lệ ở lượt 50, xét kinh, điểm/hũ, ván mới, khôi phục Player và chuyển chủ xị. Exit 0.
- Bổ sung kiểm tra mất kết nối Host: lịch quay tạm dừng, deadline null, nối lại cùng ván, token Host được làm mới, token cũ bị từ chối, chuyển quyền, biểu cảm và rate limit. Chạy riêng bằng `node web/tests/real-integration.mjs <URL-server> --pause-only` trên bản cập nhật: exit 0. Không cần mock.
- Chrome headless với profile riêng, URL server thật không có `?mock=1`: WebSocket 101, thao tác UI tạo phòng, chọn/lưu tờ, Siêu tốc, bắt đầu ván, kinh sai và khóa, reload/nối lại thành công. Màn Home/Lobby/Playing ở 320/375/1440px không tràn ngang.
- Chrome Viewer vào qua URL chia sẻ mã phòng, không thấy tờ riêng/nút kinh/biểu cảm. Nhận lượt quay và trạng thái Claiming thật; ở lượt 46 có hai người thắng cùng lượt, hiển thị đủ hai người và kết quả; chốt buổi hiện danh hiệu. Viewer Lobby/Playing/Claiming/Finished/Chốt buổi ở 320/375/1440px không tràn ngang. Tổng 24 lượt đo bố cục trên server thật, không lỗi console hoặc HTTP trong hai luồng Chrome.
- Không phát hiện lỗi giao thức/UI trong các ca trên. Blocker Windows vẫn giữ để Agent A theo dõi; không cản trở tích hợp trên server đang chạy. Chưa kiểm tra thật mọi biên: hết 90 số, timeout phiên 30 phút, tự chuyển Host sau 60 giây, giới hạn số người, Full tờ/Kinh đôi và Dê Vàng, âm thanh nhịp thường/MP3 thật; không đánh dấu các ca này đạt. Player được kiểm tra qua giao thức thật; Host và Viewer thao tác qua trình duyệt.
- Bài kiểm thử chính và ca pause đã chạy độc lập; chạy mặc định bản mở rộng sẽ thực hiện cả hai. Không sửa logic sản phẩm, vì không có lỗi tái hiện trong phạm vi kiểm thử. Giữ PR #8 mở, chờ chủ dự án duyệt.


## Bước 6B — tiếng hô số, biểu cảm và ba luật

- Base main sau squash PR #8: `01c4d16f6a6ace472e8ba8d703c4be1f83d79e9b`. Chỉ thay đổi web/ và notes/agent-b.md.
- `draw-audio.js`: phát đường dẫn `/so/{n}.mp3` khi snapshot trực tuyến có lượt mới; không phát lại lịch sử, không gọi audio khi Siêu tốc/mock, tắt khi mất mạng, kết thúc hoặc tạm dừng Host. File thiếu, lỗi media hoặc autoplay bị từ chối không chặn render hay WebSocket. Chủ xị mặc định bật; Player/Viewer mặc định tắt, có thể bật/tắt tiếng riêng. Lựa chọn tạm thời trên tab trong phiên hiện tại; reload trở về mặc định theo vai. Khi chuyển Host, mặc định tự theo vai; lựa chọn tường minh vẫn được giữ trong tab.
- Biểu cảm có đủ ở Lobby/Playing/Claiming/Finished trước chốt buổi cho Host/Player (kể cả Chờ); Viewer không gửi, vẫn nhận event. Hai vùng thông báo `reaction` và `claim_challenge` độc lập, hiển thị tên thành viên và thử thách bằng textContent để không chèn HTML. Tự hết hạn; xóa khi nối lại/đổi ván, không phát lại event cũ; private.challenge vẫn hiển thị cho người kinh sai. Dùng đúng message CONTRACT, không thêm message hay đổi quyền ở server.
- Thêm `web/tests/audio-events.mjs`: test mặc định vai, opt-in, mute, đường dẫn số, chống phát lặp/reconnect, Siêu tốc, mock, lỗi tải/auto-play và nội dung sự kiện. Thêm `web/tests/mock-modes.mjs` dùng fixture chỉ trong test: Kinh đôi (một hàng sai, hai hàng đúng), Full tờ (44 sai, 45 đúng), Dê Vàng bí mật đến lúc quay; vàng không phải lượt thắng không thưởng, vàng đúng lượt thắng cộng base riêng; Full tờ trùng kinh chia hũ và danh hiệu.
- Mở rộng `web/tests/real-integration.mjs` hỗ trợ `--mode=double_kinh`, `--mode=full_ticket` và `--golden`, kiểm tra số hàng vừa đủ, điểm Dê Vàng và hũ theo kết quả server thật. Cú pháp đạt; chưa chạy các chế độ mới trên server Rust vì tunnel đã cung cấp ở bước 6 trả HTTP 530. Không kết luận lỗi backend từ tunnel này. Không có bản MP3 thật để xác nhận nghe được tiếng hô; đã test đường dẫn, lỗi và chính sách tiếng bằng đơn vị; browser chính sách autoplay có thể yêu cầu tương tác.
- Kết quả Node: `audio-events.mjs`, `mock-modes.mjs`, `mock-protocol.mjs`, `render-views.mjs` đều exit 0. Chrome headless profile riêng `?mock=1`: ba tab Host/Player/Viewer, mặc định và toggle tiếng đúng, biểu cảm Lobby nhận ở cả phòng, thử thách kinh sai hiện ở cả ba vai, biểu cảm không ghi đè thử thách; 12 lượt đo Host Lobby/Playing, Player Playing, Viewer Playing tại 320/375/1440 px không tràn ngang, 0 lỗi console và 0 request `/so/` trong mock/Siêu tốc.
- Chạy lại khi có server thật (Node 22+): `node web/tests/real-integration.mjs <URL> --mode=double_kinh --golden`, `node web/tests/real-integration.mjs <URL> --mode=full_ticket --golden`, `node web/tests/real-integration.mjs <URL> --golden`. Số vàng thắng ngẫu nhiên nên bonus chỉ xảy ra nếu lượt thắng là số vàng; fixture đã kiểm tra xác định cả trường hợp có/không thưởng. Kiểm tra âm thanh nhịp thường trên Chrome với file MP3 do Agent A đặt cạnh binary, và một số không có file; bắt buộc số vẫn hiển thị qua WebSocket.
- File đổi: web/index.html, web/app.css, web/js/app.js, web/js/views.js, web/js/draw-audio.js, web/js/room-events.js, web/tests/audio-events.mjs, web/tests/mock-modes.mjs, web/tests/render-views.mjs, web/tests/real-integration.mjs, notes/agent-b.md. Không sửa backend hoặc file khóa; chờ duyệt PR.

## Hiệu ứng gánh lô tô

- Base `c9e5c816ea8bea04ef28393468cacb8535aa52c3`. Agent A ghi hoàn tất kiểm thử biên trên Linux ở nhánh `agent-a/websocket-boundary-audit` (commit `d4534154`); nhánh đó chưa vào main tại thời điểm bắt đầu. Không sửa CONTRACT hoặc backend.
- Lồng cầu chuyển động trong Playing và dừng khi chủ xị mất kết nối; vật dằn chỉ rơi sau snapshot xác nhận dấu mới; pháo giấy chỉ hiện khi chuyển sang kết quả có người thắng, không phát lại khi nối phiên. Hỗ trợ `prefers-reduced-motion`, hiệu ứng trang trí không cản thao tác.
- `node web/tests/state-effects.mjs`, `audio-events.mjs`, `mock-modes.mjs`, `mock-protocol.mjs`, `render-views.mjs` đều đạt; test hiệu ứng gồm marker, người thắng, reconnect, không thắng và reduced motion. Kiểm tra XSS hiện có cho tên qua render và sự kiện; không kết luận đây là kiểm toán bảo mật toàn diện.
- Lần này không xác nhận responsive, console hoặc hình ảnh trong browser: Chromium wrapper tồn tại nhưng binary `/usr/lib/chromium/chromium` thiếu, Playwright không khởi động. Chưa có server/tunnel đang chạy hay môi trường Rust để kiểm tra đồng bộ thật và nghe 90 MP3 thật; test âm thanh chỉ mô phỏng. Cần mở `?mock=1` ở 320/375/1440px, kiểm tra console, hiệu ứng và reduced motion; sau đó dùng server thật, Host/Player/Viewer, thử reconnect, Siêu tốc và nghe MP3.
- File đổi: `web/app.css`, `web/js/app.js`, `web/js/views.js`, `web/js/state-effects.js`, `web/tests/state-effects.mjs`, `notes/agent-b.md`.


### Rebase hiệu ứng lên main mới nhất

- Main `378bc76a85c285a623f2fae5609dfca45fa72023`; phát lại commit `6a67a5035a722720dc0c4e66749e467cc7f3b788` của nhánh `agent-b/tet-motion` trên nhánh mới `agent-b/tet-motion-rebased`. Main đã chứa các thay đổi kiểm thử biên của Agent A; so sánh hai phía từ merge base cho thấy không trùng file, không xung đột. Không force-push, không thay nhánh/PR cũ, không sửa backend hay CONTRACT.
- Node 26: `state-effects.mjs`, `audio-events.mjs`, `mock-modes.mjs`, `mock-protocol.mjs`, `render-views.mjs` đều đạt; cú pháp `real-integration.mjs` đạt. Test audio gồm mở khóa từ tương tác, tái sử dụng context, hủy clip cũ và reconnect.
- Chrome headless với profile riêng, `?mock=1`: thao tác tạo phòng, Player vào, chọn tờ, Siêu tốc, bắt đầu, lồng cầu quay và dằn số đã xác nhận; reduced motion tắt chuyển động. Home/Host Lobby/Host Playing/Player Playing kiểm tra 320/375/1440 px không tràn ngang.
- Chrome dùng fixture test-only render trực tiếp từ code UI: Viewer Playing và Finished cũng không tràn ở ba kích thước (tổng 18 lượt đo); tạm dừng Host không quay, 24 mảnh pháo giấy chỉ ở chuyển trạng thái thắng, không chặn thao tác, không replay khi khôi phục; reduced motion không rơi marker/không pháo giấy. Tên chứa markup được hiển thị dạng text, không tạo img từ chuỗi XSS trong fixture. 0 lỗi console, 0 request audio ở các ca mock. Không phải kiểm toán XSS toàn diện; chưa kiểm thử MP3 hoặc WebSocket Rust thật trong lần này.
- File thay đổi: `web/app.css`, `web/js/app.js`, `web/js/views.js`, `web/js/state-effects.js`, `web/tests/state-effects.mjs`, `notes/agent-b.md`. Bước 2 (QR, Viewer TV, thiệp canvas, hỗ trợ thiết bị) chưa triển khai; chờ chủ dự án merge PR này.

## Bước 2 – Mời phòng, Viewer TV, thiệp khoe kinh và hỗ trợ thiết bị

- Base main `9e66945e74088c70227b16052d443245760a3182` sau squash PR #14. PR #13 đã đóng không merge, giữ nhánh `agent-b/tet-motion`. Chỉ thay đổi web và notes Agent B, giữ nguyên CONTRACT và backend.
- QR tạo trong trình duyệt từ origin và mã phòng công khai; bỏ username/password, path, query và fragment cũ; chỉ giữ room và mock=1 khi đang thử mock. Dùng qrcode-generator 2.0.4 lưu nội bộ, MIT, không CDN. Chia sẻ link dùng cùng quy tắc.
- Viewer có bảng đủ 90 số, đánh dấu số đã quay, số hiện tại, Dê Vàng; kết quả có nút xuất thiệp PNG 1080×1080 cho người thắng đã được server xác nhận. Canvas dùng dữ liệu công khai, không chứa token. Chữ to lưu cục bộ; wake lock khi đang chơi/xét kinh và trang hiển thị, giải phóng khi nghỉ/mất kết nối/ẩn trang; rung khi gửi báo KINH, bỏ qua nếu API không hỗ trợ. Không thêm message.
- Node 26: `room-experience.mjs`, `state-effects.mjs`, `audio-events.mjs`, `mock-modes.mjs`, `mock-protocol.mjs`, `render-views.mjs` đạt; kiểm tra cú pháp `real-integration.mjs` đạt. Test QR loại token, ma trận/quiet zone, Viewer 90 số, dữ liệu thiệp, wake lock lifecycle và fallback, XSS tên (không phải audit toàn diện).
- Chrome headless: Home và Lobby QR thao tác thật qua `?mock=1`; Viewer Playing và Finished dùng fixture test-only từ cùng code render. Home, Lobby QR, Lobby chữ to, Viewer, Viewer chữ to, Finished tại 320/375/1440 px: 18 lượt đo không tràn ngang; 0 lỗi console; QR canvas có pixel đen; Viewer 90 ô, số hiện tại 90; tải PNG thật 1080×1080 thành công. Chưa kiểm thử quét QR bằng điện thoại vật lý, wake lock/rung trên thiết bị thật, hoặc backend Rust/tunnel thật trong bước này.
- File đổi: `web/index.html`, `web/app.css`, `web/js/app.js`, `web/js/views.js`, `web/js/invite-qr.js`, `web/js/viewer-board.js`, `web/js/winner-card.js`, `web/js/device-support.js`, `web/vendor/qrcode-generator.js`, `web/vendor/LICENSE-qrcode-generator.txt`, `web/vendor/README.md`, `web/tests/room-experience.mjs`, `web/tests/render-views.mjs`, `notes/agent-b.md`.
