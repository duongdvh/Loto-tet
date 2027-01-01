const ERROR_MESSAGES = {
  INVALID_MESSAGE:"Dữ liệu không hợp lệ.", UNKNOWN_TYPE:"Lệnh không được hỗ trợ.",
  INVALID_INPUT:"Kiểm tra tên, mã phòng hoặc lựa chọn.", NOT_IN_ROOM:"Bạn chưa vào phòng.",
  ALREADY_IN_ROOM:"Bạn đã ở trong phòng.", ROOM_NOT_FOUND:"Không tìm thấy phòng.",
  ROOM_FULL:"Phòng đã đủ người.", INVALID_SESSION_TOKEN:"Phiên đã hết hạn. Hãy vào lại phòng.",
  FORBIDDEN:"Bạn không có quyền thực hiện.", INVALID_HOST_TOKEN:"Quyền chủ xị đã thay đổi.",
  INVALID_PHASE:"Không thể thực hiện ở giai đoạn này.", SESSION_ENDED:"Buổi chơi đã chốt.",
  NOT_READY:"Chưa đủ người sẵn sàng hoặc chưa chọn tờ.", INVALID_TICKET_SELECTION:"Chọn 1–3 tờ hợp lệ.",
  INVALID_MARKER:"Số chưa quay hoặc không thuộc tờ.", NOT_ACTIVE_PLAYER:"Bạn đang Chờ ván sau.",
  STALE_DRAW:"Lượt quay đã đổi.", CLAIM_LOCKED:"Chờ số kế tiếp rồi báo kinh.",
  FALSE_CLAIM:"Tờ chưa đủ kinh.", INVALID_HOST_TARGET:"Người nhận quyền không hợp lệ.",
  RATE_LIMITED:"Hãy đợi 2 giây trước khi gửi biểu cảm."
};
export function getErrorMessage(code) { return ERROR_MESSAGES[code] ?? "Không thể thực hiện yêu cầu."; }
