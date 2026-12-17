# Quy Ước Mã Nguồn Và Tài Liệu — Wedding Hub

> Áp dụng từ v1.0.0 cho backend Rust Axum, frontend Nuxt 4 + Nuxt UI v4,
> Tauri/mobile về sau và toàn bộ tài liệu. Liên quan:
> [git-and-review-rules.md](git-and-review-rules.md),
> [backend-rules.md](../03-backend-data/backend-rules.md),
> [frontend-requirements.md](../02-design-frontend/frontend-requirements.md),
> [glossary.md](../01-product/glossary.md).

## 1. Ngôn ngữ

- **Định danh code, tên bảng/cột, tên API, comment code: tiếng Anh chuyên
  nghiệp.** Ví dụ `wedding_project`, `resource_reservation`,
  `confirm_deposit`, `// Reject the hold when the buffer overlaps cleaning.`
- **Chuỗi hiển thị cho người dùng và tài liệu: tiếng Việt.** Nhãn giao diện,
  thông báo lỗi, email/thông báo, nội dung hướng dẫn viết tiếng Việt tự
  nhiên, có dấu đầy đủ.
- Không trộn: không đặt tên biến tiếng Việt không dấu (`ngay_cuoi`,
  `so_ban`), không để chuỗi giao diện tiếng Anh sót trong bản phát hành
  tiếng Việt (trừ thuật ngữ đã chốt ở mục 7 và bản song ngữ #107).
- Comment giải thích **vì sao** và bất biến nghiệp vụ, không dịch lại dòng
  code. Comment sai lệch với code là lỗi review.

## 2. Đặt tên

| Đối tượng | Quy ước | Ví dụ |
|---|---|---|
| Module Rust, file, thư mục | `snake_case` | `booking_engine`, `payment_reconciliation.rs` |
| Struct/enum/trait Rust | `PascalCase` | `ResourceReservation`, `BookingStatus` |
| Hàm/biến Rust | `snake_case` | `expire_stale_holds` |
| Hằng số | `SCREAMING_SNAKE_CASE` | `MAX_HOLD_MINUTES` |
| Component Vue | `PascalCase.vue` | `GuestTablePlanner.vue` |
| Composable | `useXxx.ts` | `useAvailabilityCalendar.ts` |
| Bảng/cột PostgreSQL | `snake_case`, bảng số ít hoặc theo [database-rules](../03-backend-data/database-rules.md) thống nhất một kiểu | `booking`, `organization_id`, `starts_at` |
| Endpoint API | danh từ số nhiều, `kebab-case` nếu nhiều từ | `POST /api/v1/wedding-projects/{id}/guest-households` |
| Quyền RBAC | `resource:action` | `gift_ledger:read`, `payment:reconcile` |
| Sự kiện analytics | `domain.object_action` | xem [analytics-events](../06-operations-customers/analytics-events.md) |
| Migration sqlx | `NNNN_mo_ta_tieng_anh.sql` tăng dần | `0007_add_resource_reservation.sql` |

Tên phải nói đúng miền cưới: phân biệt `deposit` (đặt cọc), `prepayment`
(thanh toán trước), `security_deposit` (ký quỹ tài sản), `hold` (giữ lịch
tạm), `guaranteed_tables` (bàn bảo đảm) với `expected_tables` (bàn dự kiến)
và `reserve_tables` (bàn dự phòng). Không dùng tên mơ hồ `payment1`,
`status2`, `data`, `info` cho thực thể nghiệp vụ.

## 3. Tiền, số lượng, thời gian

- **Tiền:** lưu số nguyên đồng (`amount_vnd: i64`), không dùng số thực cho
  tiền. Hiển thị `12.500.000 ₫` theo locale vi-VN. Phần trăm/tỷ lệ lưu điểm
  cơ bản (basis points) hoặc số thập phân chính xác phía máy chủ, làm tròn
  một lần ở bước chốt và ghi rõ quy tắc làm tròn trong báo giá/hợp đồng.
- Thuế/phí: trường riêng `vat_amount_vnd`, `service_fee_vnd`; giá hiển thị
  ghi rõ đã gồm hay chưa gồm VAT/phí phục vụ (#36, #40).
- **Thời gian:** lưu UTC (`timestamptz`), hiển thị `Asia/Ho_Chi_Minh` mặc
  định; sự kiện cưới giữ thêm ngày âm hiển thị và múi giờ địa điểm khi khác.
  Khoảng lịch dùng nửa mở `[starts_at, ends_at)` để hai ca sát nhau không
  bị coi trùng; buffer là trường riêng `buffer_before_minutes`,
  `buffer_after_minutes` (#55).
- Ngày không giờ (ngày cưới dự kiến, hạn chốt số bàn) dùng kiểu ngày riêng,
  không giả lập bằng nửa đêm UTC.
- Số điện thoại lưu dạng chuẩn hóa kèm mã quốc gia; mã đối soát thanh toán
  không dấu, không chứa thông tin cá nhân (#61).

## 4. Trạng thái và máy trạng thái

- Trạng thái nghiệp vụ là enum đóng, chuyển trạng thái qua hàm miền có kiểm
  tra điều kiện, không gán chuỗi tự do từ client.
- Booking tách trạng thái thương mại/lịch/thanh toán/sản xuất/quyết toán
  (#57); không nhồi mọi ý nghĩa vào một cột `status`.
- Mọi chuyển trạng thái quan trọng ghi audit + sự kiện miền
  (`booking.confirmed`, `hold.expired`) để thông báo/analytics dùng chung.

## 5. API và lỗi

- API version trong đường dẫn `/api/v1/...`; thay đổi phá vỡ tương thích
  tăng version hoặc qua [app-release-rules](../06-operations-customers/app-release-rules.md).
- Lỗi trả mã ổn định theo [api-error-codes.md](../03-backend-data/api-error-codes.md),
  thông điệp tiếng Việt cho người dùng, chi tiết kỹ thuật chỉ trong log có
  mã truy vết. Không trả stack trace/SQL cho client.
- Danh sách phân trang theo cursor hoặc trang + kích thước trang có trần;
  sắp xếp/lọc theo danh sách cột cho phép.
- Thao tác tiền/lịch/coupon nhận `Idempotency-Key` khi client có thể gửi lại.

## 6. Chuỗi hiển thị và i18n

- Chuỗi giao diện tập trung ở tệp locale, khóa tiếng Anh theo miền
  (`booking.hold.expired`), bản tiếng Việt là mặc định v1.0.0; tiếng Anh
  cho thiệp/website cưới trước (#107).
- Không nối chuỗi để tạo câu có số/tên; dùng mẫu có tham số để dịch đúng
  ngữ pháp và định dạng số/ngày theo locale.
- Thuật ngữ hiển thị thống nhất theo [glossary.md](../01-product/glossary.md):
  "nhà cung cấp", "giữ lịch tạm", "bàn bảo đảm", "sổ tiền mừng", "phiếu vận
  hành tiệc (BEO)".

## 7. Bảng thuật ngữ Việt → Anh (định danh)

| Tiếng Việt | Định danh tiếng Anh |
|---|---|
| Hồ sơ cưới | `wedding_project` |
| Lễ/sự kiện cưới | `wedding_event` |
| Hộ khách mời | `guest_household` |
| Sổ tiền mừng | `gift_ledger` |
| Sơ đồ bàn | `table_plan` |
| Kịch bản ngày cưới | `run_of_show` |
| Nhà cung cấp / tổ chức | `vendor` / `organization` |
| Chi nhánh | `branch` |
| Yêu cầu báo giá | `quote_request` (RFQ) |
| Báo giá / phiên bản báo giá | `quote` / `quote_version` |
| Giữ lịch tạm | `hold` |
| Đặt dịch vụ | `booking` |
| Tài nguyên (sảnh, váy, xe, người) | `resource` |
| Giữ tài nguyên | `resource_reservation` |
| Đặt cọc / thanh toán trước / ký quỹ | `deposit` / `prepayment` / `security_deposit` |
| Khoản phải thu / đối soát | `receivable` / `reconciliation` |
| Hoàn tiền / bảo lưu credit | `refund` / `credit_balance` |
| Hoa hồng / thu hồi hoa hồng | `commission` / `commission_clawback` |
| Chi trả | `payout` |
| Bàn dự kiến / bảo đảm / dự phòng | `expected_tables` / `guaranteed_tables` / `reserve_tables` |
| Phiếu vận hành tiệc | `banquet_event_order` (BEO) |
| Chọn ảnh / chỉnh sửa ảnh | `photo_selection` / `retouch` |
| Thử váy / sửa size / giặt ủi | `fitting` / `alteration` / `cleaning` |
| Đội bê tráp / vỏ tráp | `tray_team` / `tray_shell` |
| Tranh chấp | `dispute` |

## 8. Tham chiếu tính năng

- Issue, branch, commit, PR, test ghi số tính năng catalog khi liên quan:
  `55 · Chống trùng lịch nguyên tử...` cho issue; commit dạng
  `feat(booking): reject overlapping resource reservations (#55)`.
- Tính năng mới chưa có trong [feature-catalog.md](../01-product/feature-catalog.md)
  phải thêm số tiếp theo vào catalog trước, không tự chế số trong code.
- Tài liệu nhắc tính năng bằng `#số` kèm tên ngắn khi lần đầu xuất hiện
  trong mục, để người đọc không phải tra catalog liên tục.

## 9. Tài liệu

- Markdown tiếng Việt, tiêu đề rõ, bảng cho ma trận/quy tắc, liên kết nội bộ
  tương đối tới tài liệu đã hoạch định trong repo; không liên kết file ngoài
  repo nghiên cứu.
- Giả định chưa chốt ghi đúng cụm **"Quyết định mở — cần chủ dự án chốt"**
  kèm mặc định đề xuất, không viết như đã quyết.
- Số liệu thị trường/giá/cọc ví dụ phải ghi là ví dụ, không trình bày thành
  chuẩn chung. Nội dung pháp lý ghi rõ cần rà soát, không phải tư vấn luật.
- Cập nhật tài liệu trong cùng PR với thay đổi hành vi; tài liệu sai lệch
  code là lỗi chặn merge như test đỏ.

## 10. Công cụ ép tuân thủ

- Rust: `cargo fmt`, `cargo clippy` cảnh báo thành lỗi ở CI, test đơn vị/tích hợp.
- Frontend: ESLint + Prettier + typecheck Nuxt; kiểm tra khóa locale thiếu/thừa.
- CI kiểm tra liên kết nội bộ tài liệu, quét bí mật, quét chuỗi giao diện
  tiếng Anh sót ngoài danh sách cho phép. Chi tiết cổng ở
  [git-and-review-rules.md](git-and-review-rules.md) và
  [test-plan.md](test-plan.md).
