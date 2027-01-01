<div align="right">
  <a href="#tiếng-việt">Tiếng Việt</a> ·
  <a href="#english">English</a>
</div>

# Đóng góp / Contributing

## Tiếng Việt

Cảm ơn bạn đã quan tâm tới Loto-tet! Hãy đọc [README](README.md), [RULES.md](RULES.md) và [CONTRACT.md](CONTRACT.md) trước khi thay đổi dự án. Hai file quy tắc và hợp đồng là nguồn chính thức; tài liệu này không thay đổi chúng.

### Báo lỗi hoặc đề xuất

Mở [GitHub Issue](https://github.com/duongdvh/Loto-tet/issues), mô tả ngắn gọn vấn đề, môi trường (Termux/Linux, trình duyệt), các bước tái hiện, kết quả mong đợi và kết quả thực tế. Với giao diện, đính kèm ảnh chụp nếu có. Không đăng token phiên, token chủ xị hoặc mật khẩu.

### Phạm vi và quy trình

| Vai trò | Phạm vi được sửa theo RULES.md |
| --- | --- |
| Agent A (backend) | `crates/`, `README.md`, `run.sh`, `notes/agent-a.md` |
| Agent B (frontend) | `web/`, `design-system/`, `notes/agent-b.md` |

Người đóng góp cần thống nhất phạm vi với chủ dự án trước khi sửa. Nếu cần thay file ngoài phạm vi, ghi yêu cầu vào notes tương ứng và báo chủ dự án. Các file khóa `RULES.md`, `CONTRACT.md`, `Cargo.toml` gốc và `Cargo.lock` chỉ thay đổi khi chủ dự án duyệt.

1. Clone repo (hoặc fork rồi clone fork nếu không có quyền ghi), lấy main mới nhất và tạo một nhánh riêng cho mỗi bước.
2. Thực hiện thay đổi nhỏ, đúng phạm vi; nếu có xung đột, dừng và báo theo RULES.md.
3. Chạy kiểm thử liên quan, ghi rõ file thay đổi và cách kiểm tra trong notes tương ứng.
4. Commit bằng tiền tố `a:` cho Agent A hoặc `b:` cho Agent B; chỉ stage đúng các file thay đổi cần thiết. Không dùng `git add .`, `git reset --hard` hoặc force-push.
5. Push nhánh của mình và mở Pull Request tới `main`; chủ dự án duyệt và merge. Không push trực tiếp vào `main`.

Ví dụ cho người có quyền ghi repo, sau khi được phân công:

```sh
git clone https://github.com/duongdvh/Loto-tet.git
cd Loto-tet
git switch main
git pull --ff-only origin main
git switch -c agent-a/example-fix
```

Đổi tên nhánh phù hợp với agent và công việc thực tế.

### Kiểm thử và chất lượng

- Agent A: chạy kiểm tra Rust bên dưới; server quyết định quay số, tạo tờ, xét kinh và điểm.
- Agent B: chạy test JavaScript, mở `?mock=1` kiểm tra console. Với thay đổi giao diện, kiểm tra kích thước 320/375/1440 px, thao tác và giảm chuyển động khi liên quan. Nếu có server thật, kiểm tra WebSocket và các vai liên quan.
- Tuân theo quy ước đặt tên trong RULES.md; giao tiếp JSON snake_case; chữ giao diện tiếng Việt có dấu. Không tự thêm WebSocket message ngoài CONTRACT.md.
- Chỉ chơi điểm vui, không tiền thật. Không đưa thông tin bí mật vào repo, PR hoặc log.

Từ thư mục gốc (cần Rust/Rustfmt/Clippy và Node.js 22+):

```sh
bash -n run.sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
node web/tests/mock-protocol.mjs
node web/tests/mock-modes.mjs
node web/tests/audio-events.mjs
node web/tests/render-views.mjs
node web/tests/state-effects.mjs
```

Xem [hướng dẫn cài đặt](README.md#cài-đặt) để chạy server. Khi server thật đã sẵn sàng, có thể chạy `node web/tests/real-integration.mjs http://127.0.0.1:3000`. Nêu rõ kiểm thử nào chưa chạy được, không đánh dấu đạt nếu chưa xác minh.

### Checklist Pull Request

- [ ] Đúng phạm vi, tuân thủ RULES.md và CONTRACT.md.
- [ ] Mô tả thay đổi, lý do và file đã sửa.
- [ ] Ghi kết quả kiểm thử thực tế và giới hạn còn lại.
- [ ] Không chứa token, mật khẩu hoặc dữ liệu bí mật.
- [ ] Chờ chủ dự án duyệt và merge.

## English

Thank you for your interest in Loto-tet! Read the [README](README.en.md), [RULES.md](RULES.md), and [CONTRACT.md](CONTRACT.md) before changing the project. The rules and protocol files are authoritative; this guide does not override them.

### Report a bug or request an enhancement

Open a [GitHub Issue](https://github.com/duongdvh/Loto-tet/issues) with a short description, environment (Termux/Linux, browser), reproduction steps, expected behavior, and actual behavior. Include a screenshot for UI issues if available. Never post session tokens, host tokens, or passwords.

### Scope and workflow

| Role | Allowed paths under RULES.md |
| --- | --- |
| Agent A (backend) | `crates/`, `README.md`, `run.sh`, `notes/agent-a.md` |
| Agent B (frontend) | `web/`, `design-system/`, `notes/agent-b.md` |

Agree on the scope with the project owner before editing. If a file outside the scope needs modification, record the request in the relevant notes and notify the owner. Locked files `RULES.md`, `CONTRACT.md`, root `Cargo.toml`, and `Cargo.lock` may be changed only with owner approval.

1. Clone the repository (or fork and clone your fork if you lack write access), fetch the latest main, and create a separate branch for each step.
2. Make small, scoped changes; stop and report conflicts in accordance with RULES.md.
3. Run relevant tests and record changed files and verification steps in the relevant notes.
4. Use the `a:` prefix for Agent A commits or `b:` for Agent B; stage only the intended changed files. Do not use `git add .`, `git reset --hard`, or force-push.
5. Push your branch and open a pull request targeting `main`; the project owner reviews and merges. Do not push directly to `main`.

Example for repository collaborators with write access, after assignment:

```sh
git clone https://github.com/duongdvh/Loto-tet.git
cd Loto-tet
git switch main
git pull --ff-only origin main
git switch -c agent-a/example-fix
```

Choose a branch name appropriate to the agent and actual task.

### Testing and quality

- Agent A: run the Rust checks below; the server controls draws, tickets, claims, and scores.
- Agent B: run JavaScript tests and check the console using `?mock=1`. For UI changes, check 320/375/1440 px layouts, interactions, and reduced motion where relevant. When a real server is available, check WebSocket and relevant roles.
- Follow the naming conventions in RULES.md; use snake_case for JSON and accented Vietnamese for UI text. Do not add WebSocket messages outside CONTRACT.md.
- Use fun points only, not real money. Keep secrets out of the repository, pull requests, and logs.

From the repository root (requires Rust/Rustfmt/Clippy and Node.js 22+):

```sh
bash -n run.sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
node web/tests/mock-protocol.mjs
node web/tests/mock-modes.mjs
node web/tests/audio-events.mjs
node web/tests/render-views.mjs
node web/tests/state-effects.mjs
```

See the [installation instructions](README.en.md#installation) to run the server. Once the real server is ready, you can run `node web/tests/real-integration.mjs http://127.0.0.1:3000`. Report tests that could not run; never claim unverified results.

### Pull request checklist

- [ ] Within scope and compliant with RULES.md and CONTRACT.md.
- [ ] Describe changes, rationale, and changed files.
- [ ] Report actual test results and outstanding limitations.
- [ ] No tokens, passwords, or other secrets.
- [ ] Await project-owner review and merge.
