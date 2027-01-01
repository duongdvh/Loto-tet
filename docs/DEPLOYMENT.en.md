<div align="right">
  <a href="DEPLOYMENT.md">Tiếng Việt</a> ·
  <a href="DEPLOYMENT.en.md">English</a>
</div>

# Loto-tet deployment guide

[← English README](../README.en.md)

Choose one device to run the server. Other devices only need a browser and a URL that reaches it. Player-only devices do not need npm, a database, or Rust.

## Choose an environment

| Environment | Method | Verification status |
| --- | --- | --- |
| Android / Termux | `run.sh`, share with Quick Tunnel | Target environment; a real-server tunnel test is recorded in notes; not fully reverified on Termux in this documentation update |
| Linux PC / Ubuntu / Debian | Build Rust, run binary | Linux tests are recorded in [notes](../notes/agent-a.md) |
| Windows 10/11 | Ubuntu under WSL 2 | Linux-based instructions; WSL not directly tested |
| macOS (Intel/Apple Silicon) | Build from source with Rust | Proposed instructions; not tested on macOS |
| VPS Ubuntu/Debian | systemd + HTTPS reverse proxy | Example configuration; not deployed to a real VPS |
| Native Windows | No direct server execution | Current code reads `/dev/urandom`; see [notes](../notes/agent-b.md) |

Minimum CPU/RAM and minimum Rust version have not been measured. Use a recent stable Rust toolchain, build with `Cargo.lock`, and use one compilation job on memory-constrained machines. The server uses fixed TCP port 3000; room state lives in RAM and is lost on restart.

## 1. Android / Termux

Open Termux and work in its internal home directory. The following commands are for a first-time installation.

```sh
pkg update
pkg install rust git cloudflared unzip
cd ~
git clone https://github.com/duongdvh/Loto-tet.git
cd Loto-tet
termux-wake-lock
./run.sh
```

When the HTTPS `*.trycloudflare.com` URL appears, share it with players. For same-Wi-Fi play, skip the tunnel and use the [common build/run method](#5-common-build-and-run). Ctrl+C stops the script; run `termux-wake-unlock` to release the wake lock. Quick Tunnel URLs are temporary, not stable production addresses.

## 2. Linux PC / Ubuntu / Debian

Install tools in the terminal of a regular account with sudo access:

```sh
sudo apt update
sudo apt install -y build-essential curl git unzip ca-certificates
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
. "$HOME/.cargo/env"
rustc --version
cargo --version
```

See [official Rust installation instructions](https://rust-lang.org/install/). Continue with [step 5](#5-common-build-and-run). Other distributions require equivalent build tools, Git, and unzip; the apt commands apply to Ubuntu/Debian only.

## 3. Windows 10/11 (WSL 2)

Do not launch the server binary directly in PowerShell/CMD because the current backend requires `/dev/urandom`. Install WSL using [Microsoft's instructions](https://learn.microsoft.com/windows/wsl/install) (Windows 10 version 2004/build 19041 or later, or Windows 11).

Open an administrator PowerShell and run:

```powershell
wsl --install -d Ubuntu
```

Restart if Windows requests it, launch Ubuntu, and create a Linux account. If Ubuntu is already installed in WSL, use the existing distribution. In the Ubuntu terminal, follow [step 2](#2-linux-pc--ubuntu--debian) and [step 5](#5-common-build-and-run). Open `http://localhost:3000/` in a browser on the Windows host. Do not assume other LAN devices can reach WSL 2: NAT, WSL version, and firewall settings can affect this. See [WSL networking](https://learn.microsoft.com/windows/wsl/networking) or use a [tunnel](#6-share-over-a-network).

## 4. macOS

In Terminal, install Xcode Command Line Tools; skip the first command if already installed. Wait for the installation dialog to finish before running the next block.

```sh
xcode-select --install
```
```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
. "$HOME/.cargo/env"
git --version
cargo --version
```

Continue with [step 5](#5-common-build-and-run). These instructions are based on the Unix/macOS toolchain and **have not been verified on macOS**.

## 5. Common build and run

After Cargo, Git, and unzip are available, run the following block. If already cloned, enter `~/Loto-tet` or your checkout directory and start at `cargo build`; do not clone over an existing directory. If unzip is unavailable, skip extraction; numbers still display.

```sh
cd ~
git clone https://github.com/duongdvh/Loto-tet.git
cd Loto-tet
cargo build --locked --release -j 1 -p loto-server --target-dir target
mkdir -p target/release/so
unzip -n crates/server/assets/loto-tet-giong-ho-1-90.zip -d target/release/so
```

Run the server (keep the terminal open):

```sh
cd ~/Loto-tet
./target/release/loto-server
```

The `web/` interface is embedded in the binary at build time. The `so/` MP3 directory sits next to the binary; extraction with `-n` preserves existing files. Open [http://127.0.0.1:3000/](http://127.0.0.1:3000/). Stop with Ctrl+C.

In another terminal, if curl is available:

```sh
curl -sS -o /dev/null -w '%{http_code}\n' http://127.0.0.1:3000/health
curl -sS -o /dev/null -w '%{http_code}\n' http://127.0.0.1:3000/so/1.mp3
```

Expected: 204 for health, 200 for an installed MP3, and 404 if the MP3 is missing. Test the real connection with separate tabs/devices creating and joining a room. Do not add `?mock=1` for real gameplay.

## 6. Share over a network

- **Same device:** `http://localhost:3000/`.
- **Trusted LAN:** find the server's LAN IP (Linux: `hostname -I`), then use that LAN IP and port 3000 in other devices' browsers. If blocked, allow TCP 3000 only on the intended network. For WSL, see step 3.
- **Temporary Internet access:** install `cloudflared` using the [installation documentation](https://developers.cloudflare.com/tunnel/downloads/) for your OS. Once the server is running, open another terminal and run:

```sh
cloudflared tunnel --url http://127.0.0.1:3000
```

Copy the returned URL; Ctrl+C stops the tunnel. Anyone with the URL can access it while the tunnel is running; do not include tokens in links. Quick Tunnel is only suitable for testing. See [Cloudflare Quick Tunnels](https://developers.cloudflare.com/tunnel/get-started/quick-tunnels/).

## 7. Ubuntu/Debian VPS — systemd and HTTPS

This is an example configuration for a dedicated VPS with sudo access; it has not been tested on a real VPS. You need SSH access, a VPS IP address, and a domain if you want public HTTPS. Build as a regular user, not as root; do not run the game process as root.

### 7.1 Prepare and run as a service

SSH into the VPS using provider details. Follow [step 2](#2-linux-pc--ubuntu--debian) and the build block in [step 5](#5-common-build-and-run), but **do not run the foreground binary**. If it is running, press Ctrl+C before installing the service. The following commands create a dedicated service account, put the binary and MP3s together, and register systemd:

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

Check the local `/health` endpoint as in step 5. View logs or stop/start the service when needed (do not run two servers on the same port):

```sh
sudo journalctl -u loto-tet -n 50 --no-pager
sudo systemctl stop loto-tet
sudo systemctl start loto-tet
```

The server starts automatically after VPS reboot, but old rooms and scores are not restored.

### 7.2 HTTPS domain (Caddy)

Before opening Internet access, configure VPS and provider firewalls: retain SSH for administration, allow TCP 80/443 for a public proxy, and do not expose TCP 3000 to the Internet. The server binds all IPv4 addresses, so firewall restriction of port 3000 matters. Ensure SSH remains accessible under your network policy before making firewall changes.

1. Point the real domain's DNS A record (and AAAA only if IPv6 works) to the VPS.
2. Install Caddy using the [official Debian/Ubuntu instructions](https://caddyserver.com/docs/install#debian-ubuntu-raspbian).
3. Edit `/etc/caddy/Caddyfile`: the example below uses a placeholder domain; replace `loto.example.com` with yours. If other sites are hosted, add only this block rather than overwriting existing configuration.

```caddyfile
loto.example.com {
    reverse_proxy 127.0.0.1:3000
}
```

Caddy forwards WebSocket `/ws` and manages HTTPS when DNS and ports are configured correctly. Validate the configuration, then reload Caddy:

```sh
sudo caddy validate --config /etc/caddy/Caddyfile --adapter caddyfile
sudo systemctl reload caddy
```

Enter the real domain when checking:

```sh
read -r -p 'Domain: ' DOMAIN
curl -sS -o /dev/null -w '%{http_code}\n' "https://$DOMAIN/health"
```

Expected status: 204. Open your HTTPS URL, test Host/Player/Viewer, and check DevTools Network for a successful `/ws` WebSocket connection (101). Do not use public plain HTTP for real sessions. No domain? Use Quick Tunnel for testing only or configure a [named Cloudflare Tunnel](https://developers.cloudflare.com/tunnel/) with your account/domain; do not expose port 3000 directly.

See [Caddy reverse proxy](https://caddyserver.com/docs/caddyfile/directives/reverse_proxy) and [automatic HTTPS](https://caddyserver.com/docs/automatic-https).

## 8. Updating and troubleshooting

Finish games before updating because restart loses state. On PC/Termux, stop the server with Ctrl+C first; on a VPS, build while the old service runs, then briefly stop it to replace the binary.

```sh
cd ~/Loto-tet
git switch main
git pull --ff-only origin main
cargo build --locked --release -j 1 -p loto-server --target-dir target
mkdir -p target/release/so
unzip -n crates/server/assets/loto-tet-giong-ho-1-90.zip -d target/release/so
```

PC: restart the binary as in step 5. Termux: rerun `./run.sh` if using the tunnel. VPS with systemd already configured: use the following commands to replace the installed binary:

```sh
cd ~/Loto-tet
sudo systemctl stop loto-tet
sudo install -m 0755 target/release/loto-server /opt/loto-tet/loto-server
sudo unzip -n crates/server/assets/loto-tet-giong-ho-1-90.zip -d /opt/loto-tet/so
sudo chmod 0644 /opt/loto-tet/so/*.mp3
sudo systemctl start loto-tet
sudo systemctl status loto-tet --no-pager
```

If there is a problem:
- Port 3000 in use: stop the old server or the service using the port. The current source fixes the port; no `PORT` environment variable exists.
- No voice: check `so/1.mp3` next to the binary, the sound toggle, and Speed mode.
- Other devices cannot connect: check IP, firewall, network, DNS/HTTPS, or whether the tunnel is still running.
- To preview only the UI without Rust, if Python 3 is available, serve the web directory locally:

```sh
cd ~/Loto-tet/web
python3 -m http.server 8000 --bind 127.0.0.1
```

Open [http://127.0.0.1:8000/?mock=1](http://127.0.0.1:8000/?mock=1). Mock mode simulates same-origin tabs, not a real multi-device server.

See the recorded results and limitations in [Agent A notes](../notes/agent-a.md) and [Agent B notes](../notes/agent-b.md). Do not treat unexecuted example configurations as tested.
