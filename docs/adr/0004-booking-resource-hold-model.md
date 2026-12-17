# ADR-0004: Đặt Lịch Theo Tài Nguyên, Hold Có Thời Hạn, Chống Trùng Nguyên Tử

- Trạng thái: Accepted
- Ngày: 2026-12-17

## Bối cảnh (Context)

Tài nguyên cưới khan hiếm và đa dạng: photographer/makeup/MC đích danh, sảnh/ca
tiệc, phòng chụp/phòng makeup, từng chiếc váy/áo dài/vest, xe, thiết bị decor,
đội bê tráp. Mỗi tài nguyên cần thời gian đệm khác nhau: di chuyển, setup/tháo
dỡ theo giờ venue cho phép, vệ sinh, giặt/ủi/kiểm tra váy, bảo trì. Một số tài
nguyên có sức chứa lớn hơn 1 (sảnh chia khu, đội phục vụ, nhiều phòng chụp).
Ngày đẹp/mùa cưới nhiều người tranh cùng một lịch; "giữ miệng" vô thời hạn và
kiểm tra trùng chỉ theo giờ bắt đầu–kết thúc là nguồn tranh chấp chính. Đổi ngày
phải kiểm tra lại toàn bộ tài nguyên, không mặc định ngày mới còn trống.

## Quyết định (Decision)

- Mọi đặt chỗ tạo `resource_reservation` cho từng tài nguyên: khoảng thời gian
  thực hiện cộng `buffer_before`/`buffer_after` thành khoảng chiếm dụng; kèm
  địa điểm, sức chứa dùng (`capacity_used`) và trạng thái.
- Chống trùng nguyên tử ở database: PostgreSQL exclusion constraint trên
  (tài nguyên, khoảng chiếm dụng) cho tài nguyên độc quyền sức chứa 1; tài
  nguyên sức chứa > 1 kiểm tra tổng `capacity_used` trong cùng transaction có
  khóa hàng tài nguyên. Kiểm tra ở tầng ứng dụng chỉ để báo lỗi thân thiện,
  không phải hàng rào cuối.
- Hold (giữ lịch tạm) là reservation trạng thái `hold` có `expires_at` theo
  chính sách của nhà cung cấp/danh mục; job nền tự giải phóng khi hết hạn và
  thông báo hai phía. Gia hạn là hành động có audit, không tự gia hạn im lặng.
  Chỉ khi cọc được xác nhận từ đối soát (ADR-0005) booking mới chuyển xác nhận
  chính thức; hold, chưa cọc, đã cọc, lịch nội bộ/nghỉ phép hiển thị khác nhau.
- Lịch khả dụng gồm giờ làm/ca, ngày nghỉ, blackout, giới hạn ca/ngày và giờ
  nghỉ tối thiểu của nhân sự; tìm kiếm "còn lịch ngày X" chỉ hứa khi nhà cung
  cấp đã bật lịch khả dụng (ADR-0010).
- Máy trạng thái booking tách bốn trục: thương mại, lịch, thanh toán, sản
  xuất/quyết toán (tính năng 57); không dùng một trạng thái "đã đặt" mơ hồ.
- Đổi ngày/hạng mục: giữ nguyên reservation cũ cho tới khi toàn bộ tài nguyên
  của ngày mới kiểm tra xong trong một transaction, rồi mới nhả ngày cũ và tính
  chênh lệch giá theo mùa vụ (tính năng 64). Hết lịch thì danh sách chờ theo thứ
  tự đăng ký (tính năng 69).

## Hệ quả (Consequences)

- Không thể đặt trùng kể cả khi hai sale thao tác cùng lúc hoặc API bị gọi lại;
  lỗi trùng lịch trả về rõ tài nguyên nào, khoảng nào xung đột.
- Mô hình buffer/sức chứa phức tạp hơn lịch hẹn thông thường; giao diện phải
  giải thích vì sao một khung giờ "trông trống" nhưng không đặt được.
- Hold hết hạn tự nhả có thể làm cặp đôi mất lịch nếu chậm cọc; bù bằng nhắc hạn
  trước khi hết và chính sách gia hạn minh bạch.
- Thời lượng hold mặc định theo danh mục là quyết định mở — cần chủ dự án chốt
  cùng chính sách cọc/hủy; hệ thống cấu hình được theo nhà cung cấp.

## Phương án đã cân nhắc (Alternatives)

- Chỉ kiểm tra trùng ở tầng ứng dụng (SELECT rồi INSERT): có race condition,
  bị loại cho tài nguyên tiền thật.
- Khóa toàn bộ lịch nhà cung cấp khi đặt: đơn giản nhưng chặn đặt song song
  không liên quan, giảm thông lượng mùa cao điểm.
- Mỗi loại tài nguyên một bảng lịch riêng (lịch sảnh, lịch váy, lịch người):
  nhân bản logic trùng/hold/buffer và khó booking nhiều tài nguyên nguyên tử.
