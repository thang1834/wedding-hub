# Checklist Sẵn Sàng Trước Khi Code — Wedding Hub

> Cổng vào GĐ0 (#1–14) và các giai đoạn sau của
> [feature-catalog.md](../01-product/feature-catalog.md). Chưa qua cổng thì
> chưa code phần phụ thuộc quyết định đó; phần không phụ thuộc vẫn làm được
> nếu ghi rõ giả định.
>
> Trạng thái 18/12/2026: chủ dự án đã cho phép code, GĐ0 nền tảng đã triển
> khai (backend Rust Axum, web Nuxt 4, CI tài liệu/backend/frontend). Các
> quyết định mở ở mục 2 (địa bàn, mô hình kiếm tiền, giá, chính sách tiền)
> vẫn chưa chốt và vẫn chặn phần phụ thuộc ở các giai đoạn sau.

## 1. Nguyên tắc cổng giai đoạn

1. Mỗi giai đoạn GĐ0–GĐ5 có cổng vào (quyết định + tài liệu + môi trường) và
   cổng ra (test + nghiệm thu + tài liệu khớp code) theo
   [test-plan.md](test-plan.md) mục 7 và
   [mvp-acceptance-criteria.md](../01-product/mvp-acceptance-criteria.md).
2. Quyết định mở chặn đúng phần phụ thuộc: chưa chốt mô hình giữ tiền thì
   chưa code payout thật, nhưng vẫn code được lịch/booking với double thanh toán.
3. Giả định mặc định trong tài liệu được phép dùng để thiết kế, nhưng khi
   chạm tiền thật, dữ liệu thật, hợp đồng thật phải có chốt của chủ dự án
   và rà soát pháp lý/kế toán tương ứng.
4. Không bỏ qua cổng vì áp lực ngày đẹp/mùa cưới; phát hành thiếu kiểm soát
   tiền/lịch gây thiệt hại lớn hơn chậm một đợt.

## 2. Quyết định phải chốt trước GĐ0/GĐ1

- [ ] Phạm vi địa lý và phân khúc mở đầu: tỉnh/thành nào, studio hay nhà hàng
  hay cặp đôi trước (chống bài toán con gà quả trứng, xem
  [risk-register.md](../06-operations-customers/risk-register.md)).
- [ ] Mô hình kiếm tiền giai đoạn đầu: thuê bao SaaS, hoa hồng booking, phí
  lead, quảng cáo, hay kết hợp ([pricing-and-packages.md](../01-product/pricing-and-packages.md)).
- [ ] Tiền của khách: trả thẳng nhà cung cấp (mặc định đề xuất) hay nền tảng
  giữ/đối soát hộ; ai chịu trách nhiệm hoàn tiền, hóa đơn.
- [ ] Chính sách hold mặc định: có giữ chưa cọc không, bao lâu, gia hạn,
  phí giữ chỗ.
- [ ] Khung chính sách hủy/hoàn tối thiểu nền tảng áp cho vendor hay vendor
  tự cấu hình hoàn toàn ([booking-cancellation-refund-policy.md](../01-product/booking-cancellation-refund-policy.md)).
- [ ] Mức xác thực hợp đồng điện tử: click/OTP hay chữ ký số cho giá trị cao.
- [ ] Chia sẻ SĐT cặp đôi ở bước RFQ; thời hạn lưu dữ liệu khách/gallery.
- [ ] 2FA bắt buộc cho vai nào; ngưỡng bốn mắt hoàn tiền/payout.
- [ ] Tên miền, thương hiệu, kênh hỗ trợ chính thức, địa chỉ báo cáo bảo mật.

Mỗi mục chưa chốt giữ nguyên dấu **"Quyết định mở — cần chủ dự án chốt"**
trong tài liệu liên quan; chốt xong cập nhật tài liệu + [ADR](../adr/README.md).

## 3. Tài liệu bắt buộc trước khi code từng phần

| Phần code | Tài liệu phải đủ rõ |
|---|---|
| GĐ0 nền tảng | [architecture](../03-backend-data/architecture.md), [data-model](../03-backend-data/data-model.md), [database-rules](../03-backend-data/database-rules.md), [security-rules](../04-security-privacy/security-rules.md), [rbac](../04-security-privacy/rbac-permission-matrix.md) |
| GĐ1 cặp đôi | [requirements](../01-product/requirements.md), [user-flows](../01-product/user-flows.md), [validation-rules](../02-design-frontend/validation-rules.md), [privacy](../04-security-privacy/privacy-and-compliance.md) |
| GĐ2 marketplace | [competitor-analysis](../01-product/competitor-analysis.md), quy tắc kiểm duyệt/đánh giá, [frontend-requirements](../02-design-frontend/frontend-requirements.md) |
| GĐ3 giao dịch | [booking-cancellation-refund-policy](../01-product/booking-cancellation-refund-policy.md), [api-specification](../03-backend-data/api-specification.md), [api-error-codes](../03-backend-data/api-error-codes.md), [external-integrations](../03-backend-data/external-integrations.md), rà soát pháp lý/kế toán |
| GĐ4 vận hành vendor | [module-detail](../03-backend-data/module-detail.md), quy trình studio/nhà hàng/tồn kho, [data-migration-and-import](../06-operations-customers/data-migration-and-import.md) |
| GĐ5 tăng trưởng | [pricing-and-packages](../01-product/pricing-and-packages.md), [analytics-events](../06-operations-customers/analytics-events.md), [app-release-rules](../06-operations-customers/app-release-rules.md) |

## 4. Môi trường và công cụ

- [ ] Repo, nhánh `main` bảo vệ, quy tắc PR/CI theo
  [git-and-review-rules.md](git-and-review-rules.md); Project board đủ 112 mục.
- [ ] Môi trường local/staging chạy lặp lại được: Rust, Nuxt 4, PostgreSQL,
  Redis, object storage giả lập; seed demo #14 không dữ liệu thật.
- [ ] Quản lý bí mật tách môi trường; thiếu biến bắt buộc fail-fast (#1).
- [ ] CI: fmt/clippy/test Rust, lint/typecheck/test Nuxt, kiểm tra liên kết
  tài liệu, quét bí mật/dependency.
- [ ] Sao lưu staging và diễn tập khôi phục đầu tiên trước dữ liệu thật.
- [ ] Kênh thông báo lỗi/cảnh báo vận hành nối tới người trực.

## 5. Dữ liệu thử và nghiệm thu

- [ ] Seed hai tenant + hai hồ sơ cưới + booking mọi trạng thái cho test
  chéo phạm vi.
- [ ] Double ngân hàng/webhook, email/Zalo, đồng hồ giả lập sẵn sàng trước GĐ3.
- [ ] Kịch bản nghiệm thu theo vai cho giai đoạn sắp code, gồm đường lỗi.
- [ ] Người ký nghiệm thu từng giai đoạn được chỉ định (RACI mục 8).

## 6. Tiêu chí bắt đầu từng giai đoạn

| Giai đoạn | Bắt đầu khi |
|---|---|
| GĐ0 | Quyết định mục 2 phần nền tảng đã chốt hoặc có giả định ghi rõ; tài liệu kiến trúc/RBAC/bảo mật đủ |
| GĐ1 | GĐ0 cổng ra xanh; quyền gia đình/sổ mừng và token RSVP đã chốt thiết kế |
| GĐ2 | Có nhà cung cấp mẫu thật sẵn sàng kiểm duyệt; chính sách đánh giá/coupon rõ |
| GĐ3 | Rà soát pháp lý/kế toán thanh toán-hợp đồng-hóa đơn; double ngân hàng; pentest kế hoạch |
| GĐ4 | Có studio/nhà hàng thí điểm vận hành thật để kiểm chứng CRM/tồn kho/BEO |
| GĐ5 | Lõi giao dịch ổn định, số liệu giữ chân vendor/cặp đôi đủ để ưu tiên tăng trưởng |

## 7. Việc cấm trước khi qua cổng

- Không nhập dữ liệu khách thật vào staging/demo; không dùng ảnh khách thật
  làm dữ liệu mẫu/portfolio.
- Không bật thanh toán thật, payout thật, hóa đơn thật trước rà soát pháp
  lý/kế toán và cổng GĐ3.
- Không phát hành production, xóa dữ liệu/nhánh, đổi chính sách tiền khi
  chưa có ý kiến chủ dự án.
- Không sao chép mã/nội dung/mẫu hợp đồng/ảnh của đối thủ (clean-room).
- Không hứa với nhà cung cấp/cặp đôi tính năng/ngày ra mắt ngoài catalog và
  cổng giai đoạn đã chốt.

## 8. RACI đề xuất

*Quyết định mở — cần chủ dự án chốt:* tên người cụ thể cho từng vai; bảng
dưới là khung trách nhiệm.

| Việc | Chủ dự án | Trưởng kỹ thuật | Sản phẩm/vận hành | Kiểm thử | Pháp lý/kế toán |
|---|---|---|---|---|---|
| Chốt phạm vi, giá, chính sách tiền/hủy | A | C | R | C | C |
| Kiến trúc, migration, bảo mật | A | R | C | C | I |
| Nghiệm thu giai đoạn | A | C | R | R | I |
| Phát hành production | A | R | C | C | I |
| Sự cố tiền/lịch/dữ liệu | A | R | R | C | C |
| Kiểm duyệt vendor/tranh chấp | A | I | R | I | C |

R = thực hiện, A = chịu trách nhiệm cuối, C = tham vấn, I = được thông báo.

## 9. Cổng chất lượng tổng hợp

- [ ] UI: đúng [design-principles](../02-design-frontend/design-principles.md),
  [ui-design-rules](../02-design-frontend/ui-design-rules.md), tiếng Việt,
  điện thoại phổ thông, trạng thái lỗi/rỗng/hết hạn.
- [ ] Backend: phạm vi tenant, máy trạng thái, giao dịch nguyên tử, audit,
  idempotency theo [backend-rules](../03-backend-data/backend-rules.md).
- [ ] Bảo mật: checklist [security-rules](../04-security-privacy/security-rules.md)
  mục 14 và test [security-testing-plan](../04-security-privacy/security-testing-plan.md).
- [ ] Vận hành: log/metric/cảnh báo, sao lưu, runbook theo
  [observability-and-slo](../06-operations-customers/observability-and-slo.md).
- [ ] Tài liệu: liên kết không gãy, quyết định mở đánh dấu đúng, catalog/issue/board đồng bộ.
