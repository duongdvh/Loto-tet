#!/data/data/com.termux/files/usr/bin/bash
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
project_dir=$PWD
target_dir="$project_dir/target"
server="$target_dir/release/loto-server"
server_pid=
tunnel_pid=
interrupted=0

cleanup() {
    local pid attempt is_running
    local -a children=()
    for pid in "$tunnel_pid" "$server_pid"; do
        if [[ -n "$pid" ]]; then
            children+=("$pid")
        fi
    done
    if (( ${#children[@]} == 0 )); then
        return
    fi

    kill -TERM "${children[@]}" 2>/dev/null || true
    for ((attempt = 0; attempt < 30; attempt++)); do
        is_running=0
        for pid in "${children[@]}"; do
            if kill -0 "$pid" 2>/dev/null; then
                is_running=1
            fi
        done
        if (( ! is_running )); then
            break
        fi
        sleep 0.1
    done
    for pid in "${children[@]}"; do
        if kill -0 "$pid" 2>/dev/null; then
            kill -KILL "$pid" 2>/dev/null || true
        fi
        wait "$pid" 2>/dev/null || true
    done
}

check_interrupted() {
    if (( interrupted != 0 )); then
        exit "$interrupted"
    fi
}

check_health() {
    local status
    {
        printf 'GET /health HTTP/1.1\r\nHost: 127.0.0.1:3000\r\nConnection: close\r\n\r\n' >&3 &&
            IFS= read -r -t 1 status <&3 &&
            [[ "$status" == 'HTTP/1.1 204 '* ]]
    } 3<>/dev/tcp/127.0.0.1/3000
}

wait_for_server() {
    local attempt
    for ((attempt = 0; attempt < 50; attempt++)); do
        check_interrupted
        if ! kill -0 "$server_pid" 2>/dev/null; then
            return 1
        fi
        if check_health 2>/dev/null; then
            return 0
        fi
        sleep 0.1
    done
    return 1
}

install_voice_pack() {
    local archive="$project_dir/crates/server/assets/loto-tet-giong-ho-1-90.zip"
    local audio_dir="$target_dir/release/so"

    if ! command -v unzip >/dev/null; then
        printf 'Thiếu unzip. Chạy pkg install unzip để cài giọng hô. Game vẫn khởi động.\n' >&2
    elif [[ ! -f "$archive" ]]; then
        printf 'Không tìm thấy bộ giọng hô. Game vẫn khởi động.\n' >&2
    elif ! unzip -n -q "$archive" -d "$audio_dir"; then
        printf 'Không giải nén được bộ giọng hô. Game vẫn khởi động.\n' >&2
    fi
}

trap cleanup EXIT
trap 'interrupted=130' INT
trap 'interrupted=143' TERM
trap 'interrupted=129' HUP

for command in cargo cloudflared; do
    if ! command -v "$command" >/dev/null; then
        printf 'Thiếu lệnh %s. Xem phần cài đặt trong README.md.\n' "$command" >&2
        exit 1
    fi
done

cargo build --locked --release -j 1 -p loto-server --target-dir "$target_dir"
check_interrupted
mkdir -p -- "$target_dir/release/so"
install_voice_pack
check_interrupted

if ( : </dev/tcp/127.0.0.1/3000 ) 2>/dev/null; then
    printf 'Cổng 3000 đang được sử dụng.\n' >&2
    exit 1
fi
check_interrupted
"$server" &
server_pid=$!
if ! wait_for_server; then
    check_interrupted
    printf 'Máy chủ không sẵn sàng trên cổng 3000.\n' >&2
    exit 1
fi

printf 'Máy chủ đang chạy ở http://127.0.0.1:3000/. Đang mở đường hầm Cloudflare.\n'
check_interrupted
cloudflared tunnel --url http://127.0.0.1:3000 &
tunnel_pid=$!
check_interrupted

while kill -0 "$server_pid" 2>/dev/null && kill -0 "$tunnel_pid" 2>/dev/null; do
    check_interrupted
    sleep 0.2
done
check_interrupted
if ! kill -0 "$tunnel_pid" 2>/dev/null; then
    wait "$tunnel_pid"
else
    wait "$server_pid"
fi
