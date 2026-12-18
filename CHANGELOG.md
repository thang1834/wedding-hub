# Changelog

Mọi thay đổi đáng chú ý của Wedding Hub được ghi tại đây.

Định dạng theo [Keep a Changelog](https://keepachangelog.com/vi/1.1.0/) và
dự án tuân theo [Semantic Versioning](https://semver.org/lang/vi/). Phiên
bản bắt đầu từ **1.0.0** (khởi tạo tài liệu); từ GĐ0 các mục ghi cả thay
đổi mã nguồn, tài liệu và quyết định sản phẩm.

## [Unreleased]

### Added

- GĐ0 nền tảng (tính năng 1–14) bắt đầu có mã nguồn, chưa phát hành và chưa
  triển khai production:
  - Backend Rust Axum modular monolith (#1), cấu hình môi trường fail-fast
    (`JWT_SECRET` bắt buộc, tối thiểu 32 ký tự); PostgreSQL + migration sqlx
    và cách ly đa tenant theo `organization_id` (#2), với store trong bộ nhớ
    làm fallback chỉ cho dev/test khi chưa có `DATABASE_URL`.
  - Redis cho cache, hàng đợi job nền và giới hạn tần suất (#3), có fallback
    trong bộ nhớ khi chưa cấu hình `REDIS_URL` ở dev/test.
  - Tài khoản, đăng ký/đăng nhập, xác thực và đặt lại mật khẩu (#4); phiên
    JWT với refresh rotation và thu hồi theo thiết bị (#5); RBAC theo vai
    trò và phạm vi dữ liệu (#6).
  - Tổ chức nhà cung cấp, chi nhánh và thành viên thuộc nhiều tổ chức (#7);
    danh mục taxonomy dịch vụ cưới và địa bàn tỉnh/thành, quận/huyện (#8).
  - Tải lên và quản lý media qua object storage S3-compatible (#9), fallback
    thư mục local khi dev; thông báo email và trong ứng dụng (#10); audit
    log cho hành động quản trị và thay đổi nhạy cảm (#11).
  - Khung frontend Nuxt 4 với design system và trang công khai SSR (#12);
    healthcheck, logging cấu trúc và CI kiểm tra tài liệu, backend
    (fmt/clippy/test trên PostgreSQL thật trong CI) và frontend
    (typecheck/build) (#13); dữ liệu mẫu demo và seed danh mục/địa bàn
    (#14, chỉ bật ở dev/demo qua `SEED_DEMO_DATA`).
- `backend/README.md` và `apps/web/README.md` hướng dẫn chạy/kiểm thử từng
  phần; `.env.example` bổ sung `MEDIA_LOCAL_DIR`, `MEDIA_MAX_UPLOAD_BYTES`,
  `RATE_LIMIT_AUTH_PER_MINUTE` và ghi rõ biến nào tùy chọn khi dev, bắt buộc
  ở production.

### Notes

- Các mặc định giả định trong GĐ0 (thời hạn token, giới hạn tần suất xác
  thực, giới hạn dung lượng tải lên, fallback trong bộ nhớ/local khi dev)
  chỉ để chạy nền tảng; quyết định mở về địa bàn mở đầu, mô hình kiếm tiền,
  giá thuê bao/hoa hồng và chính sách tiền vẫn **chưa chốt — cần chủ dự án
  quyết**, không suy ra từ mặc định trong code.

## [1.0.0] - 2026-12-17

Khởi tạo tài liệu dự án Wedding Hub — nền tảng cưới hỏi toàn diện đa tenant
cho thị trường Việt Nam. Chưa có mã nguồn ứng dụng; toàn bộ nội dung là thiết
kế đích.

### Added

- Catalog cố định 112 tính năng chia 6 giai đoạn (GĐ0 nền tảng 1–14, GĐ1 cặp
  đôi + thiệp/RSVP 15–34, GĐ2 marketplace 35–52, GĐ3 đặt lịch/hợp
  đồng/thanh toán 53–72, GĐ4 vận hành nhà cung cấp 73–94, GĐ5 tăng trưởng
  95–112) tại `docs/01-product/feature-catalog.md`.
- Bộ tài liệu sản phẩm `docs/01-product/`: BRD, SRS (requirements), glossary,
  user flows, user stories/use cases, tiêu chí nghiệm thu MVP, chính sách
  đặt lịch/huỷ/hoàn tiền, giá và gói dịch vụ, phân tích đối thủ, tham chiếu
  nghiên cứu.
- Bộ tài liệu thiết kế/frontend `docs/02-design-frontend/`: nguyên tắc thiết
  kế, yêu cầu frontend, quy tắc UI, quy tắc validation; `DESIGN.md` ở gốc
  repo tóm tắt định hướng thiết kế.
- Bộ tài liệu backend/dữ liệu `docs/03-backend-data/`: kiến trúc modular
  monolith Rust Axum + PostgreSQL, chi tiết module, mô hình dữ liệu, đặc tả
  API `/api/v1`, mã lỗi, quy tắc backend/database/nền tảng, tích hợp ngoài.
- Bộ tài liệu bảo mật/quyền riêng tư `docs/04-security-privacy/`: quy tắc bảo
  mật, ma trận RBAC 10 vai trò, quyền riêng tư và tuân thủ, kế hoạch kiểm
  thử bảo mật.
- Bộ tài liệu chất lượng/quy trình `docs/05-quality-process/`: quy ước mã
  nguồn, quy tắc Git/review, kế hoạch và test case kiểm thử, yêu cầu phi
  chức năng, checklist sẵn sàng code.
- Bộ tài liệu vận hành/khách hàng `docs/06-operations-customers/`: triển
  khai/vận hành, quan sát/SLO, onboarding nhà cung cấp, hỗ trợ/đào tạo, nhập
  dữ liệu, sự kiện phân tích, sổ rủi ro, quy tắc phát hành app.
- ADR-0001 đến ADR-0010 tại `docs/adr/` ghi các quyết định kiến trúc nền:
  stack Rust/Nuxt, đa tenant, chống trùng lịch, thanh toán VietQR, hợp đồng
  điện tử và các quyết định sản phẩm liên quan.
- `README.md` tổng quan sản phẩm, `.env.example` mẫu biến môi trường (chỉ
  placeholder, không chứa secret) và `.gitignore` cho Rust/Nuxt/media.

### Notes

- Các mặc định về giá thuê bao, tỷ lệ hoa hồng/cọc, thời hạn giữ lịch, bậc
  hoàn tiền và mô hình giữ tiền trong tài liệu đều là **quyết định mở — cần
  chủ dự án chốt**, kèm đề xuất mặc định để thảo luận, chưa phải cam kết.
- Nội dung nghiên cứu đối thủ và repository GitHub chỉ dùng để học pattern
  theo hướng clean-room; không sao chép code, asset hay văn bản marketing.
