# ADR-0001: Backend Rust (Axum) và Frontend Nuxt 4

- Trạng thái: Accepted
- Ngày: 2026-12-17

## Bối cảnh (Context)

Wedding Hub là nền tảng cưới hỏi đa tenant hai phía (cặp đôi + nhà cung cấp),
lõi là giao dịch đặt lịch/thanh toán cần đúng đắn cao: chống trùng lịch nguyên
tử, đối soát tiền, phân quyền chặt. Lưu lượng ban đầu vừa phải nhưng đỉnh theo
mùa cưới/ngày đẹp. Cần SSR cho trang nhà cung cấp/danh mục để SEO (ADR-0010),
PWA cho cặp đôi/khách mời (ADR-0009), và một API dùng chung cho web, sau này là
desktop/mobile. Đội phát triển đã có kinh nghiệm Rust Axum + Nuxt từ dự án
trước; tái dùng kỹ năng và quy ước giảm rủi ro hơn chọn stack lạ.

## Quyết định (Decision)

- Backend: Rust + Axum + Tokio + sqlx + PostgreSQL, một API duy nhất dạng
  modular monolith (ADR-0003). Redis cho cache, hàng đợi job nền và rate-limit.
  Object storage S3-compatible cho media (ADR-0006).
- Frontend: Nuxt 4 + Nuxt UI v4, web-first PWA, SSR cho trang công khai.
  Desktop/mobile (Tauri) làm sau trên cùng API (ADR-0009).
- Định danh, tên bảng/cột, comment trong code: tiếng Anh chuyên nghiệp. Chuỗi
  giao diện và tài liệu: tiếng Việt. Phiên bản khởi đầu: 1.0.0.
- Cấu hình qua biến môi trường, fail-fast: thiếu biến bắt buộc thì không khởi
  động (tính năng 1 trong feature catalog).

## Hệ quả (Consequences)

- Kiểu dữ liệu chặt và kiểm tra lúc biên dịch giảm lỗi tiền/lịch; sqlx kiểm tra
  truy vấn lúc build cần database hoặc cache truy vấn trong CI.
- Tuyển dụng Rust khó hơn Node/PHP; bù bằng tài liệu, quy ước module rõ và giữ
  domain core nhỏ, dễ đọc.
- Một API duy nhất đơn giản hóa phân quyền/audit; đổi lại mọi client phụ thuộc
  hợp đồng API, phải version hóa khi phá vỡ tương thích.
- Nuxt SSR + PWA cùng codebase: phải tách rõ trang công khai (cache được) khỏi
  trang đăng nhập (không cache dữ liệu riêng tư).

## Phương án đã cân nhắc (Alternatives)

- Node.js/NestJS hoặc Medusa/Mercur: hệ sinh thái marketplace sẵn nhưng domain
  hàng vật lý lệch booking dịch vụ, và đội chưa có kinh nghiệm vận hành tương
  đương; license Enterprise cho RBAC/audit cũng là ràng buộc.
- Laravel/PHP: phát triển nhanh, nhiều SaaS booking tham khảo dùng PHP, nhưng
  các repo đó là GPL và hiệu năng/đúng đắn giao dịch cần kỷ luật cao.
- Go: nhẹ, dễ tuyển hơn Rust, nhưng đội không có sẵn kinh nghiệm/pattern; đổi
  stack chỉ vì tuyển dụng là quyết định mở — cần chủ dự án chốt nếu đội thay đổi.
