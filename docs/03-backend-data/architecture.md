# Kiến Trúc Hệ Thống — Wedding Hub

> Phiên bản 1.0.0 · Thiết kế đích, chưa triển khai. Nguyên tắc:
> [design-principles](../02-design-frontend/design-principles.md); module chi
> tiết: [module-detail](module-detail.md); dữ liệu: [data-model](data-model.md);
> API: [api-specification](api-specification.md); tính năng đánh số theo
> [feature-catalog](../01-product/feature-catalog.md). Quyết định kiến trúc
> ghi tại [adr/README](../adr/README.md).

## 1. Tổng quan

Wedding Hub là nền tảng đa tenant gồm: lập kế hoạch cưới nhiều lễ cho cặp đôi
(15–34), marketplace nhà cung cấp (35–52), lõi đặt dịch vụ/thương mại
(53–72), SaaS vận hành nhà cung cấp (73–94), quản trị nền tảng và tăng trưởng
(95–112). Kiến trúc chọn **modular monolith thực dụng**: một backend Rust
triển khai một khối, chia module theo miền nghiệp vụ với ranh giới rõ; một
frontend Nuxt phục vụ trang công khai SSR, dashboard và trang khách mời.

Lý do không tách microservice từ đầu: giao dịch cốt lõi (hold → cọc → xác
nhận booking → hoa hồng) cần tính nguyên tử xuyên nhiều bảng; đội ngũ và lưu
lượng ban đầu không biện minh cho chi phí vận hành phân tán. Ranh giới module
được giữ đủ sạch để tách sau này khi có bằng chứng, và việc tách phải có ADR.

## 2. Stack đã chốt

| Lớp | Công nghệ | Ghi chú |
|---|---|---|
| Backend | Rust, Axum, Tokio, sqlx | Một binary API + worker job nền (cùng codebase) |
| Cơ sở dữ liệu | PostgreSQL | Nguồn sự thật; exclusion constraint cho đặt chỗ tài nguyên |
| Cache/hàng đợi | Redis | Cache ngắn hạn, hàng đợi job, rate-limit, khóa phụ trợ |
| Frontend | Nuxt 4 + Nuxt UI v4 | Web responsive/PWA; SSR trang công khai SEO (12) |
| Di động | Tauri/mobile ở giai đoạn sau | Dùng chung API (101), không fork nghiệp vụ |
| Lưu trữ file | Object storage S3-compatible | Media, gallery, hợp đồng, file giao khách; URL ký có hạn (9) |
| Ngôn ngữ | Định danh/comment tiếng Anh; chuỗi hiển thị + tài liệu tiếng Việt | Phiên bản sản phẩm 1.0.0 |

## 3. Sơ đồ thành phần

```text
Trình duyệt / PWA / ứng dụng di động (sau)
        │  HTTPS
        ▼
Reverse proxy / CDN ── cache trang công khai SSR, ảnh biến thể
        │
        ├── Nuxt server (SSR trang công khai, thiệp/website cưới)
        │
        └── API Rust (Axum) ──────────────┐
              │  module theo miền          │
              ├── PostgreSQL (nguồn sự thật, transaction, exclusion constraint)
              ├── Redis (cache, hàng đợi job, rate-limit)
              ├── Object storage S3-compatible (media/gallery/tài liệu)
              └── Tích hợp ngoài: ngân hàng/VietQR, Zalo OA, email/SMS,
                  bản đồ, ký số, hóa đơn điện tử, AI
Worker job nền (cùng codebase Rust)
              └── tiêu thụ hàng đợi: thông báo, nhắc hạn, hết hạn hold,
                  đối soát, xuất file, xử lý ảnh, payout, dọn dữ liệu hết hạn
```

Chi tiết tích hợp và đường dự phòng thủ công:
[external-integrations](external-integrations.md). Triển khai và vận hành:
[deployment-and-operations](../06-operations-customers/deployment-and-operations.md);
quan trắc/SLO:
[observability-and-slo](../06-operations-customers/observability-and-slo.md).

## 4. Module trong monolith

Mỗi module sở hữu bảng dữ liệu của mình, phơi bày giao diện công khai trong
tiến trình (hàm/service trait) và phát sự kiện miền qua outbox. Module khác
không truy vấn trực tiếp bảng của module này. Danh sách module (chi tiết ở
[module-detail](module-detail.md)):

| Module | Trách nhiệm tóm tắt | Tính năng |
|---|---|---|
| `identity` | Tài khoản, phiên, xác thực, RBAC | 4–6 |
| `organization` | Tổ chức nhà cung cấp, chi nhánh, thành viên | 7, 93, 95 |
| `taxonomy` | Danh mục dịch vụ, địa bàn | 8 |
| `media` | Tải lên, biến thể ảnh, URL ký | 9 |
| `notification` | Email/trong ứng dụng, mẫu thông báo, nhắc hạn | 10, 28 |
| `audit` | Nhật ký hành động nhạy cảm | 11 |
| `wedding-planning` | Dự án cưới, lễ, checklist, ngân sách, moodboard, kịch bản | 15–18, 25–27, 31, 33, 34 |
| `guests` | Khách theo hộ, nhập liệu, thiệp/RSVP, sơ đồ bàn, sổ mừng, check-in, album khách | 19–24, 29, 30, 32 |
| `marketplace` | Hồ sơ/gói nhà cung cấp, tìm kiếm, RFQ, nhắn tin, đánh giá, coupon, yêu thích, freelancer, gợi ý, cẩm nang | 35–52 |
| `booking` | Lịch khả dụng, hold, chống trùng, booking, đổi/hủy, danh sách chờ, phát sinh | 53–57, 64, 65, 69, 70 |
| `contracts` | Báo giá phiên bản, hợp đồng điện tử, phụ lục, biên nhận/thanh lý | 58, 59, 72 |
| `payments` | Lịch thanh toán, VietQR, đối soát, hoàn tiền, hóa đơn, hoa hồng, payout, sổ cái | 60–63, 65–68 |
| `vendor-operations` | CRM, lịch vận hành, nhân sự/ca/lương, tồn kho, studio, nhà hàng/BEO, makeup/xe/tráp, báo cáo, mẫu, nhập liệu | 73–94 |
| `platform-admin` | Xác minh, kiểm duyệt, tranh chấp, thuê bao, quảng cáo, đối tác, rủi ro | 43, 51, 71, 95–98, 112 |
| `integrations` | Cổng ra hệ ngoài: ngân hàng, Zalo OA, email/SMS, bản đồ, ký số, hóa đơn, AI, lịch ngoài, API/webhook công khai | 61, 62, 66, 99–103 |

Cấu trúc thư mục mã nguồn dự kiến (monorepo): `backend/` (Rust workspace,
mỗi module một crate hoặc một thư mục module có ranh giới kiểm tra bằng quy
ước review), `frontend/` (Nuxt), `docs/` (tài liệu này), `scripts/`. Quy ước
đặt tên và review: [conventions](../05-quality-process/conventions.md),
[git-and-review-rules](../05-quality-process/git-and-review-rules.md).

## 5. Kiến trúc sạch thực dụng trong từng module

Ba lớp, phụ thuộc hướng vào trong:

1. **Domain**: thực thể, máy trạng thái, quy tắc tính toán thuần (giá, hoàn
   tiền, hoa hồng, xung đột lịch) — không phụ thuộc Axum/sqlx, kiểm thử đơn
   vị nhanh.
2. **Application**: use case điều phối transaction, kiểm quyền phạm vi, gọi
   repository qua trait, ghi outbox sự kiện.
3. **Infrastructure/Interface**: handler Axum (trích xuất, kiểm tra định dạng,
   ánh xạ lỗi), repository sqlx, client tích hợp ngoài.

Không áp dụng máy móc mọi pattern: CRUD đơn giản (taxonomy, moodboard) đi
thẳng handler → repository có kiểm quyền; luồng tiền/lịch/hợp đồng bắt buộc
qua use case domain. Quy tắc chi tiết: [backend-rules](backend-rules.md).

## 6. Luồng một request

1. Reverse proxy chuyển request; API gắn `requestId`, ghi log cấu trúc.
2. Middleware xác thực: kiểm JWT access token ngắn hạn (5) hoặc token khách
   mời/gallery theo phạm vi; nạp ngữ cảnh người dùng + vai trò + phạm vi
   (tổ chức/dự án cưới) — không tin `organizationId` client gửi nếu không
   khớp thành viên.
3. Middleware rate-limit (Redis) theo IP/tài khoản/token công khai; giới hạn
   chặt hơn cho đăng nhập, OTP, RFQ, RSVP, webhook.
4. Handler kiểm tra định dạng theo
   [validation-rules](../02-design-frontend/validation-rules.md), gọi use case.
5. Use case kiểm quyền `resource:action` + phạm vi dữ liệu chống IDOR (6),
   mở transaction khi ghi nhiều bảng, thực thi quy tắc miền, ghi audit (11)
   và outbox sự kiện trong cùng transaction.
6. Trả envelope `{data, meta, error}`; lỗi miền ánh xạ sang mã lỗi ổn định
   trong [api-error-codes](api-error-codes.md), không lộ chi tiết CSDL.
7. Worker xử lý sự kiện outbox: gửi thông báo, cập nhật chỉ mục tìm kiếm,
   hết hạn hold, đối soát, xuất file — idempotent và có thể chạy lại.

## 7. Đa tenant và phạm vi dữ liệu

- **Tenant nhà cung cấp**: `Organization` (studio/nhà hàng/planner/freelancer
  tổ chức một người) với nhiều `Branch`; mọi bảng nghiệp vụ nhà cung cấp mang
  `organization_id` (2, 7). Một người thuộc nhiều tổ chức qua `Membership`
  với vai trò riêng từng tổ chức.
- **Phạm vi cặp đôi**: `WeddingProject` không phải tenant nhà cung cấp; thành
  viên dự án (`COUPLE_OWNER`, `FAMILY_MEMBER` với quyền theo phần) truy cập
  theo `wedding_project_id` (15, 16).
- **Phạm vi nền tảng**: `PLATFORM_ADMIN/SUPPORT` truy cập xuyên tenant chỉ qua
  use case quản trị có audit; không có đường tắt truy vấn toàn cục cho vai
  trò thường.
- Cách ly thực thi ở tầng repository: mọi truy vấn nghiệp vụ bắt buộc điều
  kiện phạm vi; kiểm thử cách ly tenant là kiểm thử bắt buộc (xem
  [test-plan](../05-quality-process/test-plan.md) và
  [security-rules](../04-security-privacy/security-rules.md)).

## 8. Job nền, Redis và tính nhất quán

| Cơ chế | Dùng cho | Nguyên tắc |
|---|---|---|
| Hàng đợi job (Redis) | Thông báo, nhắc hạn, xử lý ảnh, xuất PDF/Excel, đồng bộ lịch ngoài | Job idempotent, có khóa chống chạy trùng, thử lại có backoff, hàng đợi chết để xử lý tay |
| Outbox (PostgreSQL) | Sự kiện miền: booking xác nhận, thanh toán khớp, hold hết hạn | Ghi cùng transaction nghiệp vụ; worker phát hành ít nhất một lần, bên nhận chống trùng |
| Lịch trình (scheduler) | Hết hạn hold, nhắc cọc/chốt số bàn/chọn ảnh, đối soát kỳ, payout, dọn token/file hết hạn | Một tiến trình điều phối, khóa phân tán tránh chạy đôi |
| Cache (Redis) | Taxonomy, hồ sơ/gói công khai, kết quả tìm kiếm ngắn hạn, cấu hình | TTL ngắn, vô hiệu hóa theo sự kiện; không cache số dư/lịch khả dụng để quyết định đặt chỗ |
| Rate-limit (Redis) | Đăng nhập, OTP, RFQ, RSVP, coupon, webhook, API công khai | Giới hạn theo IP + tài khoản/token; trả `RATE_LIMITED` kèm thời gian thử lại |
| Khóa phụ trợ (Redis) | Giảm tranh chấp khi tạo hold/đối soát | Chỉ tối ưu; đúng đắn cuối cùng dựa transaction + ràng buộc PostgreSQL |

Nguồn sự thật cho lịch, tiền và trạng thái luôn là PostgreSQL. Redis mất dữ
liệu không được làm mất booking/thanh toán; cache lạnh tự nạp lại.

## 9. Lưu trữ file và media

- Tải lên trực tiếp có ký (presigned) vào object storage; máy chủ kiểm loại
  file/kích thước/checksum, quét mã độc với tài liệu, tạo biến thể
  thumbnail/preview cho ảnh (9).
- Phân vùng khóa theo phạm vi (`organizations/{id}/…`,
  `wedding-projects/{id}/…`, `platform/…`); truy cập qua URL ký có hạn sau
  kiểm quyền; gallery khách và file giao hàng có hạn tải riêng (83, 84).
- File gốc studio (RAW/ảnh gốc) tách bucket/lớp lưu trữ lạnh theo chính sách
  lưu giữ; vòng đời xóa theo
  [privacy-and-compliance](../04-security-privacy/privacy-and-compliance.md).
- Sao lưu CSDL và object storage theo
  [deployment-and-operations](../06-operations-customers/deployment-and-operations.md);
  khôi phục phải diễn tập, không chỉ sao lưu.

## 10. Tìm kiếm marketplace

Giai đoạn đầu tìm kiếm/lọc (37) chạy trên PostgreSQL với chỉ mục phù hợp
(danh mục, địa bàn, khoảng giá, đánh giá, lịch khả dụng suy ra từ đặt chỗ).
Chỉ đưa máy tìm kiếm chuyên dụng khi đo được nhu cầu; quyết định ghi ADR.
Xếp hạng minh bạch: quảng cáo gắn nhãn tách khỏi điểm chất lượng (96), gợi ý
giải thích được lý do (49).

## 11. Triển khai (tóm tắt topology)

- Môi trường: local/dev, staging (dữ liệu mẫu 14), production. Cấu hình qua
  biến môi trường, fail-fast khi thiếu biến bắt buộc (1); bí mật ở kho bí mật
  của môi trường, không trong repo.
- Production tối thiểu: reverse proxy/CDN, Nuxt server, API Rust (nhiều bản
  sao sau cân bằng tải khi cần), worker job nền, PostgreSQL có sao lưu/PITR,
  Redis, object storage. API và worker cùng image, khác lệnh chạy.
- Migration sqlx chạy một lần có kiểm soát khi triển khai; migration đã merge
  đóng băng (xem [database-rules](database-rules.md)).
- Healthcheck, log cấu trúc, metric, cảnh báo (13); chi tiết vận hành, sao
  lưu, khôi phục, phát hành ứng dụng ở
  [deployment-and-operations](../06-operations-customers/deployment-and-operations.md),
  [observability-and-slo](../06-operations-customers/observability-and-slo.md),
  [app-release-rules](../06-operations-customers/app-release-rules.md).

## 12. Mở rộng và giới hạn đã biết

- Điểm nóng mùa cưới: tạo hold/booking ngày đẹp, RSVP hàng loạt, gallery chọn
  ảnh. Giảm tải bằng cache trang công khai, phân trang máy chủ, tải lười ảnh,
  hàng đợi cho thông báo/xuất file; đúng đắn tranh chấp dựa ràng buộc CSDL.
- Chưa tách dịch vụ, chưa đa vùng; khi cần, ứng viên tách đầu tiên là xử lý
  media/gallery và thông báo, theo ADR.
- Yêu cầu phi chức năng và ngưỡng hiệu năng:
  [nonfunctional-requirements](../05-quality-process/nonfunctional-requirements.md);
  rủi ro kiến trúc:
  [risk-register](../06-operations-customers/risk-register.md).
