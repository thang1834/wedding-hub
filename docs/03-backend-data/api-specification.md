# Đặc Tả API — Wedding Hub

> Phiên bản 1.0.0 · Thiết kế đích. Mô hình dữ liệu: [data-model](data-model.md);
> mã lỗi: [api-error-codes](api-error-codes.md); kiểm tra dữ liệu:
> [validation-rules](../02-design-frontend/validation-rules.md); quy tắc
> nghiệp vụ: [platform-rules](platform-rules.md); tính năng đánh số theo
> [feature-catalog](../01-product/feature-catalog.md).

## 1. Quy ước API

- **Đường dẫn**: tiền tố `/api/v1`, đoạn đường kebab-case số nhiều
  (`/api/v1/wedding-projects`, `/api/v1/quote-requests`). Tham số đường dẫn
  là UUID trừ slug công khai (storefront, thiệp, cẩm nang).
- **JSON**: trường camelCase (`organizationId`, `totalVnd`, `startsAt`); tiền
  là số nguyên VND; thời điểm ISO 8601 UTC; ngày thuần `YYYY-MM-DD` kèm
  trường âm lịch khi liên quan lễ (`eventDate`, `eventDateLunar`).
- **Envelope**: mọi phản hồi dạng `{ "data": …, "meta": …, "error": … }`.
  Thành công: `error: null`. Lỗi: `data: null`,
  `error: { "code": "RESOURCE_CONFLICT", "message": "…", "details": […] }`
  với `code` SCREAMING_SNAKE_CASE trong [api-error-codes](api-error-codes.md).
- **Phân trang**: `page` (từ 1) và `perPage` (mặc định **20**, tối đa 100);
  `meta` chứa `page`, `perPage`, `totalItems`, `totalPages`. Sắp xếp
  `sort=field:asc|desc` theo danh sách trường cho phép từng endpoint.
- **Xác thực**: `Authorization: Bearer <access-token>` (JWT ngắn hạn, refresh
  rotation qua cookie httpOnly hoặc token xoay vòng cho mobile). Endpoint
  khách mời/gallery dùng token phạm vi trong đường dẫn hoặc header
  `X-Scoped-Token`, không dùng tài khoản. Webhook ngân hàng/tích hợp kiểm chữ
  ký riêng, không dùng JWT người dùng.
- **Phạm vi tenant**: ngữ cảnh tổ chức/dự án suy ra từ thành viên của người
  dùng; client gửi `organizationId`/`weddingProjectId` trong đường dẫn hoặc
  thân yêu cầu nhưng máy chủ luôn kiểm tra thành viên và quyền
  `resource:action` (chống IDOR). Vai trò trong bảng dưới là vai trò tối
  thiểu; chi tiết ở
  [rbac-permission-matrix](../04-security-privacy/rbac-permission-matrix.md).
- **Idempotency**: POST tạo booking/hold/thanh toán/hoàn tiền/dùng coupon/
  payout bắt buộc header `Idempotency-Key`; gửi lại cùng khóa trả kết quả cũ.
- **Đồng thời**: cập nhật đối tượng tranh chấp (báo giá, số bàn, sơ đồ bàn,
  BEO) dùng `version` trong thân yêu cầu hoặc header `If-Match`; lệch phiên
  bản trả `VERSION_CONFLICT`.
- **Rate-limit**: theo IP + tài khoản/token; chặt hơn cho đăng nhập, OTP,
  RFQ, RSVP, coupon, webhook, API công khai. Vượt giới hạn trả `429
  RATE_LIMITED` kèm `Retry-After`.
- **Vai trò viết tắt**: `PA` = PLATFORM_ADMIN, `PS` = PLATFORM_SUPPORT,
  `VO` = VENDOR_OWNER, `VM` = VENDOR_MANAGER, `VS` = VENDOR_STAFF,
  `FR` = FREELANCER, `CO` = COUPLE_OWNER, `FM` = FAMILY_MEMBER (theo quyền
  phần), `GUEST` = token khách mời/gallery, `PARTNER`, `PUBLIC` = không cần
  đăng nhập, `AUTH` = mọi tài khoản đã đăng nhập.

## 2. Danh mục endpoint

### 2.1. Xác thực và tài khoản (4–6)

| Method | Path | Role | Description |
|---|---|---|---|
| POST | `/api/v1/auth/register` | PUBLIC | Đăng ký tài khoản bằng email/SĐT |
| POST | `/api/v1/auth/login` | PUBLIC | Đăng nhập, cấp access + refresh token |
| POST | `/api/v1/auth/refresh` | AUTH | Xoay vòng refresh token |
| POST | `/api/v1/auth/logout` | AUTH | Đăng xuất thiết bị hiện tại |
| POST | `/api/v1/auth/logout-all` | AUTH | Thu hồi mọi phiên/thiết bị |
| POST | `/api/v1/auth/verify-email` | PUBLIC | Xác thực email bằng mã/liên kết |
| POST | `/api/v1/auth/verify-phone` | AUTH | Xác thực SĐT bằng OTP |
| POST | `/api/v1/auth/forgot-password` | PUBLIC | Yêu cầu đặt lại mật khẩu |
| POST | `/api/v1/auth/reset-password` | PUBLIC | Đặt lại mật khẩu bằng mã |
| GET | `/api/v1/me` | AUTH | Hồ sơ và vai trò/ngữ cảnh của tôi |
| PATCH | `/api/v1/me` | AUTH | Cập nhật hồ sơ cá nhân |
| GET | `/api/v1/me/sessions` | AUTH | Danh sách thiết bị/phiên đăng nhập |
| DELETE | `/api/v1/me/sessions/{sessionId}` | AUTH | Thu hồi một phiên từ xa |
| GET | `/api/v1/me/notifications` | AUTH | Thông báo trong ứng dụng (10) |
| PATCH | `/api/v1/me/notification-preferences` | AUTH | Tùy chọn kênh nhận thông báo/đồng ý |

### 2.2. Tổ chức, chi nhánh, thành viên, taxonomy, media (7–9)

| Method | Path | Role | Description |
|---|---|---|---|
| POST | `/api/v1/organizations` | AUTH | Tạo tổ chức nhà cung cấp |
| GET | `/api/v1/organizations/{organizationId}` | VO/VM/VS/FR | Chi tiết tổ chức của thành viên |
| PATCH | `/api/v1/organizations/{organizationId}` | VO | Cập nhật tổ chức |
| GET | `/api/v1/organizations/{organizationId}/branches` | VO/VM/VS | Danh sách chi nhánh |
| POST | `/api/v1/organizations/{organizationId}/branches` | VO | Tạo chi nhánh/thương hiệu |
| PATCH | `/api/v1/organizations/{organizationId}/branches/{branchId}` | VO | Cập nhật chi nhánh |
| GET | `/api/v1/organizations/{organizationId}/members` | VO/VM | Danh sách thành viên và vai trò |
| POST | `/api/v1/organizations/{organizationId}/members/invite` | VO/VM | Mời thành viên vào tổ chức |
| PATCH | `/api/v1/organizations/{organizationId}/members/{membershipId}` | VO | Đổi vai trò/trạng thái thành viên |
| DELETE | `/api/v1/organizations/{organizationId}/members/{membershipId}` | VO | Gỡ thành viên, thu hồi quyền |
| GET | `/api/v1/service-categories` | PUBLIC | Danh mục dịch vụ cưới |
| GET | `/api/v1/provinces` | PUBLIC | Tỉnh/thành |
| GET | `/api/v1/provinces/{provinceId}/districts` | PUBLIC | Quận/huyện theo tỉnh/thành |
| POST | `/api/v1/media/presign-upload` | AUTH | Cấp URL tải lên có ký theo phạm vi |
| POST | `/api/v1/media/{fileAssetId}/confirm-upload` | AUTH | Xác nhận tải lên, kiểm checksum/loại file |
| GET | `/api/v1/media/{fileAssetId}/download-url` | AUTH/GUEST | Cấp URL tải xuống có hạn sau kiểm quyền |

### 2.3. Kế hoạch cặp đôi (15–18, 25–27, 31, 33, 34)

| Method | Path | Role | Description |
|---|---|---|---|
| POST | `/api/v1/wedding-projects` | AUTH | Tạo dự án cưới |
| GET | `/api/v1/wedding-projects` | CO/FM | Dự án cưới tôi tham gia |
| GET | `/api/v1/wedding-projects/{projectId}` | CO/FM | Chi tiết dự án cưới |
| PATCH | `/api/v1/wedding-projects/{projectId}` | CO | Cập nhật ngày cưới/ngân sách/phong cách |
| GET | `/api/v1/wedding-projects/{projectId}/overview` | CO/FM | Tổng quan tiến độ, việc sắp hạn (34) |
| POST | `/api/v1/wedding-projects/{projectId}/members/invite` | CO | Mời bạn đời/gia đình (16) |
| PATCH | `/api/v1/wedding-projects/{projectId}/members/{memberId}` | CO | Cấp quyền theo phần cho thành viên |
| GET | `/api/v1/wedding-projects/{projectId}/events` | CO/FM | Danh sách lễ nhiều sự kiện (15) |
| POST | `/api/v1/wedding-projects/{projectId}/events` | CO | Tạo lễ (dạm ngõ/ăn hỏi/gia tiên/…) |
| PATCH | `/api/v1/wedding-projects/{projectId}/events/{eventId}` | CO | Cập nhật lễ, đổi ngày tự dời checklist |
| DELETE | `/api/v1/wedding-projects/{projectId}/events/{eventId}` | CO | Xóa mềm lễ chưa có booking/khách |
| GET | `/api/v1/wedding-projects/{projectId}/checklist` | CO/FM | Checklist theo lễ/người phụ trách |
| POST | `/api/v1/wedding-projects/{projectId}/checklist/apply-template` | CO | Áp mẫu checklist vùng/miền/tôn giáo (17) |
| POST | `/api/v1/wedding-projects/{projectId}/checklist/items` | CO/FM | Thêm việc thủ công |
| PATCH | `/api/v1/wedding-projects/{projectId}/checklist/items/{itemId}` | CO/FM | Cập nhật trạng thái/hạn/người phụ trách |
| GET | `/api/v1/wedding-projects/{projectId}/budget` | CO | Ngân sách hai nhà và tổng hợp (18) |
| POST | `/api/v1/wedding-projects/{projectId}/budget/categories` | CO | Thêm hạng mục ngân sách/bên chi trả |
| PATCH | `/api/v1/wedding-projects/{projectId}/budget/categories/{categoryId}` | CO | Cập nhật dự toán hạng mục |
| GET | `/api/v1/wedding-projects/{projectId}/events/{eventId}/run-of-show` | CO/FM | Kịch bản ngày cưới theo phút (25) |
| PUT | `/api/v1/wedding-projects/{projectId}/events/{eventId}/run-of-show` | CO | Lưu toàn bộ cue kịch bản |
| GET | `/api/v1/wedding-projects/{projectId}/documents` | CO | Giấy tờ và kho tài liệu cưới (26) |
| POST | `/api/v1/wedding-projects/{projectId}/documents` | CO | Gắn tài liệu đã tải lên vào kho |
| GET | `/api/v1/wedding-projects/{projectId}/moodboard` | CO/FM | Moodboard và ghi chú quyết định (27) |
| POST | `/api/v1/wedding-projects/{projectId}/moodboard/items` | CO/FM | Thêm ảnh/tone màu/ghi chú |
| GET | `/api/v1/calendar/lunar` | PUBLIC | Quy đổi ngày dương–âm, thông tin tham khảo (31) |
| GET | `/api/v1/wedding-projects/{projectId}/exports/{kind}` | CO | Xuất PDF/Excel kế hoạch/khách/bàn (32) |

### 2.4. Khách mời, thiệp, RSVP, bàn tiệc, sổ mừng (19–24, 29, 30)

| Method | Path | Role | Description |
|---|---|---|---|
| GET | `/api/v1/wedding-projects/{projectId}/guest-households` | CO/FM | Danh sách khách theo hộ, lọc phía/lễ/RSVP |
| POST | `/api/v1/wedding-projects/{projectId}/guest-households` | CO/FM | Thêm hộ khách |
| PATCH | `/api/v1/wedding-projects/{projectId}/guest-households/{householdId}` | CO/FM | Cập nhật hộ, lễ được mời, ăn chay/dị ứng |
| DELETE | `/api/v1/wedding-projects/{projectId}/guest-households/{householdId}` | CO | Xóa mềm hộ khách |
| POST | `/api/v1/wedding-projects/{projectId}/guest-households/import/preview` | CO | Xem trước nhập Excel/CSV/dán, báo trùng (20) |
| POST | `/api/v1/wedding-projects/{projectId}/guest-households/import/confirm` | CO | Xác nhận nhập phần dòng đúng |
| GET | `/api/v1/wedding-projects/{projectId}/guest-summary` | CO/FM | Tổng hợp khách/RSVP theo lễ và phía |
| GET | `/api/v1/wedding-projects/{projectId}/wedding-website` | CO | Cấu hình thiệp/website cưới (21) |
| PUT | `/api/v1/wedding-projects/{projectId}/wedding-website` | CO | Lưu mẫu/nội dung/album/QR mừng cưới |
| POST | `/api/v1/wedding-projects/{projectId}/invitation-links` | CO | Sinh link thiệp riêng từng hộ (22) |
| DELETE | `/api/v1/wedding-projects/{projectId}/invitation-links/{linkId}` | CO | Thu hồi link thiệp |
| GET | `/api/v1/public/invitations/{token}` | GUEST | Thiệp riêng: lễ được mời, lịch trình, bản đồ |
| POST | `/api/v1/public/invitations/{token}/rsvp` | GUEST | RSVP theo từng lễ, đi kèm/trẻ em/ăn chay |
| POST | `/api/v1/public/invitations/{token}/guestbook` | GUEST | Gửi lời chúc sổ lưu bút (30) |
| POST | `/api/v1/public/invitations/{token}/photos` | GUEST | Tải ảnh album khách chờ duyệt (30) |
| GET | `/api/v1/public/wedding-websites/{slug}` | PUBLIC/GUEST | Website cưới công khai theo cấu hình riêng tư |
| GET | `/api/v1/wedding-projects/{projectId}/table-plans` | CO/FM | Kịch bản sơ đồ bàn theo lễ (23) |
| POST | `/api/v1/wedding-projects/{projectId}/table-plans` | CO | Tạo kịch bản dự kiến/bảo đảm/dự phòng |
| PUT | `/api/v1/wedding-projects/{projectId}/table-plans/{planId}` | CO | Lưu bàn và xếp khách, kiểm sức chứa |
| GET | `/api/v1/wedding-projects/{projectId}/gift-records` | CO | Sổ tiền mừng/quà riêng tư (24) |
| POST | `/api/v1/wedding-projects/{projectId}/gift-records` | CO | Ghi phong bì/vàng/quà theo phía |
| PATCH | `/api/v1/wedding-projects/{projectId}/gift-records/{giftId}` | CO | Sửa bản ghi sổ mừng |
| POST | `/api/v1/wedding-projects/{projectId}/check-ins` | CO/FM | Check-in khách bằng QR/thủ công (29) |
| GET | `/api/v1/wedding-projects/{projectId}/check-ins` | CO/FM | Danh sách đón khách theo lễ |
| PATCH | `/api/v1/wedding-projects/{projectId}/guest-photos/{photoId}` | CO | Duyệt/ẩn ảnh khách tải lên |

### 2.5. Marketplace công khai, RFQ, nhắn tin, đánh giá, coupon (35–52)

| Method | Path | Role | Description |
|---|---|---|---|
| GET | `/api/v1/marketplace/vendors` | PUBLIC | Tìm/lọc nhà cung cấp theo địa bàn/ngày/ngân sách/phong cách/đánh giá (37) |
| GET | `/api/v1/marketplace/vendors/{slug}` | PUBLIC | Hồ sơ storefront, huy hiệu, đánh giá (35, 43) |
| GET | `/api/v1/marketplace/vendors/{slug}/packages` | PUBLIC | Gói dịch vụ và bảng giá (36) |
| GET | `/api/v1/marketplace/categories/{categorySlug}/provinces/{provinceSlug}` | PUBLIC | Trang danh mục × địa bàn SEO (38) |
| GET | `/api/v1/marketplace/freelancers` | PUBLIC | Tìm hồ sơ nhân sự tự do (48) |
| GET | `/api/v1/marketplace/freelancers/{slug}` | PUBLIC | Hồ sơ freelancer, lịch, đánh giá |
| GET | `/api/v1/marketplace/recommendations` | CO/PUBLIC | Gợi ý theo ngân sách/địa điểm/phong cách/lịch trống (49) |
| GET | `/api/v1/marketplace/guides` | PUBLIC | Cẩm nang cưới (52) |
| GET | `/api/v1/marketplace/guides/{slug}` | PUBLIC | Bài cẩm nang |
| POST | `/api/v1/quote-requests` | CO | Gửi RFQ tới một/nhiều nhà cung cấp (39) |
| GET | `/api/v1/quote-requests` | CO | RFQ của dự án cưới |
| GET | `/api/v1/quote-requests/{requestId}` | CO | Chi tiết RFQ và trạng thái phản hồi |
| POST | `/api/v1/quote-requests/{requestId}/cancel` | CO | Hủy RFQ chưa chốt |
| GET | `/api/v1/quote-requests/{requestId}/comparison` | CO | So sánh báo giá cùng cấu trúc (40) |
| GET | `/api/v1/message-threads` | CO/VO/VM/VS | Hội thoại gắn lead/booking (41) |
| GET | `/api/v1/message-threads/{threadId}/messages` | CO/VO/VM/VS | Tin nhắn trong hội thoại |
| POST | `/api/v1/message-threads/{threadId}/messages` | CO/VO/VM/VS | Gửi tin nhắn/đính kèm |
| POST | `/api/v1/bookings/{bookingId}/review` | CO | Đánh giá sau booking hoàn thành (42) |
| GET | `/api/v1/marketplace/vendors/{slug}/reviews` | PUBLIC | Đánh giá đã duyệt của nhà cung cấp |
| POST | `/api/v1/organizations/{organizationId}/reviews/{reviewId}/reply` | VO/VM | Nhà cung cấp phản hồi đánh giá |
| GET | `/api/v1/coupons/validate` | CO | Kiểm tra mã giảm giá theo ngữ cảnh đặt (44) |
| GET | `/api/v1/wedding-projects/{projectId}/favorites` | CO/FM | Yêu thích/shortlist (47) |
| POST | `/api/v1/wedding-projects/{projectId}/favorites` | CO | Lưu nhà cung cấp vào shortlist |
| DELETE | `/api/v1/wedding-projects/{projectId}/favorites/{favoriteId}` | CO | Bỏ khỏi shortlist |
| GET | `/api/v1/organizations/{organizationId}/lead-reports` | VO/VM | Báo cáo lead: lượt xem/RFQ/tỷ lệ phản hồi (50) |

### 2.6. Gian hàng và gói dịch vụ phía nhà cung cấp (35, 36, 44–46)

| Method | Path | Role | Description |
|---|---|---|---|
| GET | `/api/v1/organizations/{organizationId}/vendor-profile` | VO/VM | Hồ sơ gian hàng đang soạn |
| PUT | `/api/v1/organizations/{organizationId}/vendor-profile` | VO/VM | Cập nhật hồ sơ/portfolio/khu vực phục vụ |
| POST | `/api/v1/organizations/{organizationId}/vendor-profile/publish` | VO | Yêu cầu hiện công khai sau xác minh |
| GET | `/api/v1/organizations/{organizationId}/service-packages` | VO/VM/VS | Danh sách gói dịch vụ |
| POST | `/api/v1/organizations/{organizationId}/service-packages` | VO/VM | Tạo gói và hạng mục gồm/không gồm |
| PATCH | `/api/v1/organizations/{organizationId}/service-packages/{packageId}` | VO/VM | Cập nhật gói/bảng giá |
| DELETE | `/api/v1/organizations/{organizationId}/service-packages/{packageId}` | VO | Ngừng bán gói (không xóa đơn đã đặt) |
| GET | `/api/v1/organizations/{organizationId}/coupons` | VO/VM | Coupon/khuyến mãi của nhà cung cấp |
| POST | `/api/v1/organizations/{organizationId}/coupons` | VO/VM | Tạo coupon/ưu đãi lịch trống (44, 45) |
| PATCH | `/api/v1/organizations/{organizationId}/coupons/{couponId}` | VO/VM | Cập nhật/tắt coupon |

### 2.7. Lịch khả dụng, hold, booking, đổi/hủy, chờ, phát sinh (53–57, 64, 65, 69, 70)

| Method | Path | Role | Description |
|---|---|---|---|
| GET | `/api/v1/organizations/{organizationId}/resources` | VO/VM/VS | Tài nguyên: người/sảnh/phòng/váy/xe/thiết bị |
| POST | `/api/v1/organizations/{organizationId}/resources` | VO/VM | Tạo tài nguyên và buffer mặc định |
| PATCH | `/api/v1/organizations/{organizationId}/resources/{resourceId}` | VO/VM | Cập nhật sức chứa/buffer/trạng thái |
| GET | `/api/v1/organizations/{organizationId}/availability` | VO/VM/VS/CO | Kiểm tra lịch khả dụng theo khoảng ngày/tài nguyên (53) |
| POST | `/api/v1/organizations/{organizationId}/blackout-periods` | VO/VM/VS/FR | Khóa lịch nghỉ/bảo trì/blackout |
| DELETE | `/api/v1/organizations/{organizationId}/blackout-periods/{blackoutId}` | VO/VM | Gỡ khóa lịch |
| POST | `/api/v1/holds` | CO/VO/VM | Tạo hold giữ tài nguyên có thời hạn (54) |
| GET | `/api/v1/holds/{holdId}` | CO/VO/VM | Chi tiết hold và thời gian còn lại |
| POST | `/api/v1/holds/{holdId}/extend` | CO/VO/VM | Gia hạn hold theo chính sách |
| DELETE | `/api/v1/holds/{holdId}` | CO/VO/VM | Giải phóng hold chủ động |
| POST | `/api/v1/bookings` | CO/VO/VM | Tạo booking từ báo giá đã duyệt/hold (56) |
| GET | `/api/v1/bookings` | CO/VO/VM/VS | Danh sách booking theo phạm vi, lọc trạng thái/ngày |
| GET | `/api/v1/bookings/{bookingId}` | CO/VO/VM/VS | Chi tiết booking năm khía cạnh trạng thái (57) |
| PATCH | `/api/v1/bookings/{bookingId}/items` | VO/VM | Đề xuất đổi hạng mục qua phụ lục/báo giá mới |
| POST | `/api/v1/bookings/{bookingId}/reschedule-requests` | CO/VO/VM | Yêu cầu đổi ngày, kiểm tra lại tài nguyên (64) |
| POST | `/api/v1/bookings/{bookingId}/change-requests/{changeId}/decide` | CO/VO/VM | Duyệt/từ chối yêu cầu đổi/hủy theo bên |
| POST | `/api/v1/bookings/{bookingId}/cancel-requests` | CO/VO/VM | Yêu cầu hủy, xem tính tiền hoàn trước (65) |
| POST | `/api/v1/bookings/{bookingId}/onsite-extras` | VO/VM/VS | Ghi phát sinh tại sự kiện (70) |
| POST | `/api/v1/bookings/{bookingId}/onsite-extras/{extraId}/confirm` | CO/VO/VM | Đại diện xác nhận phát sinh tại chỗ |
| POST | `/api/v1/waitlist-entries` | CO | Đăng ký danh sách chờ khi hết lịch (69) |
| GET | `/api/v1/organizations/{organizationId}/waitlist-entries` | VO/VM | Danh sách chờ của nhà cung cấp |
| POST | `/api/v1/bookings/{bookingId}/complete` | VO/VM | Đánh dấu hoàn thành thực hiện |
| POST | `/api/v1/bookings/{bookingId}/accept` | CO | Khách nghiệm thu/bàn giao |

### 2.8. Báo giá, hợp đồng điện tử, chứng từ (58, 59, 72)

| Method | Path | Role | Description |
|---|---|---|---|
| GET | `/api/v1/organizations/{organizationId}/quotes` | VO/VM/VS | Danh sách báo giá của nhà cung cấp |
| POST | `/api/v1/organizations/{organizationId}/quotes` | VO/VM/VS | Tạo báo giá từ RFQ/lead/gói |
| GET | `/api/v1/quotes/{quoteId}` | CO/VO/VM/VS | Chi tiết báo giá và phiên bản hiện tại |
| POST | `/api/v1/quotes/{quoteId}/versions` | VO/VM/VS | Tạo phiên bản báo giá mới (58) |
| POST | `/api/v1/quotes/{quoteId}/send` | VO/VM/VS | Gửi báo giá cho cặp đôi |
| POST | `/api/v1/quotes/{quoteId}/approve` | CO | Duyệt báo giá, chốt phiên bản |
| POST | `/api/v1/quotes/{quoteId}/reject` | CO | Từ chối báo giá kèm lý do |
| GET | `/api/v1/quotes/{quoteId}/versions` | CO/VO/VM | Lịch sử phiên bản báo giá |
| POST | `/api/v1/bookings/{bookingId}/contract` | VO/VM | Sinh hợp đồng từ mẫu + báo giá đã duyệt (59) |
| GET | `/api/v1/contracts/{contractId}` | CO/VO/VM | Bản hợp đồng bất biến, hash, trạng thái ký |
| POST | `/api/v1/contracts/{contractId}/sign` | CO/VO | Ký hợp đồng bằng OTP/chữ ký số |
| POST | `/api/v1/contracts/{contractId}/appendices` | VO/VM | Tạo phụ lục thay đổi |
| POST | `/api/v1/contracts/{contractId}/appendices/{appendixId}/sign` | CO/VO | Ký phụ lục |
| GET | `/api/v1/bookings/{bookingId}/settlement-documents` | CO/VO/VM | Biên nhận/phiếu xác nhận/thanh lý (72) |
| POST | `/api/v1/bookings/{bookingId}/settlement-documents` | VO/VM | Phát hành chứng từ đóng vòng đời |

### 2.9. Thanh toán, VietQR, đối soát, hoàn tiền, hóa đơn, hoa hồng, payout (60–68)

| Method | Path | Role | Description |
|---|---|---|---|
| GET | `/api/v1/bookings/{bookingId}/payment-schedule` | CO/VO/VM | Lịch thanh toán nhiều mốc (60) |
| POST | `/api/v1/bookings/{bookingId}/payment-schedule` | VO/VM | Tạo/chỉnh lịch thanh toán trước khi thu |
| GET | `/api/v1/receivables/{receivableId}` | CO/VO/VM | Chi tiết khoản thu: loại, hạn, đã thu/còn thiếu |
| GET | `/api/v1/receivables/{receivableId}/vietqr` | CO/VO/VM | VietQR riêng + mã đối soát của khoản thu (61) |
| POST | `/api/v1/webhooks/bank-transactions` | WEBHOOK | Nhận biến động số dư/webhook ngân hàng, kiểm chữ ký (62) |
| GET | `/api/v1/organizations/{organizationId}/bank-transactions` | VO/VM | Giao dịch ngân hàng và trạng thái khớp |
| GET | `/api/v1/organizations/{organizationId}/reconciliation-cases` | VO/VM | Hàng đợi giao dịch chưa khớp |
| POST | `/api/v1/organizations/{organizationId}/reconciliation-cases/{caseId}/resolve` | VO/VM | Gán tay giao dịch vào khoản thu, lý do + audit |
| POST | `/api/v1/receivables/{receivableId}/manual-payments` | VO/VM | Ghi nhận thu tiền mặt/xác nhận tay có lý do |
| POST | `/api/v1/bookings/{bookingId}/refunds` | CO/VO/VM | Yêu cầu hoàn tiền theo chính sách (65) |
| POST | `/api/v1/refunds/{refundId}/approve` | VO/PA | Duyệt hoàn tiền/credit bảo lưu |
| GET | `/api/v1/refunds/{refundId}` | CO/VO/VM/PA | Trạng thái hoàn tiền |
| GET | `/api/v1/bookings/{bookingId}/invoices` | CO/VO/VM | Hóa đơn/chứng từ của booking (66) |
| POST | `/api/v1/bookings/{bookingId}/invoices` | VO/VM | Phát hành hóa đơn điện tử/chứng từ thu |
| POST | `/api/v1/invoices/{invoiceId}/adjust` | VO/VM | Hóa đơn điều chỉnh/thay thế |
| GET | `/api/v1/organizations/{organizationId}/commissions` | VO/VM | Hoa hồng nền tảng/đối tác liên quan tổ chức (67) |
| GET | `/api/v1/organizations/{organizationId}/payouts` | VO | Kỳ đối soát và chi trả cho nhà cung cấp (68) |
| GET | `/api/v1/organizations/{organizationId}/receivables` | VO/VM | Công nợ phải thu, lọc quá hạn |
| GET | `/api/v1/wedding-projects/{projectId}/payments` | CO | Mọi khoản phải trả của dự án cưới |
| GET | `/api/v1/organizations/{organizationId}/ledger-entries` | VO | Sổ cái bút toán của tổ chức (chỉ đọc) |

### 2.10. CRM, nhân sự, ca làm, lương đầu vào (73–78, 90)

| Method | Path | Role | Description |
|---|---|---|---|
| GET | `/api/v1/organizations/{organizationId}/crm-leads` | VO/VM/VS | Pipeline lead, lọc trạng thái/nguồn/sale (73) |
| POST | `/api/v1/organizations/{organizationId}/crm-leads` | VO/VM/VS | Tạo lead thủ công |
| PATCH | `/api/v1/organizations/{organizationId}/crm-leads/{leadId}` | VO/VM/VS | Cập nhật trạng thái/phân công/lý do mất |
| POST | `/api/v1/organizations/{organizationId}/crm-leads/{leadId}/convert-to-quote` | VO/VM/VS | Chuyển lead thành báo giá |
| GET | `/api/v1/organizations/{organizationId}/operations-calendar` | VO/VM/VS/FR | Lịch vận hành: tư vấn/fitting/thử/thực hiện (74) |
| GET | `/api/v1/organizations/{organizationId}/staff-profiles` | VO/VM | Nhân viên, kỹ năng, khu vực, giới hạn ca (75) |
| POST | `/api/v1/organizations/{organizationId}/staff-profiles` | VO/VM | Tạo hồ sơ nhân viên/freelancer |
| PATCH | `/api/v1/organizations/{organizationId}/staff-profiles/{staffId}` | VO/VM | Cập nhật kỹ năng/giới hạn ca/trạng thái |
| GET | `/api/v1/bookings/{bookingId}/crew-assignments` | VO/VM/VS/FR | Ekip phân công theo booking (76) |
| POST | `/api/v1/bookings/{bookingId}/crew-assignments` | VO/VM | Mời/phân công ekip, kiểm trùng lịch |
| POST | `/api/v1/crew-assignments/{assignmentId}/respond` | VS/FR | Xác nhận/từ chối phân công |
| POST | `/api/v1/crew-assignments/{assignmentId}/replace` | VO/VM | Thay thế nhân sự, ghi lý do |
| GET | `/api/v1/me/assignments` | VS/FR | Lịch nhiệm vụ của tôi |
| POST | `/api/v1/organizations/{organizationId}/shifts` | VO/VM | Tạo ca làm (77) |
| POST | `/api/v1/organizations/{organizationId}/leave-requests` | VS/FR/VM | Đăng ký nghỉ phép |
| POST | `/api/v1/attendances/check-in` | VS/FR | Chấm công/check-in hiện trường |
| POST | `/api/v1/attendances/check-out` | VS/FR | Check-out, ghi OT |
| GET | `/api/v1/organizations/{organizationId}/compensation-rules` | VO/VM | Quy tắc khoán/hoa hồng sale/upsell (78) |
| POST | `/api/v1/organizations/{organizationId}/compensation-rules` | VO | Tạo quy tắc lương/hoa hồng theo hiệu lực |
| GET | `/api/v1/organizations/{organizationId}/payroll-periods` | VO/VM | Kỳ lương và trạng thái chốt |
| POST | `/api/v1/organizations/{organizationId}/payroll-periods/{periodId}/lock` | VO | Khóa kỳ lương, sinh phiếu lương đầu vào |
| GET | `/api/v1/me/payslips` | VS/FR | Phiếu lương/thu nhập của tôi |
| GET | `/api/v1/organizations/{organizationId}/internal-tasks` | VO/VM/VS | Công việc nội bộ gắn booking (90) |
| POST | `/api/v1/organizations/{organizationId}/internal-tasks` | VO/VM/VS | Tạo việc/bàn giao |

### 2.11. Tồn kho váy/thiết bị, studio, nhà hàng, dịch vụ chuyên biệt (79–89, 91–94)

| Method | Path | Role | Description |
|---|---|---|---|
| GET | `/api/v1/organizations/{organizationId}/garment-units` | VO/VM/VS | Tồn kho váy từng chiếc theo serial (79) |
| POST | `/api/v1/organizations/{organizationId}/garment-units` | VO/VM | Thêm chiếc váy/áo dài/vest |
| PATCH | `/api/v1/organizations/{organizationId}/garment-units/{unitId}` | VO/VM/VS | Cập nhật tình trạng/vị trí/giá thuê |
| POST | `/api/v1/bookings/{bookingId}/fitting-appointments` | VO/VM/VS | Đặt lịch fitting, ghi số đo (80) |
| POST | `/api/v1/bookings/{bookingId}/garment-handovers` | VO/VM/VS | Giao/trả váy kèm ảnh tình trạng, ký quỹ |
| POST | `/api/v1/garment-handovers/{handoverId}/inspect` | VO/VM/VS | Kiểm tra hư hỏng, khấu trừ ký quỹ có bằng chứng |
| GET | `/api/v1/organizations/{organizationId}/equipment-units` | VO/VM/VS | Thiết bị/decor/vỏ tráp và bảo trì (81) |
| POST | `/api/v1/organizations/{organizationId}/equipment-units` | VO/VM | Thêm thiết bị/tài sản cho thuê |
| PATCH | `/api/v1/organizations/{organizationId}/equipment-units/{unitId}` | VO/VM/VS | Cập nhật tình trạng/bảo trì/vị trí |
| GET | `/api/v1/bookings/{bookingId}/photo-session` | VO/VM/VS/CO | Buổi chụp, shot list, sao lưu, hạn chọn ảnh (82) |
| PATCH | `/api/v1/bookings/{bookingId}/photo-session` | VO/VM/VS | Cập nhật ingest/backup/checksum |
| POST | `/api/v1/bookings/{bookingId}/photo-gallery/publish` | VO/VM/VS | Phát hành gallery proofing link riêng (83) |
| GET | `/api/v1/public/galleries/{token}` | GUEST | Gallery khách chọn ảnh/bình luận |
| PUT | `/api/v1/public/galleries/{token}/selection` | GUEST | Lưu chọn ảnh retouch/album, ghi chú từng ảnh |
| GET | `/api/v1/bookings/{bookingId}/retouch-jobs` | VO/VM/VS/CO | Retouch nhiều vòng và trạng thái duyệt (84) |
| POST | `/api/v1/retouch-jobs/{jobId}/review` | CO/VO/VM | Duyệt/yêu cầu sửa vòng retouch |
| POST | `/api/v1/bookings/{bookingId}/album-designs` | VO/VM/VS | Tạo phiên bản thiết kế album |
| POST | `/api/v1/album-designs/{designId}/approve` | CO | Duyệt cuối album trước in |
| POST | `/api/v1/bookings/{bookingId}/deliveries` | VO/VM | Giao file/album, hạn tải/lưu trữ |
| GET | `/api/v1/organizations/{organizationId}/halls` | VO/VM/VS | Sảnh, sức chứa, sơ đồ (85) |
| POST | `/api/v1/organizations/{organizationId}/halls` | VO/VM | Tạo sảnh/ca tiệc |
| GET | `/api/v1/bookings/{bookingId}/banquet-detail` | VO/VM/CO | Thực đơn, thử món, bốn loại số bàn (85) |
| PATCH | `/api/v1/bookings/{bookingId}/banquet-detail` | VO/VM/CO | Chốt thực đơn/số bàn bảo đảm/dự phòng |
| POST | `/api/v1/bookings/{bookingId}/food-tastings` | VO/VM | Lịch thử món và phản hồi |
| GET | `/api/v1/bookings/{bookingId}/beo` | VO/VM/VS/CO | BEO phiếu vận hành tiệc (86) |
| PUT | `/api/v1/bookings/{bookingId}/beo` | VO/VM | Cập nhật BEO, sơ đồ sảnh, đầu mối |
| GET | `/api/v1/bookings/{bookingId}/makeup-subjects` | VO/VM/VS/CO | Makeup theo từng khuôn mặt (87) |
| POST | `/api/v1/bookings/{bookingId}/makeup-subjects` | VO/VM/CO | Thêm khuôn mặt/dịch vụ/giờ hoàn thành |
| POST | `/api/v1/bookings/{bookingId}/makeup-trials` | VO/VM/VS | Thử tone, dị ứng, bản chốt |
| GET | `/api/v1/organizations/{organizationId}/vehicles` | VO/VM/VS | Xe cưới, biển số, lịch xe (88) |
| POST | `/api/v1/organizations/{organizationId}/vehicles` | VO/VM | Thêm xe |
| PATCH | `/api/v1/bookings/{bookingId}/transport-detail` | VO/VM | Lộ trình, tài xế, km/giờ phát sinh |
| GET | `/api/v1/bookings/{bookingId}/tray-set` | VO/VM/CO | Cấu hình bộ tráp/lễ vật (89) |
| PUT | `/api/v1/bookings/{bookingId}/tray-set` | VO/VM | Lưu bộ tráp, giao nhận, đội bê tráp |
| POST | `/api/v1/bookings/{bookingId}/tray-deliveries` | VO/VM/VS | Giao/thu hồi vỏ tráp kèm ảnh nghiệm thu |
| GET | `/api/v1/organizations/{organizationId}/reports/{kind}` | VO/VM | Báo cáo doanh thu/công nợ/tài nguyên/sale (91) |
| GET | `/api/v1/organizations/{organizationId}/templates` | VO/VM | Mẫu báo giá/hợp đồng/kịch bản/checklist (92) |
| POST | `/api/v1/organizations/{organizationId}/templates` | VO/VM | Tạo phiên bản mẫu |
| POST | `/api/v1/organizations/{organizationId}/resource-transfers` | VO/VM | Chuyển váy/thiết bị/nhân sự giữa chi nhánh (93) |
| POST | `/api/v1/organizations/{organizationId}/imports/preview` | VO/VM | Xem trước nhập Excel khách/dịch vụ/nhân sự/tồn kho (94) |
| POST | `/api/v1/organizations/{organizationId}/imports/confirm` | VO/VM | Xác nhận nhập, không ghi đè im lặng |

### 2.12. Quản trị nền tảng, đối tác, thuê bao, tích hợp (43, 51, 71, 95–104, 112)

| Method | Path | Role | Description |
|---|---|---|---|
| GET | `/api/v1/admin/overview` | PA | Tổng quan nền tảng, rủi ro, vận hành (112) |
| GET | `/api/v1/admin/vendor-verifications` | PA/PS | Hàng đợi xác minh nhà cung cấp (43) |
| POST | `/api/v1/admin/vendor-verifications/{verificationId}/decide` | PA | Duyệt/từ chối/thu hồi huy hiệu tin cậy |
| GET | `/api/v1/admin/moderation-cases` | PA/PS | Hàng đợi kiểm duyệt nội dung/đánh giá (51) |
| POST | `/api/v1/admin/moderation-cases/{caseId}/decide` | PA/PS | Ẩn/giữ nội dung, ghi lịch sử xử lý |
| POST | `/api/v1/reports` | AUTH/PUBLIC | Báo cáo vi phạm nội dung/nhà cung cấp |
| GET | `/api/v1/admin/dispute-cases` | PA/PS | Tranh chấp booking/khiếu nại (71) |
| POST | `/api/v1/bookings/{bookingId}/disputes` | CO/VO | Mở tranh chấp kèm bằng chứng |
| POST | `/api/v1/admin/dispute-cases/{caseId}/resolve` | PA | Phân xử, bồi thường nếu có |
| GET | `/api/v1/admin/audit-logs` | PA | Tra cứu audit log (11) |
| GET | `/api/v1/admin/organizations` | PA/PS | Danh sách tổ chức nhà cung cấp |
| PATCH | `/api/v1/admin/organizations/{organizationId}/status` | PA | Khóa/mở tổ chức, ghi lý do |
| GET | `/api/v1/subscription-plans` | PUBLIC/VO | Gói thuê bao SaaS và giới hạn (95) |
| POST | `/api/v1/organizations/{organizationId}/subscription` | VO | Đăng ký/đổi gói thuê bao |
| GET | `/api/v1/organizations/{organizationId}/subscription` | VO | Gói hiện tại, mức dùng giới hạn |
| POST | `/api/v1/admin/sponsored-placements` | PA | Vị trí quảng cáo nổi bật gắn nhãn (96) |
| GET | `/api/v1/partner/referral-codes` | PARTNER | Mã/link/QR giới thiệu của đối tác (97) |
| POST | `/api/v1/partner/referral-codes` | PARTNER | Tạo mã giới thiệu |
| GET | `/api/v1/partner/commissions` | PARTNER | Hoa hồng giới thiệu và trạng thái ghi nhận |
| GET | `/api/v1/partner/payouts` | PARTNER | Lịch đối soát/chi trả đối tác |
| POST | `/api/v1/admin/platform-campaigns` | PA | Chiến dịch coupon toàn nền tảng đồng tài trợ (98) |
| POST | `/api/v1/ai/assistant/messages` | CO/VO | Trợ lý AI hỏi đáp dựa dữ liệu thật (99) |
| POST | `/api/v1/ai/import-suggestions` | CO/VO | AI nhập khách/đọc báo giá/gợi ý, chờ duyệt (100) |
| GET | `/api/v1/organizations/{organizationId}/api-keys` | VO | Khóa API công khai của tổ chức (102) |
| POST | `/api/v1/organizations/{organizationId}/api-keys` | VO | Tạo khóa API theo phạm vi |
| DELETE | `/api/v1/organizations/{organizationId}/api-keys/{keyId}` | VO | Thu hồi khóa API |
| POST | `/api/v1/organizations/{organizationId}/webhook-endpoints` | VO | Đăng ký webhook ký chữ ký (102) |
| POST | `/api/v1/organizations/{organizationId}/integrations/{provider}/connect` | VO | Kết nối Zalo OA/lịch/kế toán (103) |
| GET | `/api/v1/admin/market-analytics` | PA | Phân tích thị trường ẩn danh (104) |
| GET | `/api/v1/admin/fraud-signals` | PA | Tín hiệu gian lận coupon/đánh giá/lead (112) |
| GET | `/api/v1/health` | PUBLIC | Healthcheck dịch vụ (13) |

**Tổng số endpoint trong danh mục: 271.** Con số này đếm mỗi dòng
Method + Path ở các bảng mục 2.1–2.12; thêm endpoint mới phải cập nhật tổng
số và mã lỗi liên quan trong [api-error-codes](api-error-codes.md).

## 3. Ghi chú theo luồng quan trọng

- **Hold → cọc → xác nhận**: `POST /holds` giữ tài nguyên; duyệt báo giá và
  ký hợp đồng; `POST /bookings` tạo booking chờ cọc; VietQR khoản cọc qua
  `GET /receivables/{id}/vietqr`; chỉ webhook/đối soát khớp mã + số tiền mới
  chuyển booking sang xác nhận. Không có endpoint "khách tự xác nhận đã
  chuyển khoản".
- **RSVP công khai**: token trong đường dẫn chỉ mở đúng hộ và lễ được mời;
  trả lời ghi thẳng `guest_event_invitations`, phát sự kiện cập nhật số bàn.
- **Đối soát**: webhook ngân hàng idempotent theo mã giao dịch nhà cung cấp;
  giao dịch thiếu/thừa/không mã vào `reconciliation-cases`, không tự khớp
  phỏng đoán.
- **Xuất file/báo cáo**: endpoint xuất trả job hoặc file tùy kích thước; xuất
  dữ liệu nhạy cảm ghi audit và URL tải có hạn.
- **API công khai cho nhà cung cấp** (102) dùng khóa API theo tổ chức + giới
  hạn tần suất, chỉ phơi bày tập con endpoint vận hành của chính tổ chức đó;
  webhook ra ký chữ ký và thử lại có backoff. Chi tiết tích hợp:
  [external-integrations](external-integrations.md).
- Kiểm thử hợp đồng API và ca biên:
  [test-plan](../05-quality-process/test-plan.md),
  [test-cases](../05-quality-process/test-cases.md); bảo mật endpoint:
  [security-rules](../04-security-privacy/security-rules.md).
