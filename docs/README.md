# Mục lục tài liệu Wedding Hub

Toàn bộ tài liệu thiết kế của Wedding Hub, tổ chức theo 6 nhóm đánh số
01–06 cộng thư mục quyết định kiến trúc `adr/`. Trạng thái: khởi tạo tài
liệu 17/12/2026; mã nguồn GĐ0–GĐ5 (tính năng 1–112) đã triển khai
18/12/2026 (backend Rust Axum `backend/`, web Nuxt 4 `apps/web/`, khung
Tauri 2 `apps/desktop/`), chưa deploy production; bản demo tĩnh GitHub
Pages tại <https://thang1834.github.io/wedding-hub/> (dữ liệu mẫu, gắn
nhãn demo). Bốn issue còn mở vì điều kiện bên ngoài: #101 (ứng dụng
native/store + khóa VAPID/thiết bị thật), #103 (token Zalo OA thật),
#108 (ACME/TLS tên miền riêng), #110 (đối tác bảo hiểm được cấp phép).
Bảng theo dõi dự án: [GitHub Project #14](https://github.com/users/thang1834/projects/14).
Tổng quan sản phẩm ở [README.md](../README.md), định hướng thiết kế ở
[DESIGN.md](../DESIGN.md), lịch sử thay đổi ở [CHANGELOG.md](../CHANGELOG.md).

Quy ước đọc:

- [feature-catalog.md](01-product/feature-catalog.md) là nguồn duy nhất về
  phạm vi: 112 tính năng đánh số cố định 1–112 theo giai đoạn GĐ0–GĐ5. Mọi
  tài liệu khác tham chiếu số tính năng, không đánh số lại.
- Mặc định về giá, tỷ lệ hoa hồng/cọc, thời hạn giữ lịch, bậc hoàn tiền, mô
  hình giữ tiền đều ghi **"Quyết định mở — cần chủ dự án chốt"** kèm đề xuất;
  đừng đọc chúng như cam kết đã quyết.
- Thuật ngữ tiếng Việt ↔ định danh tiếng Anh tra ở
  [glossary.md](01-product/glossary.md).

## 01 — Sản phẩm (`01-product/`)

| Tài liệu | Nội dung |
|---|---|
| [brd.md](01-product/brd.md) | BRD: bài toán, thị trường, năm phía tham gia, mô hình kinh doanh, phạm vi theo giai đoạn, chỉ số thành công, rủi ro |
| [requirements.md](01-product/requirements.md) | SRS: yêu cầu chức năng theo phía/giai đoạn truy vết tới tính năng #1–112, yêu cầu phi chức năng tóm tắt |
| [feature-catalog.md](01-product/feature-catalog.md) | Catalog cố định 112 tính năng (GĐ0: 1–14, GĐ1: 15–34, GĐ2: 35–52, GĐ3: 53–72, GĐ4: 73–94, GĐ5: 95–112), nguồn tạo issue/Project |
| [glossary.md](01-product/glossary.md) | Từ điển thuật ngữ cưới hỏi Việt Nam và nền tảng, ánh xạ định danh tiếng Anh cho code/API/CSDL |
| [user-flows.md](01-product/user-flows.md) | Luồng người dùng theo vai trò, gồm vòng RFQ → báo giá → hold → cọc → hợp đồng → sự kiện → quyết toán → đánh giá |
| [user-stories-use-cases.md](01-product/user-stories-use-cases.md) | User story và use case chi tiết kèm điều kiện chấp nhận theo vai trò |
| [mvp-acceptance-criteria.md](01-product/mvp-acceptance-criteria.md) | Định nghĩa MVP (GĐ0 + GĐ1 + lõi GĐ2/GĐ3, hẹp địa bàn/danh mục), cổng quyết định, tiêu chí nghiệm thu |
| [booking-cancellation-refund-policy.md](01-product/booking-cancellation-refund-policy.md) | Khung chính sách đặt lịch: loại tiền cọc/thanh toán trước/ký quỹ, bậc hoàn, đổi ngày, bất khả kháng, nhà cung cấp huỷ |
| [pricing-and-packages.md](01-product/pricing-and-packages.md) | Gói cặp đôi miễn phí/premium một lần, thuê bao nhà cung cấp, hoa hồng, chia chi phí coupon, quảng cáo nổi bật |
| [competitor-analysis.md](01-product/competitor-analysis.md) | Phân tích đối thủ Việt Nam/quốc tế và SaaS B2B, khoảng trống thị trường |
| [research-references.md](01-product/research-references.md) | Tham chiếu nghiên cứu: nguồn khảo sát, pattern học theo clean-room, cảnh báo license |

## 02 — Thiết kế & frontend (`02-design-frontend/`)

| Tài liệu | Nội dung |
|---|---|
| [design-principles.md](02-design-frontend/design-principles.md) | Nguyên tắc thiết kế toàn hệ thống: sản phẩm, UI/UX, backend, dữ liệu, bảo mật, vận hành |
| [frontend-requirements.md](02-design-frontend/frontend-requirements.md) | Yêu cầu frontend Nuxt 4 chi tiết tới màn hình/component theo vai trò |
| [ui-design-rules.md](02-design-frontend/ui-design-rules.md) | Quy tắc UI: bố cục, bảng dữ liệu, biểu mẫu, trạng thái, accessibility, design token |
| [validation-rules.md](02-design-frontend/validation-rules.md) | Quy tắc validation dùng chung frontend/backend theo loại dữ liệu |

## 03 — Backend & dữ liệu (`03-backend-data/`)

| Tài liệu | Nội dung |
|---|---|
| [architecture.md](03-backend-data/architecture.md) | Kiến trúc hệ thống: modular monolith Rust Axum, đa tenant, thành phần và luồng dữ liệu |
| [module-detail.md](03-backend-data/module-detail.md) | Chi tiết từng module domain: trách nhiệm, ranh giới, phụ thuộc |
| [data-model.md](03-backend-data/data-model.md) | Mô hình dữ liệu: thực thể, quan hệ, máy trạng thái booking/thanh toán |
| [api-specification.md](03-backend-data/api-specification.md) | Quy ước API `/api/v1` và danh mục endpoint dự kiến |
| [api-error-codes.md](03-backend-data/api-error-codes.md) | Danh mục mã lỗi SCREAMING_SNAKE_CASE, HTTP status, thông điệp tiếng Việt |
| [backend-rules.md](03-backend-data/backend-rules.md) | Quy tắc backend Rust: clean architecture thực dụng, transaction, job nền, bảo mật |
| [database-rules.md](03-backend-data/database-rules.md) | Quy tắc PostgreSQL: đặt tên, migration sqlx, chỉ mục, chống trùng lịch, audit/soft delete |
| [platform-rules.md](03-backend-data/platform-rules.md) | Quy tắc nền tảng dùng chung: tìm kiếm, cache, outbox/job, feature flag, rate limit |
| [external-integrations.md](03-backend-data/external-integrations.md) | Tích hợp ngoài: VietQR/đối soát, email/Zalo OA/SMS/push, ký điện tử, hoá đơn điện tử, AI |

## 04 — Bảo mật & quyền riêng tư (`04-security-privacy/`)

| Tài liệu | Nội dung |
|---|---|
| [security-rules.md](04-security-privacy/security-rules.md) | Quy tắc bảo mật: mô hình đe doạ, xác thực/phiên, IDOR, upload, bí mật, audit |
| [rbac-permission-matrix.md](04-security-privacy/rbac-permission-matrix.md) | Ma trận phân quyền resource × action × 10 vai trò × phạm vi dữ liệu |
| [privacy-and-compliance.md](04-security-privacy/privacy-and-compliance.md) | Quyền riêng tư: đồng ý xử lý dữ liệu, dữ liệu khách mời/ảnh/sổ mừng, lưu trữ/xuất/xoá |
| [security-testing-plan.md](04-security-privacy/security-testing-plan.md) | Kế hoạch kiểm thử bảo mật và tiêu chí chặn phát hành |

## 05 — Chất lượng & quy trình (`05-quality-process/`)

| Tài liệu | Nội dung |
|---|---|
| [conventions.md](05-quality-process/conventions.md) | Quy ước mã nguồn, đặt tên Việt → Anh, commit/PR, phiên bản |
| [git-and-review-rules.md](05-quality-process/git-and-review-rules.md) | Quy trình Git, PR, cổng merge, CI, cập nhật issue/Project |
| [test-plan.md](05-quality-process/test-plan.md) | Chiến lược kiểm thử theo giai đoạn và loại kiểm thử |
| [test-cases.md](05-quality-process/test-cases.md) | Test case nghiệp vụ: trùng lịch, đối soát, hoàn tiền, phân quyền, RSVP |
| [nonfunctional-requirements.md](05-quality-process/nonfunctional-requirements.md) | Yêu cầu phi chức năng đo được: hiệu năng, khả dụng, bảo mật, accessibility, chi phí |
| [coding-readiness-checklist.md](05-quality-process/coding-readiness-checklist.md) | Cổng sẵn sàng trước khi code và cổng chất lượng UI/backend/bảo mật |

## 06 — Vận hành & khách hàng (`06-operations-customers/`)

| Tài liệu | Nội dung |
|---|---|
| [deployment-and-operations.md](06-operations-customers/deployment-and-operations.md) | Triển khai, biến môi trường, rollback, sao lưu/khôi phục, runbook sự cố |
| [observability-and-slo.md](06-operations-customers/observability-and-slo.md) | Log/metric/tracing, cảnh báo, SLO, chi phí vận hành |
| [vendor-onboarding.md](06-operations-customers/vendor-onboarding.md) | Quy trình đưa nhà cung cấp lên nền tảng: xác minh, nhập dữ liệu, đào tạo, kích hoạt lịch |
| [support-and-training.md](06-operations-customers/support-and-training.md) | Hỗ trợ theo vai trò, FAQ, tiếp nhận lỗi/tranh chấp, SLA hỗ trợ |
| [data-migration-and-import.md](06-operations-customers/data-migration-and-import.md) | Mẫu Excel/CSV nhập khách, dịch vụ, nhân sự, tồn kho; chống trùng, đối chiếu |
| [analytics-events.md](06-operations-customers/analytics-events.md) | Danh mục sự kiện đo lường sản phẩm, nguyên tắc tối thiểu hoá dữ liệu |
| [risk-register.md](06-operations-customers/risk-register.md) | Sổ rủi ro, quyết định phạm vi, câu hỏi mở cần chủ dự án chốt |
| [app-release-rules.md](06-operations-customers/app-release-rules.md) | Phát hành web/PWA/mobile: phiên bản, ký số, cập nhật, phiên bản tối thiểu |

## Quyết định kiến trúc (`adr/`)

[adr/README.md](adr/README.md) là mục lục ADR-0001 đến ADR-0010: mỗi ADR ghi
bối cảnh, quyết định, hệ quả và trạng thái. Thay đổi một quyết định đã ghi
thì tạo ADR mới thay thế (supersede), không sửa ADR cũ.
