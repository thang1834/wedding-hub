# Quyết Định Kiến Trúc (ADR) Wedding Hub

Mỗi ADR ghi một quyết định kiến trúc theo định dạng Nygard: Bối cảnh
(Context), Quyết định (Decision), Hệ quả (Consequences), Phương án đã cân nhắc
(Alternatives). ADR đã Accepted không sửa nội dung quyết định; muốn đổi thì viết
ADR mới thay thế (Superseded) và cập nhật trạng thái ở đây. Tính năng liên quan:
[feature-catalog.md](../01-product/feature-catalog.md).

| ADR | Tiêu đề | Trạng thái | Ngày |
|---|---|---|---|
| [0001](0001-rust-backend-nuxt-frontend.md) | Backend Rust (Axum) và frontend Nuxt 4 | Accepted | 2026-12-17 |
| [0002](0002-multi-tenant-model.md) | Mô hình đa tenant theo organization_id, hồ sơ cưới tách khỏi tenant nhà cung cấp | Accepted | 2026-12-17 |
| [0003](0003-modular-monolith-clean-architecture.md) | Modular monolith, clean architecture thực dụng | Accepted | 2026-12-17 |
| [0004](0004-booking-resource-hold-model.md) | Đặt lịch theo tài nguyên, hold có thời hạn, chống trùng bằng exclusion constraint | Accepted | 2026-12-17 |
| [0005](0005-payment-vietqr-reconciliation-ledger.md) | Thanh toán VietQR, đối soát tự động và sổ cái (ledger) | Accepted, trừ quyết định mở về bên giữ tiền | 2026-12-17 |
| [0006](0006-media-gallery-object-storage.md) | Media/gallery trên object storage S3-compatible, signed URL, lưu trữ có hạn | Accepted | 2026-12-17 |
| [0007](0007-rbac-roles-permissions.md) | RBAC theo vai trò và phạm vi dữ liệu | Accepted | 2026-12-17 |
| [0008](0008-marketplace-commission-coupon.md) | Hoa hồng marketplace và coupon: ghi nhận, clawback, bên chịu chi phí | Accepted, trừ tỷ lệ cụ thể là quyết định mở | 2026-12-17 |
| [0009](0009-web-first-pwa-mobile-later.md) | Web-first PWA, ứng dụng di động sau | Accepted | 2026-12-17 |
| [0010](0010-search-seo-vendor-pages.md) | Tìm kiếm và SEO trang nhà cung cấp; công cụ tìm kiếm chuyên dụng hoãn quyết định | Accepted, chọn search engine hoãn | 2026-12-17 |

Quy ước chung của mọi ADR: định danh và comment trong code bằng tiếng Anh
chuyên nghiệp; giao diện và tài liệu tiếng Việt; phiên bản khởi đầu 1.0.0;
mọi mặc định chưa chốt ghi rõ "Quyết định mở — cần chủ dự án chốt".
