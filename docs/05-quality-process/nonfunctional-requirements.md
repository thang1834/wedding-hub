# Yêu Cầu Phi Chức Năng — Wedding Hub

> Thiết kế đích v1.0.0. Số ngưỡng là mục tiêu đề xuất để kiểm chứng ở
> [test-plan.md](test-plan.md), không phải cam kết đã đo.
> *Quyết định mở — cần chủ dự án chốt:* ngưỡng chính thức sau khi có dữ liệu
> tải thật và ngân sách hạ tầng.

## 1. Hiệu năng

| Luồng | Mục tiêu đề xuất (p95) | Ghi chú |
|---|---|---|
| Trang storefront/danh mục SSR (#35, #38) | Nội dung chính < 2,5 giây trên 4G phổ thông | Cache trang công khai, ảnh biến thể đúng kích thước |
| Tìm kiếm/lọc nhà cung cấp (#37) | API < 800 ms | Chỉ mục địa bàn/danh mục/ngày; lịch trống tóm tắt cache ngắn |
| Dashboard cặp đôi (#34), lịch nhà cung cấp (#74) | API < 1 giây | Phân trang, không tải toàn bộ khách/ảnh một lần |
| RSVP mở thiệp/gửi trả lời (#22) | < 1,5 giây trên điện thoại phổ thông | Trang nhẹ, ít script, dùng được mạng yếu |
| Giữ lịch/xác nhận booking (#54–#56) | API < 1 giây, đúng đắn ưu tiên hơn tốc độ | Khóa giao dịch ngắn, không giữ khóa khi gọi dịch vụ ngoài |
| Webhook đối soát (#62) | Nhận và xếp hàng < 500 ms, xử lý bất đồng bộ | Idempotent, hàng đợi chưa khớp tách riêng |
| Gallery thumbnail (#83) | Lưới ảnh cuộn mượt, tải lười | Biến thể ảnh, CDN/cache media công khai có kiểm soát |
| Export Excel/PDF (#32, #91) | Job nền, thông báo khi xong | Không chặn request; giới hạn dòng theo quyền |

Ảnh portfolio/gallery phải có biến thể theo thiết bị; không gửi file gốc
cho lưới xem trước. Trang thiệp không tải thư viện nặng không cần thiết vì
khách mời nhiều người lớn tuổi, máy yếu.

## 2. Khả dụng và độ tin cậy

- Mục tiêu khả dụng đề xuất: 99,5% tháng cho web/API ở v1.0.0, nâng dần theo
  quy mô; cửa sổ bảo trì thông báo trước, tránh cuối tuần/ngày đẹp cao điểm.
- Luồng không được mất dữ liệu khi lỗi một phần: webhook thanh toán, xác
  nhận booking, RSVP, check-in khách, chọn ảnh. Thao tác gửi lại an toàn
  nhờ idempotency; giao diện nói rõ trạng thái "đang xử lý" thay vì báo
  thành công giả.
- Suy giảm có kiểm soát: bản đồ lỗi thì hiện địa chỉ chữ; email/Zalo lỗi thì
  thông báo trong ứng dụng vẫn còn; tìm kiếm nâng cao lỗi thì lọc cơ bản
  vẫn chạy; gallery tải gốc chậm không chặn chọn ảnh.
- Job nền (hết hạn hold, nhắc hạn, đối soát, sinh biến thể ảnh) chạy lại
  được, có hàng đợi chết (dead-letter) và cảnh báo tồn đọng; xem
  [observability-and-slo.md](../06-operations-customers/observability-and-slo.md).

## 3. Tải đỉnh mùa cưới

- Đỉnh tải theo lịch: cuối tuần, tháng cao điểm cưới, ngày đẹp, buổi tối
  khi cặp đôi gửi thiệp hàng loạt, sáng ngày cưới check-in/điều phối.
- Thiết kế chịu đỉnh gấp nhiều lần tải trung bình cho đọc công khai và RSVP
  bằng cache, hàng đợi ghi, giới hạn tần suất công bằng theo tenant/token.
- Một nhà cung cấp nổi tiếng/ngày đẹp không làm chậm tenant khác: giới hạn
  tài nguyên theo tổ chức cho export, import, sinh ảnh, API.
- Trước mùa cao điểm: kiểm thử tải kịch bản ở [test-plan.md](test-plan.md)
  mục 6, rà soát dung lượng storage/băng thông gallery, trực vận hành theo
  [support-and-training.md](../06-operations-customers/support-and-training.md).

## 4. Sao lưu, khôi phục

| Hạng mục | Mục tiêu đề xuất |
|---|---|
| RPO dữ liệu giao dịch (booking, tiền, hợp đồng) | ≤ 15 phút (sao lưu liên tục/WAL) |
| RPO media (gallery, file gốc) | ≤ 24 giờ, bản sao ở vùng/bucket tách |
| RTO khôi phục dịch vụ cốt lõi | ≤ 4 giờ |
| Diễn tập khôi phục | Hằng quý, khôi phục thử vào môi trường tách |
| Kiểm tra toàn vẹn | Checksum file gốc studio, đối chiếu số dòng/tổng tiền sau khôi phục |

Chi tiết vận hành ở
[deployment-and-operations.md](../06-operations-customers/deployment-and-operations.md).
Mất file ảnh gốc của cặp đôi là sự cố nghiêm trọng: ingest thẻ nhớ có
checksum, ít nhất hai bản sao trước khi thẻ được tái sử dụng (#82).

## 5. Bảo mật và riêng tư

Theo [security-rules.md](../04-security-privacy/security-rules.md) và
[privacy-and-compliance.md](../04-security-privacy/privacy-and-compliance.md):
cách ly tenant, RBAC, token link, audit, mã hóa khi truyền/lưu, sao lưu mã
hóa. Yêu cầu phi chức năng không được đánh đổi lấy tốc độ bằng cách bỏ kiểm
tra quyền/phạm vi.

## 6. Khả năng tiếp cận và tương thích

- Web/PWA responsive từ điện thoại nhỏ tới màn hình lớn; thao tác chính
  chạm được, chữ đủ lớn cho khách mời lớn tuổi ở trang thiệp/RSVP.
- Mục tiêu WCAG 2.2 AA cho luồng chính: tương phản, điều hướng bàn phím,
  nhãn biểu mẫu, thông báo lỗi đọc được bằng trình đọc màn hình, không chỉ
  dùng màu để báo trạng thái lịch/tiền.
- Trình duyệt: hai phiên bản mới nhất của Chrome/Edge/Safari/Firefox và
  trình duyệt trong Zalo/Messenger cho trang thiệp; suy giảm nhẹ nhàng khi
  JavaScript yếu ở trang công khai/thiệp.
- Thiết bị: điện thoại Android phổ thông là chuẩn kiểm thử; ekip hiện
  trường dùng được ngoài trời nắng, mạng yếu, pin thấp (check-in, lịch ca).
- Song ngữ Việt/Anh cho thiệp/website cưới ở GĐ5 (#107); định dạng ngày/tiền
  theo locale, ngày âm hiển thị kèm ngày dương rõ ràng.

## 7. Khả năng mở rộng và chi phí

- Modular monolith Rust (#1) mở rộng ngang API không trạng thái; PostgreSQL
  là điểm cần theo dõi chỉ mục/khóa giao dịch lịch-tiền trước khi nghĩ tới
  tách dịch vụ. Quyết định tách module thành dịch vụ riêng cần ADR.
- Media là chi phí lớn nhất: biến thể ảnh, hết hạn gallery, gói lưu trữ,
  xóa file tạm theo chính sách; theo dõi dung lượng theo tổ chức.
- Cache Redis chỉ cho dữ liệu suy ra được; mất Redis không mất booking/tiền,
  rate limit suy giảm có kiểm soát.

## 8. Quan trắc

Log cấu trúc, metric, trace, SLO và cảnh báo theo
[observability-and-slo.md](../06-operations-customers/observability-and-slo.md).
Không đo được thì không cam kết: mỗi ngưỡng ở tài liệu này phải có metric
hoặc kịch bản kiểm thử tương ứng trước khi công bố ra ngoài.

## 9. Kiểm chứng

- Hiệu năng: kiểm thử tải trước GĐ2/GĐ3 và trước mùa cao điểm, ghi cấu hình
  + dữ liệu tải kèm kết quả.
- Khả dụng: báo cáo SLO tháng, biên bản sự cố, diễn tập khôi phục hằng quý.
- Tiếp cận: kiểm tra tự động + thủ công luồng thiệp/RSVP/booking mỗi giai đoạn.
- Tương thích: ma trận thiết bị/trình duyệt ở [test-plan.md](test-plan.md),
  cập nhật khi có Tauri/mobile (#101).
