# Hợp đồng Lô tô Tết v1

Hợp đồng dùng chung cho Agent A và Agent B khi triển khai máy chủ và giao diện.

## 1. Kết nối và dữ liệu

- Mỗi WebSocket `GET /ws` gắn với tối đa một phiên trong một phòng. Dùng cùng origin với trang web, dùng WSS khi trang chạy HTTPS. Mỗi frame text chứa một đối tượng JSON UTF-8. Frame nhị phân không được hỗ trợ. Ping, Pong và Close dùng cơ chế WebSocket.
- Room, ván, tờ, điểm và phiên được giữ trong RAM. Mỗi phòng có một task xử lý command và timer qua channel, theo thứ tự tiếp nhận. `loto-core` xử lý luật thuần. `loto-server` quản lý I/O, phiên và timer.
- JSON dùng snake_case. Các ID và token là chuỗi opaque. Timestamp là mili giây Unix, số nguyên. Điểm là số nguyên không âm. Trường nullable được ghi rõ và có thể nhận `null`. Các trường khác là bắt buộc.
- `room_code` là 6 ký tự chữ hoa hoặc chữ số, mã nhập được trim và chuyển thành chữ hoa. Tên được trim, dài 1–24 ký tự Unicode, không chứa ký tự điều khiển. Tên trùng trong cùng phòng vẫn được phân biệt bằng `participant_id`.
- `session_token` và `host_token` ngẫu nhiên tối thiểu 128 bit, chỉ gửi riêng cho phiên có quyền. Client lưu session token cục bộ để kết nối lại. Host token ràng buộc với phiên Host hiện tại. Khi Host ngắt kết nối hoặc chuyển quyền, token Host cũ bị vô hiệu. Host nối lại trước khi mất quyền nhận token mới qua `session_ready`. Host cũ nối lại sau khi mất quyền nhận vai Player. Không đưa token vào URL, trạng thái chung hoặc log.
- `GET /so/{n}.mp3` đọc `so/{n}.mp3` cạnh binary, với tên thập phân chuẩn từ `1` đến `90`. Trả `200 audio/mpeg` hoặc `404` nếu số ngoài miền hoặc thiếu tệp. Thiếu âm thanh không ảnh hưởng lượt quay. UI luôn hiển thị số qua WebSocket. Siêu tốc chỉ hiển thị số và không gọi tuyến này để phát câu hô.

### Kiểu cơ bản

| Kiểu | Giá trị |
| --- | --- |
| `Role` | `host`, `player`, `viewer`. Host chiếm một suất người chơi và có quyền chơi. |
| `Phase` | `lobby`, `playing`, `claiming`, `finished`. |
| `Mode` | Điều kiện thắng gồm `traditional` (Truyền thống), `double_kinh` (Kinh đôi), `full_ticket` (Full tờ). |
| `Number` | Số nguyên 1–90. |
| `Reaction` | `clap`, `laugh`, `wow`, `heart`. |
| `AwardKind` | `top_score`, `most_wins`, `most_full_tickets`. |

### Kiểu đối tượng

| Kiểu | Trường |
| --- | --- |
| `RoundConfig` | `mode` Mode, `normal_draw_interval_ms` số nguyên từ 5000 đến 10000, mặc định 7000, `is_speed_enabled` boolean và `is_golden_goat_enabled` boolean, mặc định đều false. Hai tùy chọn bật/tắt độc lập, dùng được với cả ba mode. |
| `Participant` | `participant_id` ID, `name` chuỗi, `role` Role, `is_connected` boolean, `is_waiting` boolean, `score_points` số, `wins` số ván thắng, `full_ticket_wins` số ván thắng bằng Full tờ. |
| `Ticket` | `ticket_id` ID, `cells` ma trận 9×9 gồm Number hoặc null. Mỗi hàng có đúng 5 số. Mỗi tờ có 45 số phân biệt. Đọc từ trái sang phải, miền số của chín cột lần lượt là 1–9, 10–19, 20–29, 30–39, 40–49, 50–59, 60–69, 70–79 và 80–90. Giá trị null là ô trống. |
| `TicketSelection` | `offers` danh sách Ticket, `selected_ticket_ids` danh sách ID thuộc offers. Chỉ gửi cho chủ tờ. |
| `Draw` | `draw_index` số nguyên bắt đầu từ 1, `number` Number, `drawn_at_ms` timestamp, `is_golden` boolean. |
| `NumberMarker` | `participant_id` ID, `ticket_id` ID, `number` Number đã quay. Là vật dằn số thủ công trên tờ của mình, gửi riêng cho chủ tờ. |
| `ClaimWindow` | `draw_index` số nguyên, `closes_at_ms` timestamp. |
| `Winner` | `participant_id` ID, `ticket_ids` danh sách ID các tờ kinh hợp lệ đã báo, `has_full_ticket` boolean, `base_points` số, `golden_bonus_points` số, `pot_points` số, `awarded_points` tổng của ba trường điểm trước. |
| `RoundResult` | `round_id` ID, `reason` là `claimed` hoặc `numbers_exhausted`, `draw_index` số nguyên, `winners` danh sách Winner. |
| `Award` | `kind` AwardKind, `label` chuỗi tiếng Việt, `participant_ids` danh sách ID đồng hạng, `value` số. |
| `RoomState` | `room_code` mã phòng, `revision` số nguyên tăng theo mỗi thay đổi trạng thái, `phase` Phase, `round_config` RoundConfig, `round_id` ID hoặc null, `participants` danh sách Participant, `active_player_ids` danh sách ID, `draw_interval_ms` số nguyên biểu thị nhịp thực tế, `next_draw_at_ms` timestamp hoặc null, `is_paused_for_host` boolean, `host_transfer_at_ms` timestamp mốc chuyển quyền hoặc null nếu Host đang kết nối hoặc buổi đã chốt, `draws` danh sách Draw, `golden_number` Number hoặc null (ẩn đến khi được quay), `claim_window` ClaimWindow hoặc null, `pot_points` số, `round_result` RoundResult hoặc null, `awards` danh sách Award, `is_session_ended` boolean. |
| `PrivateState` | `ticket_selection` TicketSelection hoặc null, `markers` danh sách NumberMarker, `claim_locked_until_draw_index` số nguyên hoặc null, `challenge` chuỗi hoặc null lưu thử thách hiện tại của chính người báo sai để khôi phục phiên. Viewer nhận null thay cho toàn bộ PrivateState. |

## 2. Máy trạng thái

| Trạng thái | Điều kiện và chuyển tiếp |
| --- | --- |
| `lobby` | Tạo phòng trong Lobby. Host cấu hình điều kiện thắng, nhịp và tùy chọn rồi bắt đầu khi có 2–50 người chơi kết nối, không Chờ, mỗi người đã chọn 1–3 tờ. Người Chờ và Viewer không tính vào số người bắt đầu. Thành công thì cố định danh sách chơi, tạo `round_id` và chuyển sang Playing. |
| `playing` | Server quay không lặp trong 1–90. Lượt đầu sau một khoảng quay. Nhịp thường mặc định 7.000 ms và Host chỉnh được từ 5.000 đến 10.000 ms trong Lobby. Khi bật Siêu tốc, nhịp thực tế là 3.000 ms. Claim hợp lệ đầu tiên cho số hiện tại mở Claiming và hủy lịch quay. |
| `claiming` | Dừng quay trọn 5.000 ms kể từ claim hợp lệ đầu tiên. Chỉ nhận claim cho cùng ván và cùng số. Xử lý claim đến trước hạn theo đồng hồ đơn điệu của server. Hết hạn chấm điểm một lần và chuyển Finished. |
| `finished` | Hiển thị kết quả. Host đưa về Lobby để chuẩn bị ván mới hoặc chốt buổi. Điểm tích lũy, hũ lộc và danh tính giữ qua các ván. Về Lobby thì xóa dữ liệu ván trước, tạo gợi ý mới và giữ lựa chọn Chờ. |

Nếu tới số 90 mà chưa có claim hợp lệ, server giữ cửa sổ phản hồi bằng một khoảng quay nữa. Sau đó `playing → finished` với lý do `numbers_exhausted` và không có người thắng. Claim hợp lệ đến trước hạn vẫn mở đủ 5 giây Claiming. Sau khi chốt buổi, phòng ở Finished, cho phép khôi phục/xem trạng thái cuối và từ chối các thao tác thay đổi.

Host ngắt kết nối thì máy chủ tạm dừng lịch quay đang chạy, kể cả thời gian chờ sau số 90, và lưu thời gian còn lại. `next_draw_at_ms` là null trong lúc tạm dừng. Cửa sổ Claiming đã mở vẫn chạy đủ 5 giây và chấm điểm đúng hạn. Trong lúc tạm dừng ở Playing, người đang chơi vẫn có thể báo kinh cho số hiện tại. Khi Host nối lại hoặc có Host mới, lịch tiếp tục từ thời gian còn lại nếu ván vẫn ở Playing. Nếu chưa quay số nào thì không nhận claim.

Mốc chuyển quyền là 60.000 ms kể từ khi Host ngắt kết nối. Nếu Host nối lại trước mốc, hủy chuyển quyền. Từ mốc trở đi, tự chuyển cho Player đang kết nối vào phòng sớm nhất theo thứ tự vào phòng ban đầu, tính cả người đang Chờ, bỏ qua Viewer. Việc chuyển vai không đổi danh sách đang chơi của ván hiện tại. Nếu chưa có Player phù hợp, giữ lịch quay tạm dừng và xét lại ngay khi có Player kết nối. Nếu Host cũ quay lại lúc chưa có người thay và phiên còn hạn, Host cũ tiếp tục điều hành. Khi có người thay, gửi `host_granted` với token mới. Sau khi chốt buổi, dừng cơ chế chuyển quyền.

## 3. WebSocket

Mỗi command có `type` và `request_id` do client cấp. Một command nhận đúng một phản hồi trực tiếp mang cùng `request_id`. `session_ready` là phản hồi thành công cho các lệnh mở phiên. Các command khác nhận `ack` hoặc `error`. Event tự phát không có `request_id`. Client lấy `state` mới nhất theo `revision`, bỏ qua snapshot cũ. `state` là ảnh chụp đầy đủ được gửi khi mở phiên và sau mỗi thay đổi bền trong RAM. Tin biểu cảm và thông báo thử thách cả phòng là event tạm thời, không phát lại khi nối lại. Phiên người báo sai vẫn khôi phục thử thách riêng qua `private.challenge`.

### Client → Server

**Mọi** nghĩa là Lobby, Playing, Claiming, Finished. Các lệnh Host yêu cầu cả phiên hiện tại và `host_token`. Một người chơi đang Chờ hoặc ngoài `active_player_ids` chỉ xem và thả biểu cảm trong ván. Viewer không gửi biểu cảm.

| Lệnh | Ai, khi nào | Ví dụ JSON |
| --- | --- | --- |
| `create_room` | Socket chưa gắn phiên, tạo Lobby và trở thành Host. | `{"type":"create_room","request_id":"1","name":"An"}` |
| `join_room` | Socket chưa gắn phiên. `player` vào mọi trạng thái, vào ngoài Lobby thì Chờ. `viewer` xem mọi trạng thái, kể cả khi buổi đã chốt, và không chiếm suất người chơi. `player` chỉ vào khi buổi chưa chốt. Phòng có tối đa 3 Viewer. | `{"type":"join_room","request_id":"2","room_code":"AB1234","name":"Bình","role":"player"}` |
| `resume_session` | Socket chưa gắn phiên. Mọi trạng thái. | `{"type":"resume_session","request_id":"3","room_code":"AB1234","session_token":"session-example"}` |
| `set_waiting` | Host/Player, Lobby. | `{"type":"set_waiting","request_id":"4","is_waiting":true}` |
| `select_tickets` | Host/Player, Lobby, không Chờ. Thay toàn bộ lựa chọn bằng 1–3 ID khác nhau từ 6 gợi ý của mình. | `{"type":"select_tickets","request_id":"5","ticket_ids":["t1","t2"]}` |
| `set_round_config` | Host, Lobby. Thay toàn bộ cấu hình của ván kế tiếp. | `{"type":"set_round_config","request_id":"6","host_token":"host-example","round_config":{"mode":"double_kinh","normal_draw_interval_ms":8000,"is_speed_enabled":true,"is_golden_goat_enabled":true}}` |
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
| `state` | Từng socket đã gắn phiên, mọi trạng thái, chỉ ghép PrivateState của socket đó. | `{"type":"state","room":{"room_code":"AB1234","revision":1,"phase":"lobby","round_config":{"mode":"traditional","normal_draw_interval_ms":7000,"is_speed_enabled":false,"is_golden_goat_enabled":false},"round_id":null,"participants":[{"participant_id":"p1","name":"An","role":"host","is_connected":true,"is_waiting":true,"score_points":0,"wins":0,"full_ticket_wins":0}],"active_player_ids":[],"draw_interval_ms":7000,"next_draw_at_ms":null,"is_paused_for_host":false,"host_transfer_at_ms":null,"draws":[],"golden_number":null,"claim_window":null,"pot_points":0,"round_result":null,"awards":[],"is_session_ended":false},"private":{"ticket_selection":null,"markers":[],"claim_locked_until_draw_index":null,"challenge":null}}` |
| `ack` | Riêng socket gửi command hợp lệ, mọi trạng thái. | `{"type":"ack","request_id":"5","revision":8}` |
| `error` | Riêng socket gửi command bị từ chối. `request_id` là null nếu không đọc được. `challenge` chỉ có giá trị khi kinh sai. | `{"type":"error","request_id":"9","code":"FALSE_CLAIM","message":"Tờ chưa đủ kinh.","challenge":"Hãy chúc mọi người một câu Tết vui vẻ!"}` |
| `reaction` | Cả phòng, ngay khi server chấp nhận biểu cảm. | `{"type":"reaction","participant_id":"p1","reaction":"clap","sent_at_ms":1798761600000}` |
| `host_granted` | Riêng socket của Host mới, sau khi chuyển quyền thủ công hoặc tự động. Vai mới và cũ được phát qua `state`. | `{"type":"host_granted","host_token":"new-host-example"}` |

| `claim_challenge` | Cả phòng, kể cả Viewer, ngay khi server xác định kinh sai. | `{"type":"claim_challenge","participant_id":"p1","round_id":"r1","draw_index":20,"challenge":"Hãy chúc mọi người một câu Tết vui vẻ!"}` |

Số mới, cửa sổ claim, kết quả ván và danh hiệu được truyền lần lượt qua `state.room.draws`, `claim_window`, `round_result` và `awards`. UI đối chiếu `round_id` và `draw_index` để xử lý số mới, không phát lại lịch sử khi nối lại. Khi bật Siêu tốc, UI chỉ hiển thị số.

### Mã lỗi

| Mã | Khi dùng |
| --- | --- |
| `INVALID_MESSAGE` | JSON lỗi, trường sai kiểu, thiếu trường hoặc frame không hỗ trợ. |
| `UNKNOWN_TYPE` | `type` không có trong hợp đồng. |
| `INVALID_INPUT` | Tên, mã phòng, mode, biểu cảm hoặc giá trị ngoài miền. |
| `NOT_IN_ROOM` / `ALREADY_IN_ROOM` | Thao tác cần phiên hoặc mở phiên thứ hai trên cùng socket. |
| `ROOM_NOT_FOUND` / `ROOM_FULL` | Không có phòng hoặc đã đủ 50 suất Host/Player hay 3 suất Viewer cho vai được yêu cầu. |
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
| `RATE_LIMITED` | Vượt hạn mức biểu cảm một lần mỗi hai giây mỗi phiên. |

## 4. Luật chấm điểm và trường hợp biên

- Server tạo sáu tờ theo từng người trong Lobby. Mọi ô có số phải phân biệt trong cùng tờ. Các tờ có thể chia sẻ số. Hàng đủ khi cả năm số của hàng đã xuất hiện. Dấu thủ công chỉ giúp theo dõi, không làm thay đổi kết quả chấm.
- Truyền thống cần ít nhất một hàng đủ. Kinh đôi cần hai hàng đủ trên cùng tờ. Full tờ cần đủ cả 45 số. Điều kiện phải vừa đạt ở số hiện tại, tính bằng cách so sánh tập số trước và sau lượt quay. Ván kết thúc ở đợt claim hợp lệ đầu tiên. Hũ chỉ được trao ở ván có mode Full tờ.
- Tất cả báo kinh hợp lệ cho cùng một lượt trong cửa sổ 5 giây được tính đồng thắng. Nhiều command hợp lệ từ cùng một người hợp nhất theo ID tờ, mỗi người nhận đúng một suất. Nếu báo nhiều tờ và chỉ một số tờ đủ kinh, server chỉ ghi nhận các tờ đủ kinh. Khi không tờ nào đạt, server khóa claim đến lượt kế tiếp và phát thử thách “Hãy chúc mọi người một câu Tết vui vẻ!” cho cả phòng qua `claim_challenge`. Người báo sai đồng thời nhận `FALSE_CLAIM`. Claim đã được chấp nhận vẫn có hiệu lực nếu sau đó người đó báo sai.
- Mỗi ván có quỹ thưởng cơ bản 100 điểm. Với `n` người thắng, mỗi người nhận phần nguyên của `100 / n`, phần dư vào hũ. Mỗi người chỉ nhận một suất dù thắng nhiều tờ. Dê Vàng chọn một số vàng bí mật khi bắt đầu. Nếu số đó tạo chiến thắng thì mỗi người thắng nhận thêm một khoản bằng `base_points`, ghi riêng trong `golden_bonus_points`. Khoản nhân đôi này giữ quỹ cơ bản ở 100 và không nhân phần hũ.
- Khi bắt đầu mỗi ván, cộng 20 điểm vào hũ từ hệ thống, không trừ điểm của ai. Khi chốt ván có người thắng, đưa phần dư của quỹ 100 vào hũ trước. Nếu là ván Full tờ, chia nguyên số điểm đang có trong hũ cho tất cả người thắng, ghi phần mỗi người vào `pot_points` của Winner và để phần dư lại trong hũ. Các mode khác giữ hũ cho ván sau. Nếu hết số mà không có người thắng, quỹ 100 không được phát và hũ giữ khoản đã cộng. Toàn bộ chỉ là điểm vui.
- Khi chốt buổi, trao danh hiệu **Vua điểm**, **Vua kinh**, **Vua Full tờ** cho người đạt điểm, số ván thắng hoặc số ván thắng Full tờ cao nhất tương ứng. Có đồng hạng thì cùng nhận. Không trao danh hiệu có giá trị cao nhất bằng 0.
- Rớt mạng trong ván giữ nguyên tờ, dấu, điểm, trạng thái Chờ và kết quả claim đã nhận. Nối lại thay thế socket cũ và nhận snapshot hiện tại, gồm vai hiện hành. Socket cũ không còn quyền gửi. Host rớt mạng áp dụng quy tắc tạm dừng và chuyển quyền ở mục 2.
- Phiên giữ 30 phút kể từ khi ngắt kết nối, áp dụng cả Host, Player và Viewer. Trong thời gian đó phiên giữ suất của vai tương ứng. Hết hạn, token phiên bị vô hiệu và giải phóng suất. Điểm và danh hiệu đã có tiếp tục gắn với ID thành viên cũ đến khi phòng bị dọn. Nếu Host đã hết phiên và chưa có người thay, chuyển quyền ngay khi có Player đủ điều kiện. Khi không còn socket kết nối và mọi phiên đã hết hạn, dọn phòng kể cả ván đang tạm dừng. Khởi động lại server làm mất toàn bộ phòng, điểm và phiên.
- Nếu command và timer đến sát hạn, task phòng kiểm tra hạn trước khi chấp nhận command. Command đến quá hạn không được áp lại cho lượt khác. Lặp claim đã chấp nhận không thêm suất, thao tác đặt dấu/đặt Chờ với giá trị cũ không tạo thay đổi mới. Biểu cảm tối đa một lần mỗi hai giây mỗi phiên.
