# Quy Tắc Backend — Wedding Hub

> Phiên bản 1.0.0 · Rust + Axum + Tokio + sqlx + PostgreSQL, modular monolith.
> Kiến trúc: [architecture](architecture.md); module: [module-detail](module-detail.md);
> CSDL: [database-rules](database-rules.md); nghiệp vụ:
> [platform-rules](platform-rules.md); lỗi: [api-error-codes](api-error-codes.md);
> quy ước chung: [conventions](../05-quality-process/conventions.md).

## 1. Nguyên tắc hệ thống

- Một backend API + worker job nền cùng codebase; cấu hình môi trường
  fail-fast, thiếu biến bắt buộc thì không khởi động (tính năng 1).
- PostgreSQL là nguồn sự thật cho lịch, tiền, trạng thái. Redis chỉ cache/
  hàng đợi/rate-limit/khóa phụ trợ; mất Redis không mất dữ liệu nghiệp vụ.
- Mọi quyết định tiền/lịch/quyền tính ở backend từ dữ liệu gốc; không tin số
  tiền, giảm giá, trạng thái hay phạm vi tenant do client gửi.
- Định danh và comment mã nguồn bằng tiếng Anh chuyên nghiệp; chuỗi hiển thị
  và thông điệp lỗi cho người dùng bằng tiếng Việt.

## 2. Kiến trúc module và lớp

- Module theo miền như [module-detail](module-detail.md); mỗi module sở hữu
  bảng của mình, giao tiếp qua service trait trong tiến trình hoặc sự kiện
  outbox. Cấm truy vấn trực tiếp bảng module khác, cấm vòng phụ thuộc.
- Trong module: `domain` (thực thể, máy trạng thái, tính toán thuần) →
  `application` (use case, transaction, kiểm quyền) → `infrastructure`
  (repository sqlx, client tích hợp) và `interface` (handler Axum). Domain
  không phụ thuộc Axum/sqlx.
- CRUD đơn giản được đi thẳng handler → repository có kiểm quyền; luồng
  tiền/lịch/hợp đồng/hoa hồng bắt buộc qua use case domain có kiểm thử.
- Handler chỉ: trích xuất tham số, kiểm tra định dạng
  ([validation-rules](../02-design-frontend/validation-rules.md)), gọi use
  case, ánh xạ kết quả/lỗi sang envelope. Không chứa quy tắc nghiệp vụ.

## 3. API và hợp đồng dữ liệu

- Tuân thủ [api-specification](api-specification.md): `/api/v1`, kebab-case,
  JSON camelCase, envelope `{data, meta, error}`, phân trang `page/perPage`
  mặc định 20, mã lỗi SCREAMING_SNAKE_CASE.
- DTO vào/ra tách khỏi thực thể miền và hàng CSDL; không trả trường nội bộ
  (hash mật khẩu/token, giá vốn, lương người khác, ghi chú nội bộ) qua DTO
  công khai. Kiểm tra DTO bằng validator có mã lỗi theo trường.
- Thay đổi phá vỡ hợp đồng API phải tăng phiên bản đường dẫn hoặc có kế hoạch
  chuyển đổi; thêm trường tùy chọn là tương thích ngược.

## 4. Xác thực, phân quyền, phạm vi

- JWT access ngắn hạn; refresh token xoay vòng, lưu hash, thu hồi theo thiết
  bị; phát hiện dùng lại refresh cũ thì thu hồi mọi phiên (5).
- Mọi use case nhận `ActorContext` và kiểm tra quyền `resource:action` +
  phạm vi dữ liệu (tổ chức/dự án cưới) chống IDOR (6). Repository bắt buộc
  điều kiện phạm vi; không có truy vấn nghiệp vụ "toàn cục" cho vai trò
  thường.
- Token khách mời/gallery/check-in: sinh ngẫu nhiên đủ dài, chỉ lưu hash, có
  hạn, thu hồi được, gắn đúng phạm vi một hộ/một gallery.
- Ma trận quyền: [rbac-permission-matrix](../04-security-privacy/rbac-permission-matrix.md);
  quy tắc bảo mật: [security-rules](../04-security-privacy/security-rules.md).

## 5. Transaction, đồng thời, idempotency

- Ghi nhiều bảng trong một use case = một transaction PostgreSQL. Ghi audit
  và outbox sự kiện trong cùng transaction với thay đổi nghiệp vụ.
- Tạo hold/xác nhận booking/đổi ngày: transaction + exclusion constraint cho
  tài nguyên độc quyền; khóa hàng + cộng sức chứa cho tài nguyên số lượng
  (xem [data-model](data-model.md) mục 5). Không dùng mẫu "đọc kiểm tra rồi
  ghi" ngoài transaction cho tài nguyên tranh chấp.
- Thao tác tiền/lịch/coupon/payout bắt buộc `Idempotency-Key`; lưu khóa +
  hash nội dung + kết quả trong thời hạn cấu hình; cùng khóa khác nội dung
  trả `IDEMPOTENCY_KEY_CONFLICT`.
- Webhook ngân hàng/tích hợp idempotent theo mã giao dịch nhà cung cấp;
  xử lý trùng trả kết quả cũ, không ghi bút toán lần hai.
- Cập nhật đối tượng tranh chấp (báo giá, số bàn, BEO, sơ đồ bàn) dùng khóa
  lạc quan theo `version`; lệch trả `VERSION_CONFLICT`.
- Thứ tự khóa hàng nhất quán (theo mã đối tượng tăng dần) để tránh deadlock;
  deadlock/timeout khóa thử lại giới hạn ở tầng use case, không thử lại vô hạn.

## 6. Lỗi và ghi log

- Lỗi miền là kiểu enum có mã ổn định trong [api-error-codes](api-error-codes.md);
  handler ánh xạ sang HTTP status + envelope. Không trả nguyên văn lỗi sqlx,
  tên bảng/constraint hay lỗi nhà cung cấp ngoài cho client.
- `unwrap`/`expect` chỉ ở khởi động cấu hình và kiểm thử; đường request dùng
  `Result` và toán tử `?` với ngữ cảnh lỗi. Panic trong handler là lỗi phải
  sửa, có middleware bắt và trả `INTERNAL_ERROR`.
- Log cấu trúc JSON: `requestId`, module, hành động, phạm vi (organization/
  project id), thời lượng, mã lỗi; không log mật khẩu, token, OTP, số tài
  khoản đầy đủ, nội dung sổ mừng hay dữ liệu khách hàng loạt.
- Metric: độ trễ API theo route, tỷ lệ lỗi, độ sâu hàng đợi job, hold hết
  hạn, giao dịch đối soát chưa khớp, xung đột lịch. Ngưỡng cảnh báo ở
  [observability-and-slo](../06-operations-customers/observability-and-slo.md).

## 7. Job nền, outbox, sự kiện

- Sự kiện miền ghi vào `outbox_events` cùng transaction; worker phát hành ít
  nhất một lần, bên nhận idempotent theo mã sự kiện.
- Job nền (thông báo, nhắc hạn, hết hạn hold, xử lý ảnh, xuất file, đối soát
  kỳ, payout, dọn hết hạn) phải idempotent, có khóa chống chạy trùng, thử
  lại backoff có giới hạn, hàng đợi chết để xử lý tay kèm cảnh báo.
- Scheduler một tiến trình điều phối có khóa phân tán; job theo hạn thật của
  dữ liệu (hold `expires_at`, khoản thu `due_at`, hạn chốt số bàn), không
  quét toàn bảng không chỉ mục.
- Gửi thông báo không chặn transaction nghiệp vụ; thất bại kênh gửi không
  đảo ngược booking/thanh toán đã ghi.

## 8. Tích hợp ngoài

- Mọi gọi hệ ngoài qua adapter trong module `integrations` với timeout, thử
  lại có giới hạn cho lỗi tạm thời, circuit breaker khi nhà cung cấp sập, và
  đường dự phòng thủ công theo [external-integrations](external-integrations.md).
- Webhook vào: kiểm chữ ký + thời gian phát hành chống phát lại trước khi xử
  lý; trả nhanh, xử lý nặng qua hàng đợi.
- Bí mật tích hợp đọc từ kho bí mật môi trường, không hard-code, không log,
  không trả qua API. Khóa API của nhà cung cấp chỉ lưu hash.

## 9. File và media

- Tải lên qua URL ký trực tiếp object storage; backend xác nhận loại file,
  kích thước, checksum trước khi gắn vào đối tượng nghiệp vụ; quét mã độc
  với tài liệu trước khi cho tải xuống.
- Tải xuống luôn kiểm quyền phạm vi rồi mới cấp URL ký có hạn ngắn; không
  dùng URL công khai vĩnh viễn cho gallery/hợp đồng/danh sách khách.
- Xử lý biến thể ảnh và xuất PDF/Excel chạy job nền; kết quả gắn hạn tải và
  ghi audit khi là dữ liệu nhạy cảm.

## 10. Hiệu năng và mở rộng

- Tránh N+1: truy vấn danh sách dùng join/`ANY` theo lô; phân trang máy chủ
  mặc định 20; lịch khả dụng chỉ tải khoảng ngày yêu cầu.
- Cache Redis cho taxonomy/hồ sơ công khai/tìm kiếm ngắn hạn với TTL và vô
  hiệu hóa theo sự kiện; không cache để quyết định đặt chỗ/thanh toán.
- Chỉ mục và kế hoạch truy vấn theo [database-rules](database-rules.md);
  truy vấn chậm phải có bằng chứng `EXPLAIN` trước khi tối ưu cảm tính.
- Giới hạn tần suất theo IP + tài khoản/token cho đăng nhập, OTP, RFQ, RSVP,
  coupon, webhook, API công khai.

## 11. Kiểm thử backend

- Kiểm thử đơn vị domain: máy trạng thái booking/thanh toán/sản xuất, tính
  giá/hoàn/hoa hồng/coupon, xung đột buffer/sức chứa, quy đổi âm lịch.
- Kiểm thử tích hợp với PostgreSQL thật: transaction đặt chỗ đồng thời,
  exclusion constraint, đối soát webhook trùng, cách ly tenant, idempotency.
- Kiểm thử hợp đồng API theo [api-specification](api-specification.md) và mã
  lỗi theo [api-error-codes](api-error-codes.md).
- Kế hoạch và ca kiểm thử: [test-plan](../05-quality-process/test-plan.md),
  [test-cases](../05-quality-process/test-cases.md); kiểm thử bảo mật:
  [security-testing-plan](../04-security-privacy/security-testing-plan.md).

## 12. Quy ước mã Rust

- `cargo fmt` + `clippy` sạch cảnh báo trong CI; đặt tên theo
  [conventions](../05-quality-process/conventions.md).
- Kiểu tiền là newtype số nguyên VND (không dùng `f64` cho tiền); tỷ lệ là
  basis point nguyên; thời gian dùng kiểu `timestamptz` nhất quán, hiển thị
  Asia/Saigon ở tầng trình bày.
- Truy vấn sqlx kiểm tra lúc biên dịch khi khả thi; SQL viết tường minh,
  tham số hóa toàn bộ, không nối chuỗi từ dữ liệu người dùng.
- Comment giải thích "vì sao" cho quy tắc miền (buffer, cọc, clawback), không
  diễn giải lại mã hiển nhiên.

## 13. Checklist duyệt backend

- [ ] Use case kiểm quyền + phạm vi, không tin phạm vi client gửi?
- [ ] Transaction bao đủ ghi nghiệp vụ + audit + outbox?
- [ ] Idempotency cho thao tác tiền/lịch/webhook?
- [ ] Mã lỗi đã đăng ký trong [api-error-codes](api-error-codes.md)?
- [ ] Kiểm thử đồng thời/cách ly tenant cho đường tranh chấp?
- [ ] Log/metric không lộ bí mật hay dữ liệu cá nhân?
- [ ] Tài liệu module/API/dữ liệu cập nhật cùng thay đổi?
