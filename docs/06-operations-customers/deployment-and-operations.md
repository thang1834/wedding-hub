# Triển Khai Và Vận Hành — Wedding Hub

> Thiết kế đích v1.0.0: Rust Axum modular monolith, Nuxt 4 PWA, PostgreSQL,
> Redis, object storage S3-compatible. Liên quan:
> [architecture.md](../03-backend-data/architecture.md),
> [platform-rules.md](../03-backend-data/platform-rules.md),
> [observability-and-slo.md](observability-and-slo.md),
> [app-release-rules.md](app-release-rules.md).

## 1. Môi trường

| Môi trường | Mục đích | Dữ liệu | Ghi chú |
|---|---|---|---|
| Local | Phát triển | Seed demo #14 | Chạy lặp lại được bằng một lệnh/kịch bản |
| CI | Cổng merge | Dữ liệu giả trong test | Không bí mật production |
| Staging | Nghiệm thu, diễn tập phát hành/khôi phục | Giả giống thật về quy mô | Không dữ liệu khách thật, không thanh toán thật |
| Production | Vận hành thật | Dữ liệu thật | Chỉ phát hành từ `main` xanh đầy đủ |

Mỗi môi trường tách: cơ sở dữ liệu, Redis, bucket media, khóa ký, webhook
secret, tài khoản ngân hàng/cổng thanh toán. Thiếu biến môi trường bắt buộc
thì backend không khởi động (#1).

## 2. Thành phần vận hành

- **API Rust Axum** không trạng thái, chạy nhiều bản sau cân bằng tải; phiên
  và rate limit ở Redis/PostgreSQL, không giữ trong bộ nhớ tiến trình.
- **Frontend Nuxt 4**: trang công khai/storefront/danh mục SSR cho SEO (#12,
  #38), khu đăng nhập/PWA; tài nguyên tĩnh qua CDN/cache.
- **Worker job nền**: hết hạn hold, nhắc hạn, đối soát, sinh biến thể ảnh,
  export, thông báo; hàng đợi Redis, job idempotent, hàng đợi chết có cảnh báo.
- **PostgreSQL**: nguồn sự thật cho booking/tiền/lịch; sao lưu liên tục.
- **Redis**: cache, hàng đợi, rate limit; mất Redis không mất dữ liệu giao dịch.
- **Object storage**: media, gallery, hợp đồng PDF, export; bucket riêng theo
  môi trường, vòng đời file tạm/export tự xóa.

## 3. Phát hành

1. Kiểm tra đầy đủ xanh trên đúng commit phát hành (không chỉ CI nhanh theo
   vùng thay đổi), gồm migration từ đầu và E2E luồng vàng.
2. Gắn thẻ phiên bản từ `v1.0.0`, ghi chú phát hành tiếng Việt: tính năng
   theo số catalog, thay đổi chính sách, việc người dùng cần làm.
3. Sao lưu/snapshot trước phát hành có migration hoặc thay đổi tiền/lịch.
4. Phát hành theo bước: migration mở rộng tương thích ngược → API → worker →
   frontend; kiểm tra sức khỏe và metric lỗi sau mỗi bước.
5. Kiểm tra khói production bằng tài khoản kiểm thử riêng: đăng nhập, mở
   storefront, tạo hold thử trên tenant kiểm thử, webhook giả lập ở chế độ
   kiểm thử nếu nhà cung cấp hỗ trợ; không tạo booking/tiền thật.
6. Thông báo nhà cung cấp khi phát hành chạm lịch/thanh toán/giao diện vận
   hành; tránh phát hành lớn cuối tuần/ngày đẹp cao điểm trừ hotfix.

Chỉ phát hành production khi chủ dự án đồng ý theo
[git-and-review-rules.md](../05-quality-process/git-and-review-rules.md).
*Quyết định mở — cần chủ dự án chốt:* nhà cung cấp hạ tầng/khu vực máy chủ
và ai giữ quyền phát hành.

## 4. Migration khi phát hành

- Migration sqlx tăng dần, không sửa migration đã phát hành; thay đổi phá vỡ
  đi mở rộng → chuyển dữ liệu → thu hẹp qua nhiều bản.
- Backfill tiền/lịch idempotent, đối chiếu số dòng/tổng tiền trước-sau, có
  kịch bản dừng và quay lui.
- Migration dài chạy ngoài giờ cao điểm, khóa bảng ngắn; đo thời gian trên
  bản sao staging có quy mô gần production.

## 5. Quay lui (rollback)

- Ưu tiên quay lui ứng dụng về bản trước khi migration còn tương thích ngược.
- Nếu migration đã thu hẹp/phá vỡ: khôi phục từ sao lưu trước phát hành theo
  runbook, chấp nhận mất dữ liệu ghi sau mốc sao lưu chỉ khi chủ dự án quyết
  định và có kế hoạch đối soát booking/tiền phát sinh.
- Tắt tính năng lỗi bằng cờ tính năng (feature flag) cho coupon, quảng cáo,
  AI, tích hợp mới; không dùng cờ để tắt kiểm tra quyền/tiền/lịch.
- Sau quay lui: thông báo người dùng bị ảnh hưởng, ghi biên bản, thêm test
  hồi quy vào [test-cases.md](../05-quality-process/test-cases.md).

## 6. Sao lưu và khôi phục

Theo mục tiêu [nonfunctional-requirements.md](../05-quality-process/nonfunctional-requirements.md):
RPO giao dịch ≤15 phút, RTO cốt lõi ≤4 giờ (đề xuất).

- PostgreSQL: sao lưu liên tục/WAL + bản đầy đủ định kỳ, mã hóa, giữ ở nơi
  tách khỏi máy chủ chính, vòng quay rõ ràng.
- Media: bucket sao chép/versioning cho gallery/hợp đồng; file tạm/export
  vòng đời ngắn, không sao lưu dài.
- Bí mật/cấu hình: sao lưu trong secret manager, kiểm tra khôi phục khóa ký
  và webhook secret.
- Diễn tập khôi phục hằng quý vào môi trường tách: đo thời gian thật, đối
  chiếu booking/tiền/media checksum, ghi kết quả vào sổ vận hành.
- Dữ liệu đã xóa theo [privacy](../04-security-privacy/privacy-and-compliance.md)
  hết khỏi sao lưu theo vòng quay; khôi phục toàn hệ thống không làm sống
  lại dữ liệu đã xóa mà không ghi nhận.

## 7. Vận hành media

- Biến thể ảnh sinh bất đồng bộ; lỗi sinh biến thể vào hàng đợi thử lại,
  không chặn upload gốc.
- Theo dõi dung lượng/băng thông theo tổ chức; cảnh báo gallery sắp hết hạn
  cho studio/cặp đôi trước khi ngừng tải (#84).
- Quét mã độc và loại EXIF vị trí cho ảnh công khai theo
  [security-rules.md](../04-security-privacy/security-rules.md).
- File gốc studio: checksum khi ingest (#82), ít nhất hai bản sao; kiểm tra
  toàn vẹn định kỳ mẫu.

## 8. Runbook sự cố thường gặp

| Sự cố | Xử lý đầu tiên |
|---|---|
| Webhook ngân hàng dồn/tồn đọng | Kiểm tra hàng đợi đối soát, không xác nhận tay hàng loạt; thông báo vendor chậm xác nhận |
| Job hết hạn hold không chạy | Chạy tay job idempotent, kiểm tra hold quá hạn, thông báo bên bị ảnh hưởng |
| Trùng lịch phát hiện sau xác nhận | Đóng băng thay đổi booking liên quan, mở tranh chấp #71, liên hệ hai bên, không tự hủy im lặng |
| Thông báo email/Zalo thất bại hàng loạt | Chuyển thông báo trong ứng dụng, kiểm tra nhà cung cấp, gửi lại có kiểm soát chống trùng |
| Storage/media lỗi | Trang thiệp/booking vẫn chạy không ảnh; xếp hàng sinh biến thể, thông báo gallery chậm |
| Redis lỗi | API suy giảm cache/rate limit có kiểm soát; job nền tạm dừng an toàn, không mất booking/tiền |
| Nghi lộ dữ liệu/token | Thu hồi phiên/token/khóa, bảo toàn audit, theo [privacy](../04-security-privacy/privacy-and-compliance.md) mục 11 |

## 9. Checklist vận hành định kỳ

- Hằng ngày: hàng đợi đối soát chưa khớp, hold hết hạn, thông báo thất bại,
  job chết, export bất thường.
- Hằng tuần: dung lượng media/DB, dependency có bản vá bảo mật, tài khoản
  nền tảng không dùng, khóa API không dùng.
- Hằng tháng: báo cáo SLO, rà soát quyền quản trị, chi phí hạ tầng theo tenant.
- Hằng quý: diễn tập khôi phục, rà soát [risk-register.md](risk-register.md),
  kiểm thử tải trước mùa cao điểm.
