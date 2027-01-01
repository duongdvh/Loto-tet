use loto_core::{GameError, Mode, Reaction, Role, RoundConfig};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
pub(super) struct Request {
    pub request_id: String,
    #[serde(flatten)]
    pub command: Command,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum Command {
    CreateRoom {
        name: String,
    },
    JoinRoom {
        room_code: String,
        name: String,
        role: JoinRole,
    },
    ResumeSession {
        room_code: String,
        session_token: String,
    },
    SetWaiting {
        is_waiting: bool,
    },
    SelectTickets {
        ticket_ids: Vec<String>,
    },
    SetRoundConfig {
        host_token: String,
        round_config: Config,
    },
    StartRound {
        host_token: String,
    },
    SetNumberMarker {
        round_id: String,
        ticket_id: String,
        number: u8,
        is_marked: bool,
    },
    Claim {
        round_id: String,
        draw_index: u8,
        ticket_ids: Vec<String>,
    },
    SendReaction {
        reaction: ApiReaction,
    },
    TransferHost {
        host_token: String,
        participant_id: String,
    },
    ReturnToLobby {
        host_token: String,
    },
    EndSession {
        host_token: String,
    },
    #[serde(other)]
    Unknown,
}

impl Command {
    pub fn host_token(&self) -> Option<&str> {
        match self {
            Self::SetRoundConfig { host_token, .. }
            | Self::StartRound { host_token }
            | Self::TransferHost { host_token, .. }
            | Self::ReturnToLobby { host_token }
            | Self::EndSession { host_token } => Some(host_token),
            _ => None,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum JoinRole {
    Player,
    Viewer,
    #[serde(other)]
    Invalid,
}

impl JoinRole {
    pub fn into_core(self) -> Result<Role, Error> {
        match self {
            Self::Player => Ok(Role::Player),
            Self::Viewer => Ok(Role::Viewer),
            Self::Invalid => Err(GameError::InvalidInput.into()),
        }
    }
}

#[derive(Deserialize)]
pub(super) struct Config {
    mode: ApiMode,
    normal_draw_interval_ms: u64,
    is_speed_enabled: bool,
    is_golden_goat_enabled: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum ApiMode {
    Traditional,
    DoubleKinh,
    FullTicket,
    #[serde(other)]
    Invalid,
}

impl Config {
    pub fn into_core(self) -> Result<RoundConfig, Error> {
        let mode = match self.mode {
            ApiMode::Traditional => Mode::Traditional,
            ApiMode::DoubleKinh => Mode::DoubleKinh,
            ApiMode::FullTicket => Mode::FullTicket,
            ApiMode::Invalid => return Err(GameError::InvalidInput.into()),
        };
        Ok(RoundConfig {
            mode,
            normal_draw_interval_ms: self.normal_draw_interval_ms,
            is_speed_enabled: self.is_speed_enabled,
            is_golden_goat_enabled: self.is_golden_goat_enabled,
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum ApiReaction {
    Clap,
    Laugh,
    Wow,
    Heart,
    #[serde(other)]
    Invalid,
}

impl ApiReaction {
    pub fn into_core(self) -> Result<Reaction, Error> {
        match self {
            Self::Clap => Ok(Reaction::Clap),
            Self::Laugh => Ok(Reaction::Laugh),
            Self::Wow => Ok(Reaction::Wow),
            Self::Heart => Ok(Reaction::Heart),
            Self::Invalid => Err(GameError::InvalidInput.into()),
        }
    }
}

pub(super) struct Error {
    pub code: &'static str,
    message: &'static str,
}

impl Error {
    pub const INVALID_MESSAGE: Self = Self::new("INVALID_MESSAGE", "Tin nhắn không hợp lệ.");
    pub const UNKNOWN_TYPE: Self = Self::new("UNKNOWN_TYPE", "Loại lệnh không được hỗ trợ.");
    pub const ROOM_NOT_FOUND: Self = Self::new("ROOM_NOT_FOUND", "Không tìm thấy phòng.");
    pub const INVALID_HOST_TOKEN: Self = Self::new("INVALID_HOST_TOKEN", "Mã chủ xị không hợp lệ.");
    pub const INTERNAL: Self = Self::new("INTERNAL_ERROR", "Máy chủ không xử lý được lệnh.");

    const fn new(code: &'static str, message: &'static str) -> Self {
        Self { code, message }
    }

    pub fn reply(self, request_id: Option<&str>) -> Value {
        json!({"type":"error","request_id":request_id,"code":self.code,
               "message":self.message,"challenge":null})
    }
}

impl From<GameError> for Error {
    fn from(error: GameError) -> Self {
        match error {
            GameError::InvalidInput => Self::new("INVALID_INPUT", "Giá trị nhập không hợp lệ."),
            GameError::InvalidPhase => Self::new("INVALID_PHASE", "Lệnh không dùng được lúc này."),
            GameError::SessionEnded => Self::new("SESSION_ENDED", "Buổi chơi đã kết thúc."),
            GameError::Forbidden => Self::new("FORBIDDEN", "Bạn không có quyền dùng lệnh này."),
            GameError::NotReady => Self::new("NOT_READY", "Phòng chưa đủ người sẵn sàng."),
            GameError::RoomFull => Self::new("ROOM_FULL", "Đã hết chỗ cho vai này."),
            GameError::NotInRoom => Self::new("NOT_IN_ROOM", "Bạn chưa vào phòng."),
            GameError::AlreadyInRoom => Self::new("ALREADY_IN_ROOM", "Bạn đã vào phòng."),
            GameError::InvalidSessionToken => Self::new(
                "INVALID_SESSION_TOKEN",
                "Phiên chơi không hợp lệ hoặc đã hết hạn.",
            ),
            GameError::InvalidTicketSelection => {
                Self::new("INVALID_TICKET_SELECTION", "Danh sách tờ không hợp lệ.")
            }
            GameError::InvalidMarker => Self::new("INVALID_MARKER", "Không thể đặt dấu số này."),
            GameError::NotActivePlayer => {
                Self::new("NOT_ACTIVE_PLAYER", "Bạn không tham gia ván này.")
            }
            GameError::StaleDraw => Self::new("STALE_DRAW", "Ván hoặc lượt quay đã đổi."),
            GameError::ClaimLocked => Self::new("CLAIM_LOCKED", "Hãy chờ tới số kế tiếp."),
            GameError::InvalidHostTarget => Self::new(
                "INVALID_HOST_TARGET",
                "Không thể chuyển chủ xị cho người này.",
            ),
            GameError::RateLimited => Self::new("RATE_LIMITED", "Bạn gửi lệnh quá nhanh."),
        }
    }
}

pub(super) fn read_request(text: &str) -> Result<Request, Value> {
    let value: Value =
        serde_json::from_str(text).map_err(|_| Error::INVALID_MESSAGE.reply(None))?;
    let id = value
        .get("request_id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty() && id.len() <= 64);
    let id = id
        .ok_or_else(|| Error::INVALID_MESSAGE.reply(None))?
        .to_owned();
    serde_json::from_value(value).map_err(|_| Error::INVALID_MESSAGE.reply(Some(&id)))
}
