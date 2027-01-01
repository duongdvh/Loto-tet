#![forbid(unsafe_code)]

mod game;

use std::{io, path::PathBuf};

use axum::{
    extract::{Path, State},
    http::{header, StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use rust_embed::RustEmbed;
use tokio::net::TcpListener;

#[derive(RustEmbed)]
#[folder = "../../web/"]
struct WebAssets;

#[tokio::main]
async fn main() -> io::Result<()> {
    let executable = std::env::current_exe()?;
    let audio_dir = executable
        .parent()
        .ok_or_else(|| io::Error::other("Không xác định được thư mục chứa máy chủ"))?
        .join("so");

    let game = game::Game::new()?;
    let app = build_router(audio_dir, game);
    let listener = TcpListener::bind("0.0.0.0:3000").await?;
    axum::serve(listener, app).await
}

fn build_router(audio_dir: PathBuf, game: game::Game) -> Router {
    Router::new()
        .route("/health", get(|| async { StatusCode::NO_CONTENT }))
        .route("/so/{filename}", get(serve_number_audio))
        .merge(
            Router::new()
                .route("/ws", get(game::upgrade))
                .with_state(game),
        )
        .fallback(get(serve_web_asset))
        .with_state(audio_dir)
}

async fn serve_web_asset(uri: Uri) -> Response {
    let path = uri.path().strip_prefix('/').unwrap_or(uri.path());
    let path = if path.is_empty() { "index.html" } else { path };

    match WebAssets::get(path) {
        Some(asset) => {
            let content_type = mime_guess::from_path(path).first_or_octet_stream();
            (
                [(header::CONTENT_TYPE, content_type.essence_str())],
                asset.data.into_owned(),
            )
                .into_response()
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn serve_number_audio(
    State(audio_dir): State<PathBuf>,
    Path(filename): Path<String>,
) -> Response {
    let Some(number) = filename
        .strip_suffix(".mp3")
        .and_then(|value| value.parse::<u8>().ok())
        .filter(|number| (1..=90).contains(number))
    else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let canonical_name = format!("{number}.mp3");
    if filename != canonical_name {
        return StatusCode::NOT_FOUND.into_response();
    }

    match tokio::fs::read(audio_dir.join(canonical_name)).await {
        Ok(bytes) => ([(header::CONTENT_TYPE, "audio/mpeg")], bytes).into_response(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            StatusCode::NOT_FOUND.into_response()
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
