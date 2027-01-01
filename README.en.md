<div align="right">
  <a href="README.md"><img src="https://img.shields.io/badge/Tiếng_Việt-red" alt="Tiếng Việt"></a>
  <a href="README.en.md"><img src="https://img.shields.io/badge/English-blue" alt="English"></a>
</div>

<div align="center">
  <img src="web/assets/goat.webp" width="320" alt="Loto-tet mascot">
  <h1>Loto-tet</h1>
  <p>A multiplayer Vietnamese Tết lô tô (bingo-style) game bringing the fairground experience to your browser.</p>
  <img src="https://img.shields.io/badge/Rust-2021-orange" alt="Rust 2021">
  <img src="https://img.shields.io/badge/Axum-0.8-blue" alt="Axum 0.8">
  <img src="https://img.shields.io/badge/WebSocket-real--time-2E6B3F" alt="WebSocket">
  <img src="https://img.shields.io/badge/Android-Termux-black" alt="Android / Termux">
</div>

**For fun points only; no real money.**

## Demo

After [starting the server](#installation), open the [game](http://127.0.0.1:3000/), [styleguide](http://127.0.0.1:3000/styleguide.html), or [mock mode](http://127.0.0.1:3000/?mock=1) on the server device. With Termux and Quick Tunnel, share the HTTPS URL printed in the terminal to play from another device.

- Actual interface screenshot/GIF: **[CẦN BỔ SUNG]** (to be added). The image above is the existing repository mascot, not a screenshot.
- Permanent public demo URL: **[CẦN BỔ SUNG]** (to be added). Quick Tunnel only provides a URL for the current session.

## Table of contents

- [Introduction](#introduction)
- [Features](#features)
- [Technology](#technology)
- [System requirements](#system-requirements)
- [Installation](#installation)
- [How to play](#how-to-play)
- [Playing on iPhone](#playing-on-iphone)
- [Configuration](#configuration)
- [Directory structure](#directory-structure)
- [Testing](#testing)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [FAQ](#faq)
- [License and contact](#license-and-contact)

## Introduction

Loto-tet digitizes the traditional Tết lô tô game so families, friends, and groups can create rooms, mark numbers, and follow results together in a browser. The host runs the round; players choose tickets and claim wins; viewers watch without tickets.

The server maintains state, draws numbers, and calculates scores; browsers receive updates via WebSocket. The rules and protocol are described in [CONTRACT.md](CONTRACT.md) (Vietnamese).

## Features

- Six-character room codes, shareable links, up to 50 Host/Player slots (including the host) and three viewers per room.
- Choose 1–3 of six offered tickets per player. Each 9×9 ticket has 45 numbers; draws are unique from 1 to 90.
- Three win conditions, two independent options, a five-second shared-win window, scores, a bonus point pot, and end-of-session awards.
- Corn or wooden markers; waiting in the lobby; false-claim challenges and reactions.
- Animated draw cage, falling markers, and confetti; respects system reduced-motion preferences.
- Support for 90 spoken-number MP3s. Number calls and game sound effects have separate per-device toggles; number calls are enabled for the host by default.
- Resume a session within 30 minutes of server-detected disconnection; pause scheduled draws when the host disconnects and support host transfer.

- Local invite QR without tokens, TV Viewer 1–90 board, 1080×1080 winner PNG, large text, wake lock/vibration when supported.

| Win condition / option | Rule |
| --- | --- |
| Traditional (Truyền thống) | Complete one row (five numbers). |
| Double win (Kinh đôi) | Complete two rows on the same ticket. |
| Full ticket (Full tờ) | Complete all 45 numbers; winners share the bonus pot. |
| Speed mode (Siêu tốc) | Draw every three seconds without spoken calls. |
| Golden Goat (Dê Vàng) | Add points equal to the base award if the golden number creates the win. |

The win condition must be newly achieved on the current number. Manual markers help tracking but do not determine the outcome. Speed mode and Golden Goat can be enabled independently or together with any win condition.

## Technology

| Component | Technology |
| --- | --- |
| Game rules | Rust 2021, `loto-core` crate |
| Server | Axum 0.8, Tokio, Serde/JSON |
| Real-time communication | WebSocket |
| Interface | Vanilla HTML, CSS, JavaScript, RustEmbed |
| Design | Lobster, Be Vietnam Pro, local assets |
| Deployment | Termux (Android), Cloudflare Quick Tunnel |

## System requirements

- Server: Android/Termux or Linux; Windows via WSL 2 and macOS have separate instructions (not directly verified), and Ubuntu/Debian VPS has an example deployment configuration. Rust/Cargo compatible with `Cargo.lock`, Git, and Bash are required; minimum Rust version: [CẦN BỔ SUNG] (to be added).
- `cloudflared` for Internet tunneling and `unzip` for extracting the voice pack.
- Players: a modern browser supporting WebSocket and JavaScript modules, with access to the server. Rust is not required on player-only devices.
- Development: Node.js 22+ for JavaScript tests; Rustfmt and Clippy for Rust checks.

Native Windows server execution is not currently supported: the source reads `/dev/urandom`. See [Agent B's notes](notes/agent-b.md).

## Installation

**Full guide:** [Multi-environment deployment](docs/DEPLOYMENT.en.md).

| Environment | Guide |
| --- | --- |
| Android / Termux | [Quick Tunnel](docs/DEPLOYMENT.en.md#1-android--termux) or LAN |
| Linux PC (Ubuntu/Debian) | [Install Rust and build](docs/DEPLOYMENT.en.md#2-linux-pc--ubuntu--debian) |
| Windows 10/11 | [WSL 2](docs/DEPLOYMENT.en.md#3-windows-1011-wsl-2), no native server |
| macOS | [Build from source](docs/DEPLOYMENT.en.md#4-macos), not tested |
| Ubuntu/Debian VPS | [systemd, HTTPS with Caddy](docs/DEPLOYMENT.en.md#7-ubuntudebian-vps--systemd-and-https), example not deployed to a real VPS |


### Android / Termux — play over the Internet

Run in Termux's internal home directory:

```sh
pkg install rust git cloudflared unzip
cd ~
git clone https://github.com/duongdvh/Loto-tet.git
cd Loto-tet
termux-wake-lock
./run.sh
```

The script builds a release with one compilation job, installs missing MP3s, starts the server on port 3000, waits for its health check, and opens a Quick Tunnel. Copy the printed `*.trycloudflare.com` URL. Press Ctrl+C to stop the server and tunnel, then run `termux-wake-unlock`. See the [Quick Tunnel documentation](https://developers.cloudflare.com/tunnel/get-started/quick-tunnels/).

### Linux / Termux — local server

Install Git, Rust/Cargo, and unzip first (see [Linux PC](docs/DEPLOYMENT.en.md#2-linux-pc--ubuntu--debian)). If the repository is not cloned yet, run the first two lines; otherwise enter the repository root and start from `cargo build`.

```sh
git clone https://github.com/duongdvh/Loto-tet.git
cd Loto-tet
cargo build --locked --release -j 1 -p loto-server --target-dir target
mkdir -p target/release/so
unzip -n crates/server/assets/loto-tet-giong-ho-1-90.zip -d target/release/so
./target/release/loto-server
```

Extraction requires `unzip`; skip it if you only want to play without audio. Open [http://127.0.0.1:3000/](http://127.0.0.1:3000/) on the server device. Devices on the same Wi-Fi can use the server's LAN IP address on port 3000.

No npm install is required for the interface. The `web/` contents are embedded into the binary at build time.

## How to play

1. The host enters a name and clicks **Tạo phòng** (Create room).
2. Send the room code or click **Chia sẻ link** (Share link). Friends enter their name and room code and choose **Người chơi** (Player) or **Khán giả** (Viewer).
3. The host selects the round rules, draw interval, and options. Players confirm 1–3 tickets.
4. With at least two connected, non-waiting players who have selected tickets (all connected, non-waiting players must select tickets), the host clicks **Bắt đầu** (Start).
5. Mark drawn numbers on your tickets. As soon as the win condition is met, select the relevant tickets and click **KINH!** (Claim).
6. View results; the host selects **Ván mới** (New round) or **Chốt buổi** (End session).

Example: in Traditional mode, when a new number completes a five-number row on your ticket, select that ticket and claim immediately. Valid claims for the same draw within the claim window are counted as shared wins.

### Playing on iPhone

1. Open the room's HTTPS link in Safari. If the host shares a QR code, scan it with Camera and open the link.
2. Enter your name and select **Player**. Choose one to three tickets, or select **Viewer** to watch the common number board.
3. Use **Large text** if needed. Number calls and game sound effects have separate toggles. Safari requires a tap to unlock audio.
4. If your connection drops, leave the tab open to reconnect automatically. If you close the tab, reopen the same address and select the rejoin option within 30 minutes of the server detecting the disconnection.

The iPhone runs the browser client; a Linux or Android/Termux machine runs the Rust server. On the same Wi-Fi network, use the server's local IP and port `3000`. From another network, use the tunnel's HTTPS URL.

## Configuration

| Setting | Value / location |
| --- | --- |
| Server address | `0.0.0.0:3000`, fixed in `crates/server/src/main.rs` |
| Health check | `GET /health`, HTTP 204 |
| WebSocket | `/ws`, same origin; WSS when using HTTPS |
| Normal interval | 5–10 seconds, default 7; host configures in lobby |
| Speed / Golden Goat | Off by default; host enables in lobby |
| Voice calls | `so/1.mp3` through `so/90.mp3` next to the binary; `target/release/so/` for release builds |
| Mock | Add `?mock=1` to the URL; same browser, no real server connection |

No application environment variables or `.env` file are declared in the repository. Rooms, scores, and sessions live in RAM; restarting the server loses this data. Session/host tokens must not be included in shared URLs.

The voice pack uses HoaiMy for odd numbers and NamMinh for even numbers. When moving the binary, move its `so/` directory with it; missing MP3s do not prevent gameplay.

## Directory structure

```text
Loto-tet/
├── crates/
│   ├── core/           # Game rules, no I/O
│   └── server/         # Axum, WebSocket, voice pack
├── web/
│   ├── assets/         # Illustration
│   ├── fonts/          # Fonts and licenses
│   ├── js/             # Application and mock server
│   ├── tests/          # JavaScript tests
│   ├── index.html
│   ├── styleguide.html
│   ├── app.css
│   └── tokens.css
├── design-system/      # Design documentation
├── docs/               # Multi-environment deployment (VN/EN)
├── notes/              # Agent A/B notes
├── Cargo.toml
├── Cargo.lock
├── CONTRACT.md
├── CONTRIBUTING.md
├── RULES.md
└── run.sh
```

## Testing

From the repository root, with Rust and Node.js installed:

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

Once the real server is running (in another terminal), run the integration test:

```sh
node web/tests/real-integration.mjs http://127.0.0.1:3000
```

Add `--mode=double_kinh`, `--mode=full_ticket`, `--golden`, or `--pause-only` as appropriate. See [notes/agent-a.md](notes/agent-a.md) and [notes/agent-b.md](notes/agent-b.md) for verified and outstanding coverage.

## Roadmap

- [x] Game rules, rooms, WebSocket connections, and session recovery.
- [x] Interface, mock server, voice calls, reactions, and Tết effects.
- [x] Invite QR, TV Viewer, victory cards, and device support — [PR #16](https://github.com/duongdvh/Loto-tet/pull/16) merged.
- [ ] Further verification on real devices, including all 90 MP3s and win modes over the tunnel (see [notes](notes/agent-b.md)).

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md#english) for reporting bugs, opening pull requests, and testing. Follow [RULES.md](RULES.md), [CONTRACT.md](CONTRACT.md), and agent notes.

- Start from the latest main, create a separate branch, and modify only files within the assigned scope.
- Run relevant tests, document changed files and verification steps, then open a pull request to main.
- Do not push directly to main or force-push. Do not put tokens or passwords in the repository.
- Do not modify locked files or extend the protocol without project-owner approval.

## FAQ

**Do players need to install software on their phones?**  
No. They only need a browser and the server URL.

**Why can't I hear the calls?**  
Check the number-call toggle, interact with the page if autoplay is blocked, and check the files in `so/`. Speed mode and mock mode do not play spoken calls. Game sound effects have a separate toggle.

**Do I need to choose tickets again if I lose my connection?**  
If you resume a valid session within the 30-minute retention window, the server retains tickets, markers, and scores. Restarting the server loses sessions.

**Why is the waiting button disabled during a round?**  
Waiting is defined only in the lobby; the in-round waiting-for-win button does not yet have a protocol command.

**Can I open the HTML directly or use GitHub Pages to play the real game?**  
Real gameplay requires the Rust server and WebSocket. You can preview mock mode over HTTP using `?mock=1`; it simulates same-origin browser tabs and is not a replacement for the real backend.

## License and contact

- **Project license:** [CẦN BỔ SUNG] — no root LICENSE currently; the license type needs confirmation before adding one.
- **Repository owner / GitHub contact:** [@duongdvh](https://github.com/duongdvh). Report bugs and suggestions via [GitHub Issues](https://github.com/duongdvh/Loto-tet/issues). Email or dedicated contact channel: [CẦN BỔ SUNG] (to be added).
- **Acknowledgements:** Agents A/B (see [notes/](notes/)), [TTSFree](https://ttsfree.com/vn), and the [traditional call reference](https://lotovui.com/blogs/cau-rao-loto-dan-gian-vui-nhon).
- Bundled fonts carry their own OFL licenses: [Lobster](web/fonts/Lobster-OFL.txt), [Be Vietnam Pro](web/fonts/BeVietnamPro-OFL.txt).
