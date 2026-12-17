# Changelog

Mọi thay đổi đáng chú ý của Wedding Hub được ghi tại đây.

Định dạng theo [Keep a Changelog](https://keepachangelog.com/vi/1.1.0/) và
dự án tuân theo [Semantic Versioning](https://semver.org/lang/vi/). Phiên
bản bắt đầu từ **1.0.0**; giai đoạn tài liệu khởi tạo chưa có mã nguồn ứng
dụng nên các mục dưới đây ghi thay đổi tài liệu và quyết định sản phẩm.

## [Unreleased]

### Added

- (Chưa có mục nào. Ghi thay đổi tài liệu/quyết định mới tại đây trước khi
  phát hành phiên bản tiếp theo.)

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
