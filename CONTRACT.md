# Hợp đồng Lô tô Tết v1

Tài liệu này là đề xuất để Agent A và Agent B cùng triển khai sau khi chủ dự án duyệt. Các giá trị mặc định cần chốt nằm ở cuối tài liệu.

## 1. Kết nối và dữ liệu

- Mỗi WebSocket `GET /ws` gắn với tối đa một phiên trong một phòng. Dùng cùng origin với trang web, dùng WSS khi trang chạy HTTPS. Mỗi frame text chứa một đối tượng JSON UTF-8. Frame nhị phân không được hỗ trợ. Ping, Pong và Close dùng cơ chế WebSocket.
- Room, ván, tờ, điểm và phiên được giữ trong RAM. Mỗi phòng có một task xử lý command và timer qua channel, theo thứ tự tiếp nhận. `loto-core` xử lý luật thuần. `loto-server` quản lý I/O, phiên và timer.
- JSON dùng snake_case. Các ID và token là chuỗi opaque. Timestamp là mili giây Unix, số nguyên. Điểm là số nguyên không âm. Trường nullable được ghi rõ và có thể nhận `null`. Các trường khác là bắt buộc.
- `room_code` đề xuất là 6 ký tự chữ hoa hoặc chữ số, mã nhập được trim và chuyển thành chữ hoa. Tên được trim, dài 1–24 ký tự Unicode, không chứa ký tự điều khiển. Tên trùng trong cùng phòng vẫn được phân biệt bằng `participant_id`.
- `session_token` và `host_token` ngẫu nhiên tối thiểu 128 bit, chỉ gửi riêng cho phiên có quyền. Client lưu session token cục bộ để kết nối lại. Host token ràng buộc với phiên Host hiện tại. Sau khi Host nối lại hoặc chuyển quyền, token Host cũ bị vô hiệu. Không đưa token vào URL, trạng thái chung hoặc log.
- `GET /so/{n}.mp3` đọc `so/{n}.mp3` cạnh binary, với tên thập phân chuẩn từ `1` đến `90`. Trả `200 audio/mpeg` hoặc `404` nếu số ngoài miền hoặc thiếu tệp. Thiếu âm thanh không ảnh hưởng lượt quay. UI luôn hiển thị số qua WebSocket.

### Kiểu cơ bản

| Kiểu | Giá trị |
| --- | --- |
| `Role` | `host`, `player`, `viewer`. Host chiếm một suất người chơi và có quyền chơi. |
| `Phase` | `lobby`, `playing`, `claiming`, `finished`. |
| `Mode` | `traditional` (Truyền thống), `double_kinh` (Kinh đôi), `full_ticket` (Full tờ), `speed` (Siêu tốc), `golden_goat` (Dê Vàng). |
| `Number` | Số nguyên 1–90. |
| `Reaction` | `clap`, `laugh`, `wow`, `heart`. |
| `AwardKind` | `top_score`, `most_wins`, `most_full_tickets`. |

### Kiểu đối tượng

| Kiểu | Trường |
| --- | --- |
| `Participant` | `participant_id` ID, `name` chuỗi, `role` Role, `is_connected` boolean, `is_waiting` boolean, `score_points` số, `wins` số ván thắng, `full_ticket_wins` số ván thắng bằng Full tờ. |
| `Ticket` | `ticket_id` ID, `cells` ma trận 9×9 gồm Number hoặc null. Mỗi hàng có đúng 5 số. Mỗi tờ có 45 số phân biệt. |
| `TicketSelection` | `offers` danh sách Ticket, `selected_ticket_ids` danh sách ID thuộc offers. Chỉ gửi cho chủ tờ. |
| `Draw` | `draw_index` số nguyên bắt đầu từ 1, `number` Number, `drawn_at_ms` timestamp, `is_golden` boolean. |
| `NumberMarker` | `participant_id` ID, `ticket_id` ID, `number` Number đã quay. Là vật dằn số thủ công trên tờ của mình, gửi riêng cho chủ tờ. |
| `ClaimWindow` | `draw_index` số nguyên, `closes_at_ms` timestamp. |
| `Winner` | `participant_id` ID, `ticket_ids` danh sách ID các tờ kinh hợp lệ đã báo, `has_full_ticket` boolean, `base_points` số, `pot_points` số, `awarded_points` số. |
| `RoundResult` | `round_id` ID, `reason` là `claimed` hoặc `numbers_exhausted`, `draw_index` số nguyên, `winners` danh sách Winner. |
| `Award` | `kind` AwardKind, `label` chuỗi tiếng Việt, `participant_ids` danh sách ID đồng hạng, `value` số. |
| `RoomState` | `room_code` mã phòng, `revision` số nguyên tăng theo mỗi thay đổi trạng thái, `phase` Phase, `mode` Mode, `round_id` ID hoặc null, `participants` danh sách Participant, `active_player_ids` danh sách ID, `draw_interval_ms` số nguyên, `next_draw_at_ms` timestamp hoặc null, `draws` danh sách Draw, `golden_number` Number hoặc null (ẩn đến khi được quay), `claim_window` ClaimWindow hoặc null, `pot_points` số, `round_result` RoundResult hoặc null, `awards` danh sách Award, `is_session_ended` boolean. |
| `PrivateState` | `ticket_selection` TicketSelection hoặc null, `markers` danh sách NumberMarker, `claim_locked_until_draw_index` số nguyên hoặc null, `challenge` chuỗi hoặc null. Viewer nhận null thay cho toàn bộ PrivateState. |

## 2. Máy trạng thái

| Trạng thái | Điều kiện và chuyển tiếp |
| --- | --- |
| `lobby` | Tạo phòng trong Lobby. Host cấu hình mode và bắt đầu khi có 2–50 người chơi kết nối, không Chờ, mỗi người đã chọn 1–3 tờ. Người Chờ và Viewer không tính vào số người bắt đầu. Thành công thì cố định danh sách chơi, tạo `round_id` và chuyển sang Playing. |
| `playing` | Server quay không lặp trong 1–90. Lượt đầu sau một khoảng quay. Đề xuất 5.000 ms, Siêu tốc 3.000 ms. Claim hợp lệ đầu tiên cho số hiện tại mở Claiming và hủy lịch quay. |
| `claiming` | Dừng quay trọn 5.000 ms kể từ claim hợp lệ đầu tiên. Chỉ nhận claim cho cùng ván và cùng số. Xử lý claim đến trước hạn theo đồng hồ đơn điệu của server. Hết hạn chấm điểm một lần và chuyển Finished. |
| `finished` | Hiển thị kết quả. Host đưa về Lobby để chuẩn bị ván mới hoặc chốt buổi. Điểm tích lũy, hũ lộc và danh tính giữ qua các ván. Về Lobby thì xóa dữ liệu ván trước, tạo gợi ý mới và giữ lựa chọn Chờ. |

Nếu tới số 90 mà chưa có claim hợp lệ, server giữ cửa sổ phản hồi bằng một khoảng quay nữa. Sau đó `playing → finished` với lý do `numbers_exhausted` và không có người thắng. Claim hợp lệ đến trước hạn vẫn mở đủ 5 giây Claiming. Sau khi chốt buổi, phòng ở Finished, cho phép khôi phục/xem trạng thái cuối và từ chối các thao tác thay đổi.

## 3. WebSocket

Mỗi command có `type` và `request_id` do client cấp. Một command nhận đúng một phản hồi trực tiếp mang cùng `request_id`. `session_ready` là phản hồi thành công cho các lệnh mở phiên. Các command khác nhận `ack` hoặc `error`. Event tự phát không có `request_id`. Client lấy `state` mới nhất theo `revision`, bỏ qua snapshot cũ. `state` là ảnh chụp đầy đủ được gửi khi mở phiên và sau mỗi thay đổi bền trong RAM. Tin biểu cảm là event tạm thời, không phát lại khi nối lại.

### Client → Server

**Mọi** nghĩa là Lobby, Playing, Claiming, Finished. Các lệnh Host yêu cầu cả phiên hiện tại và `host_token`. Một người chơi đang Chờ hoặc ngoài `active_player_ids` chỉ xem và thả biểu cảm trong ván. Viewer không gửi biểu cảm.

| Lệnh | Ai, khi nào | Ví dụ JSON |
| --- | --- | --- |
| `create_room` | Socket chưa gắn phiên, tạo Lobby và trở thành Host. | `{"type":"create_room","request_id":"1","name":"An"}` |
| `join_room` | Socket chưa gắn phiên. `player` vào mọi trạng thái, vào ngoài Lobby thì Chờ. `viewer` xem mọi trạng thái và không chiếm suất người chơi. | `{"type":"join_room","request_id":"2","room_code":"AB1234","name":"Bình","role":"player"}` |
| `resume_session` | Socket chưa gắn phiên. Mọi trạng thái. | `{"type":"resume_session","request_id":"3","room_code":"AB1234","session_token":"session-example"}` |
| `set_waiting` | Host/Player, Lobby. | `{"type":"set_waiting","request_id":"4","is_waiting":true}` |
| `select_tickets` | Host/Player, Lobby, không Chờ. Thay toàn bộ lựa chọn bằng 1–3 ID khác nhau từ 6 gợi ý của mình. | `{"type":"select_tickets","request_id":"5","ticket_ids":["t1","t2"]}` |
| `set_mode` | Host, Lobby. | `{"type":"set_mode","request_id":"6","host_token":"host-example","mode":"golden_goat"}` |
| `start_round` | Host, Lobby. | `{"type":"start_round","request_id":"7","host_token":"host-example"}` |
| `set_number_marker` | Host/Player trong danh sách đang chơi, Playing hoặc Claiming. Phải sở hữu tờ đã chọn, số có trên tờ và đã quay. | `{"type":"set_number_marker","request_id":"8","round_id":"r1","ticket_id":"t1","number":7,"is_marked":true}` |
| `claim` | Host/Player trong danh sách đang chơi, Playing hoặc Claiming, đúng ván và lượt hiện tại. Báo một hoặc nhiều tờ đã chọn. | `{"type":"claim","request_id":"9","round_id":"r1","draw_index":20,"ticket_ids":["t1"]}` |
| `send_reaction` | Host/Player, mọi trạng thái trước khi chốt buổi. | `{"type":"send_reaction","request_id":"10","reaction":"clap"}` |
| `transfer_host` | Host, mọi trạng thái trước khi chốt buổi. Người nhận là Player đang kết nối. | `{"type":"transfer_host","request_id":"11","host_token":"host-example","participant_id":"p2"}` |
| `return_to_lobby` | Host, Finished, buổi chưa chốt. | `{"type":"return_to_lobby","request_id":"12","host_token":"host-example"}` |
| `end_session` | Host, Finished, buổi chưa chốt. Tính danh hiệu và đóng buổi. | `{"type":"end_session","request_id":"13","host_token":"host-example"}` |

### Server → Client

| Message | Người nhận và thời điểm | Ví dụ JSON |
| --- | --- | --- |
| `session_ready` | Riêng socket vừa tạo, vào phòng hoặc nối lại. `host_token` chỉ có giá trị cho Host. | `{"type":"session_ready","request_id":"1","room_code":"AB1234","participant_id":"p1","role":"host","session_token":"session-example","host_token":"host-example"}` |
| `state` | Từng socket đã gắn phiên, mọi trạng thái, chỉ ghép PrivateState của socket đó. | `{"type":"state","room":{"room_code":"AB1234","revision":1,"phase":"lobby","mode":"traditional","round_id":null,"participants":[{"participant_id":"p1","name":"An","role":"host","is_connected":true,"is_waiting":true,"score_points":0,"wins":0,"full_ticket_wins":0}],"active_player_ids":[],"draw_interval_ms":5000,"next_draw_at_ms":null,"draws":[],"golden_number":null,"claim_window":null,"pot_points":0,"round_result":null,"awards":[],"is_session_ended":false},"private":{"ticket_selection":null,"markers":[],"claim_locked_until_draw_index":null,"challenge":null}}` |
| `ack` | Riêng socket gửi command hợp lệ, mọi trạng thái. | `{"type":"ack","request_id":"5","revision":8}` |
| `error` | Riêng socket gửi command bị từ chối. `request_id` là null nếu không đọc được. `challenge` chỉ có giá trị khi kinh sai. | `{"type":"error","request_id":"9","code":"FALSE_CLAIM","message":"Tờ chưa đủ kinh.","challenge":"Hãy chúc mọi người một câu Tết vui vẻ!"}` |
| `reaction` | Cả phòng, ngay khi server chấp nhận biểu cảm. | `{"type":"reaction","participant_id":"p1","reaction":"clap","sent_at_ms":1798761600000}` |
| `host_granted` | Riêng socket của Host mới, sau khi chuyển quyền. Vai mới và cũ được phát qua `state`. | `{"type":"host_granted","host_token":"new-host-example"}` |

Số mới, cửa sổ claim, kết quả ván và danh hiệu được truyền lần lượt qua `state.room.draws`, `claim_window`, `round_result` và `awards`. UI đối chiếu `round_id` và `draw_index` để chỉ hô số mới, không phát lại lịch sử khi nối lại.

### Mã lỗi

| Mã | Khi dùng |
| --- | --- |
| `INVALID_MESSAGE` | JSON lỗi, trường sai kiểu, thiếu trường hoặc frame không hỗ trợ. |
| `UNKNOWN_TYPE` | `type` không có trong hợp đồng. |
| `INVALID_INPUT` | Tên, mã phòng, mode, biểu cảm hoặc giá trị ngoài miền. |
| `NOT_IN_ROOM` / `ALREADY_IN_ROOM` | Thao tác cần phiên hoặc mở phiên thứ hai trên cùng socket. |
| `ROOM_NOT_FOUND` / `ROOM_FULL` | Không có phòng hoặc đã đủ 50 suất Host/Player. |
| `INVALID_SESSION_TOKEN` | Phiên không tồn tại, hết hạn hoặc không thuộc phòng. |
| `FORBIDDEN` / `INVALID_HOST_TOKEN` | Vai không có quyền hoặc token Host sai/cũ. |
| `INVALID_PHASE` / `SESSION_ENDED` | Thao tác sai trạng thái hoặc buổi đã chốt. |
| `NOT_READY` | Chưa đủ hai người sẵn sàng hoặc còn người kết nối, không Chờ, chưa chọn tờ. |
| `INVALID_TICKET_SELECTION` | Sai số lượng, ID lặp hoặc ID không thuộc gợi ý/tờ đã chọn. |
| `INVALID_MARKER` | Số chưa quay hoặc không có trên tờ chỉ định. |
| `NOT_ACTIVE_PLAYER` | Người gửi không nằm trong danh sách đang chơi. |
| `STALE_DRAW` | Ván/lượt đã đổi hoặc server đã đóng cửa sổ nhận báo kinh. |
| `CLAIM_LOCKED` | Người chơi đã kinh sai và chưa tới số kế tiếp. |
| `FALSE_CLAIM` | Tất cả tờ báo hợp lệ về hình thức nhưng không có tờ nào đủ điều kiện thắng. |
| `INVALID_HOST_TARGET` | Đích chuyển quyền không phải Player đang kết nối. |
| `RATE_LIMITED` | Vượt hạn mức biểu cảm hoặc command. |

## 4. Luật chấm điểm và trường hợp biên

- Server tạo sáu tờ theo từng người trong Lobby. Mọi ô có số phải phân biệt trong cùng tờ. Các tờ có thể chia sẻ số. Hàng đủ khi cả năm số của hàng đã xuất hiện. Dấu thủ công chỉ giúp theo dõi, không làm thay đổi kết quả chấm.
- Truyền thống, Siêu tốc và Dê Vàng cần ít nhất một hàng đủ. Kinh đôi cần hai hàng đủ trên cùng tờ. Full tờ cần đủ cả 45 số. Điều kiện phải vừa đạt ở số hiện tại, tính bằng cách so sánh tập số trước và sau lượt quay. Ván kết thúc ở đợt claim hợp lệ đầu tiên. Vì vậy Full tờ chủ yếu xảy ra trong mode Full tờ.
- Tất cả báo kinh hợp lệ cho cùng một lượt trong cửa sổ 5 giây được tính đồng thắng. Nhiều command hợp lệ từ cùng một người hợp nhất theo ID tờ, mỗi người nhận đúng một suất. Nếu báo nhiều tờ và chỉ một số tờ đủ kinh, server chỉ ghi nhận các tờ đủ kinh. Khi không tờ nào đạt, server khóa claim đến lượt kế tiếp và gửi thử thách vui cho riêng người báo. Claim đã được chấp nhận vẫn có hiệu lực nếu sau đó người đó báo sai.
- Quỹ điểm cơ bản đề xuất là 100 điểm cho mỗi ván có người thắng. Dê Vàng chọn một số vàng bí mật khi bắt đầu, nếu chính lượt số đó tạo chiến thắng thì quỹ cơ bản thành 200. Chia nguyên theo số người thắng, phần dư cấp lần lượt theo thứ tự `participant_id` tăng dần để tổng điểm chia đúng quỹ. Mỗi người chỉ nhận một suất dù thắng nhiều tờ.
- Đề xuất nạp 20 điểm vào hũ mỗi lần bắt đầu ván, gồm cả ván sau đó hết số. Nếu có người báo Full tờ hợp lệ, chia toàn bộ hũ theo cùng quy tắc giữa những người thắng bằng Full tờ, rồi đưa hũ về 0. Hệ số Dê Vàng áp dụng cho quỹ cơ bản. Hết số mà không có người thắng thì không cấp điểm cơ bản và giữ hũ cho ván tiếp theo. Toàn bộ chỉ là điểm vui.
- Khi chốt buổi, trao danh hiệu **Vua điểm**, **Vua kinh**, **Vua Full tờ** cho người đạt điểm, số ván thắng hoặc số ván thắng Full tờ cao nhất tương ứng. Có đồng hạng thì cùng nhận. Không trao danh hiệu có giá trị cao nhất bằng 0.
- Rớt mạng trong ván không đổi tờ, điểm, vai, trạng thái Chờ hay kết quả claim đã nhận. Nối lại thay thế socket cũ và nhận snapshot hiện tại; socket cũ không còn quyền gửi. Nếu Host rớt mạng, ván và timer tiếp tục. Quyền Host giữ đến khi nối lại hoặc có phương án thay Host được duyệt.
- Đề xuất giữ chỗ người mất kết nối đến hết ván; trong Lobby hoặc Finished giải phóng sau 30 phút mất kết nối nếu người đó không phải Host. Lưu điểm và danh hiệu theo ID thành viên cũ tới lúc phòng bị dọn. Viewer không chiếm suất người chơi, đề xuất giới hạn riêng 50 Viewer đồng thời. Đề xuất dọn phòng sau 30 phút không có socket kết nối, chỉ sau khi ván đã kết thúc hoặc phòng đang ở Lobby. Khởi động lại server làm mất toàn bộ phòng, điểm và phiên.
- Nếu command và timer đến sát hạn, task phòng kiểm tra hạn trước khi chấp nhận command. Command đến quá hạn không được áp lại cho lượt khác. Lặp claim đã chấp nhận không thêm suất, thao tác đặt dấu/đặt Chờ với giá trị cũ không tạo thay đổi mới. Đề xuất biểu cảm tối đa một lần mỗi hai giây mỗi phiên.

## 5. Cần chủ dự án chốt

1. Nhịp quay thường 5 giây và Siêu tốc dùng luật một hàng có đúng ý không? Siêu tốc hoặc Dê Vàng có cần kết hợp với Kinh đôi/Full tờ không?
2. Chốt quỹ 100 điểm, mức nạp hũ 20 điểm, cách chia phần dư và việc Dê Vàng chỉ nhân quỹ cơ bản. Có cần cho phép hũ Full tờ nổ ở ván tiếp tục sau kinh đầu tiên không?
3. Vật dằn số có phải dấu riêng trên tờ, hay vật phẩm trang trí/hiệu ứng cả phòng nhìn thấy? Tờ 9×9 có cần ràng buộc dải số theo cột hoặc sắp thứ tự số theo chiều dọc không?
4. Có thể chọn người thay Host tự động khi Host mất mạng lâu không? Chốt thời gian giữ phiên/phòng và giới hạn Viewer.
5. Chốt bộ biểu cảm, danh hiệu và nội dung thử thách. Kinh sai nên chỉ phạt người báo hay hiện thử thách cho cả phòng?
