# Quan Trắc Và SLO — Wedding Hub

> Thiết kế đích v1.0.0 cho tính năng #13. Liên quan:
> [deployment-and-operations.md](deployment-and-operations.md),
> [nonfunctional-requirements.md](../05-quality-process/nonfunctional-requirements.md),
> [analytics-events.md](analytics-events.md) (đo sản phẩm, tách khỏi log vận hành).

## 1. Nguyên tắc

- Đo để phát hiện sớm thiệt hại cưới hỏi: trùng lịch, tiền chưa đối soát,
  hold không nhả, thông báo hạn cọc không gửi, gallery không tải được.
- Log/metric/trace không chứa mật khẩu, token link, SĐT đầy đủ, nội dung sổ
  tiền mừng, số tài khoản đầy đủ. Mã truy vết nối request → job → webhook.
- Cảnh báo phải có người nhận, mức ưu tiên và runbook; cảnh báo không ai xử
  lý thì tắt hoặc sửa ngưỡng, không để nhiễu.

## 2. Log cấu trúc

JSON một dòng mỗi sự kiện: thời gian UTC, mức, dịch vụ/module, mã truy vết,
mã tenant/hồ sơ cưới đã rút gọn khi cần, hành động, kết quả, thời gian xử lý.
Log nghiệp vụ quan trọng: chuyển trạng thái booking/hold, đối soát khớp/
chưa khớp, hoàn tiền/clawback, break-glass hỗ trợ, export dữ liệu, thu hồi
token/phiên. Audit log nghiệp vụ (#11) tách khỏi log kỹ thuật và lưu lâu hơn
theo [privacy](../04-security-privacy/privacy-and-compliance.md).

## 3. Metric

| Nhóm | Metric chính |
|---|---|
| API | Tỉ lệ lỗi, độ trễ p50/p95/p99 theo endpoint, 429 rate limit |
| Lịch/booking | Hold tạo/hết hạn/gia hạn, xung đột lịch bị chặn, booking theo trạng thái, đổi/hủy |
| Thanh toán | Webhook nhận/trùng/sai chữ ký, giao dịch chưa khớp theo tuổi hàng đợi, thời gian đối soát, hoàn tiền chờ |
| Thông báo | Gửi/thất bại/thử lại theo kênh email/trong ứng dụng/Zalo/SMS |
| Job nền | Độ sâu hàng đợi, tuổi job cũ nhất, job chết, thời gian chạy |
| Media | Upload lỗi, sinh biến thể tồn đọng, dung lượng/băng thông theo tổ chức |
| Marketplace | Tìm kiếm, RFQ, báo giá, tỉ lệ phản hồi vendor (số liệu vận hành tổng hợp) |
| Hạ tầng | CPU/RAM, kết nối PostgreSQL, khóa giao dịch chờ, Redis, storage |
| Bảo mật | Đăng nhập thất bại, dò token, export vượt ngưỡng, break-glass |

Metric theo tenant chỉ dùng vận hành/hỗ trợ; không lộ số liệu tenant này cho
tenant khác.

## 4. Tracing

Truy vết phân tán cho luồng: gửi RFQ → báo giá → hold → hợp đồng → webhook
đối soát → thông báo; và upload → sinh biến thể → gallery. Mỗi webhook/job
mang mã truy vết gốc để đối chiếu khi tranh chấp. Lấy mẫu truy vết thành
công thấp, giữ toàn bộ truy vết lỗi/tiền/lịch.

## 5. Health check

- `liveness`: tiến trình sống. `readiness`: PostgreSQL, Redis, storage, hàng
  đợi sẵn sàng; thiếu phụ thuộc thì không nhận traffic mới.
- Trang trạng thái nội bộ: API, worker, đối soát, thông báo, media; trang
  trạng thái công khai chỉ mức tổng thể, không lộ chi tiết tenant/sự cố bảo mật.

## 6. SLO và SLI đề xuất

*Quyết định mở — cần chủ dự án chốt:* ngưỡng chính thức và cam kết công khai;
bảng dưới là mục tiêu nội bộ v1.0.0.

| SLI | SLO đề xuất |
|---|---|
| Khả dụng API/web cốt lõi | 99,5%/tháng |
| RSVP/thiệp mở thành công | 99,9% yêu cầu hợp lệ |
| Webhook thanh toán được ghi nhận | 99,9% trong 1 phút, không mất giao dịch |
| Giao dịch chưa khớp được phân loại vào hàng đợi | 100% tự động; xử lý thủ công theo [support](support-and-training.md) |
| Job hết hạn hold chạy đúng hạn | 99% trong 5 phút sau hạn |
| Thông báo giao dịch gửi/ xếp hàng thử lại | 99% trong 5 phút |
| Gallery thumbnail sẵn sàng sau upload | 95% trong 10 phút (không tính file gốc rất lớn) |
| Sao lưu giao dịch | RPO ≤15 phút, diễn tập khôi phục hằng quý |

Đo SLO theo cửa sổ trượt, báo cáo tháng kèm sự cố và ngân sách lỗi còn lại;
hết ngân sách lỗi thì ưu tiên độ tin cậy hơn tính năng tăng trưởng.

## 7. Cảnh báo

| Cảnh báo | Mức | Hành động đầu tiên |
|---|---|---|
| Hàng đợi đối soát chưa khớp tăng/tuổi cao | Cao | Kiểm tra webhook ngân hàng, phân công đối soát, thông báo vendor bị ảnh hưởng |
| Webhook sai chữ ký/trùng bất thường | Cao | Kiểm tra cấu hình bí mật/nhà cung cấp, nghi giả mạo thì theo runbook bảo mật |
| Job hết hạn hold tồn đọng | Cao | Chạy job idempotent, kiểm tra lịch bị giữ quá hạn |
| Thông báo thất bại hàng loạt | Trung bình–cao tùy hạn cọc/ngày cưới | Chuyển kênh dự phòng, gửi lại chống trùng |
| Xung đột lịch bị chặn tăng đột biến | Trung bình | Kiểm tra ngày đẹp/lỗi lịch khả dụng của vendor |
| Dò token/đăng nhập thất bại tăng | Cao | Siết rate limit, kiểm tra token bị lộ, thu hồi nếu cần |
| Export dữ liệu vượt ngưỡng | Cao | Liên hệ chủ tổ chức/hồ sơ, tạm khóa export nếu nghi lạm dụng |
| Media sinh biến thể tồn đọng/storage đầy | Trung bình | Mở rộng worker/dung lượng, thông báo gallery chậm |
| Lỗi API/độ trễ vượt ngưỡng | Cao | Quay lui/tắt cờ tính năng theo [deployment](deployment-and-operations.md) |
| Sao lưu thất bại | Nghiêm trọng | Sửa ngay, không phát hành lớn cho tới khi sao lưu xanh |

Cảnh báo ngày cưới/hạn cọc sắp tới nâng mức ưu tiên: sự cố sáng ngày cưới
của khách thật xử lý như khẩn cấp dù số lượng nhỏ.

## 8. Chi phí quan trắc

Giữ log kỹ thuật ngắn hạn, audit dài hạn tách riêng; lấy mẫu trace; metric
tổng hợp thay vì log từng lượt xem. Rà soát chi phí log/media hằng tháng
cùng chi phí hạ tầng theo tenant.
