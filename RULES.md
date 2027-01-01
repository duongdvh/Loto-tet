A. PHÂN QUYỀN
1. Agent A chỉ sửa: crates/, README.md, run.sh, notes/agent-a.md.
2. Agent B chỉ sửa: web/, design-system/, notes/agent-b.md.
3. RULES.md, CONTRACT.md, Cargo.toml gốc, Cargo.lock bị khóa sau bước dựng khung, chỉ đổi khi chủ dự án duyệt.
4. Cần đổi file ngoài quyền: ghi yêu cầu vào file notes của mình và báo chủ dự án.

B. ĐỒNG BỘ GITHUB
1. Mỗi bước bắt đầu từ main mới nhất.
2. Agent A và Agent B: mỗi bước tạo một nhánh riêng từ main, commit đúng file thuộc quyền mình (tiền tố "a:" hoặc "b:") và mở một Pull Request vào main; chủ dự án duyệt và merge.
3. Không push thẳng lên main. Cấm push --force, reset --hard, git add .
4. Có xung đột thì dừng và báo, không tự giải quyết.
5. Không đưa token, mật khẩu vào kho.

C. ĐẶT TÊN
1. Tên trong code bằng tiếng Anh; chữ hiển thị bằng tiếng Việt có dấu.
2. Từ dùng thống nhất: room, player, host, viewer, ticket, draw, claim, waiting, mode, pot.
3. Rust: hàm, biến, module snake_case; kiểu PascalCase; hằng SCREAMING_SNAKE_CASE.
4. JavaScript: hàm, biến camelCase; class PascalCase; hằng SCREAMING_SNAKE_CASE; file kebab-case.
5. CSS, id HTML: kebab-case, tiền tố theo thành phần.
6. Hàm bắt đầu bằng động từ; boolean bắt đầu bằng is, has, can; tên kèm đơn vị (draw_interval_ms).
7. WebSocket: type và trường JSON dùng snake_case ở cả hai phía; mã lỗi SCREAMING_SNAKE_CASE.

D. CHẤT LƯỢNG
1. Server quyết định quay số, tạo tờ, kiểm tra kinh, điểm.
2. Không unwrap, expect, panic trong code chạy thật. Không TODO, code giả. Không bịa crate hay API.
3. Mỗi phòng một task giữ trạng thái, giao tiếp qua channel.
4. Hàm khoảng 50 dòng trở xuống, file khoảng 400 dòng trở xuống, không lặp code.
5. Agent A chạy cargo fmt, clippy -D warnings, test. Agent B mở web với ?mock=1, không lỗi console.
6. Chỉ chơi điểm vui, không tiền thật.
7. Cuối mỗi bước liệt kê file đã đổi và cách kiểm tra.
