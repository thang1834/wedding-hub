# Danh Mục Sự Kiện Đo Lường — Wedding Hub

> Đo sản phẩm để cải tiến phễu cặp đôi/marketplace/booking/nhà cung cấp.
> Tách khỏi log vận hành ở [observability-and-slo.md](observability-and-slo.md)
> và audit nghiệp vụ #11. Giới hạn riêng tư theo
> [privacy-and-compliance.md](../04-security-privacy/privacy-and-compliance.md).

## 1. Nguyên tắc thu thập

1. Chỉ thu sự kiện phục vụ quyết định sản phẩm rõ ràng; không thu "cho đủ".
2. Không đưa vào analytics: tên/SĐT/email khách mời, nội dung sổ tiền mừng,
   ngân sách chi tiết từng hồ sơ, nội dung tin nhắn/lời chúc, token link,
   số tài khoản, ảnh/file. Chỉ mã ẩn danh, nhóm danh mục, khoảng giá trị.
3. Đồng ý marketing/phân tích tách khỏi vận hành; tắt đo lường không làm
   hỏng chức năng cốt lõi. Sự kiện giao dịch cần cho đối soát/hoa hồng nằm
   trong hệ thống nghiệp vụ, không phụ thuộc analytics.
4. Số liệu thị trường công bố (#104) là tổng hợp ẩn danh, nhóm đủ lớn để
   không suy ra một vendor/cặp đôi cụ thể.
5. Sự kiện phía máy chủ cho tiền/lịch/booking là nguồn sự thật; sự kiện
   trình duyệt chỉ đo hành vi giao diện.

## 2. Quy ước đặt tên và cấu trúc

Tên dạng `domain.object_action` tiếng Anh, quá khứ cho sự kiện đã xảy ra:
`marketplace.vendor_viewed`, `booking.hold_created`,
`payment.reconciliation_matched`.

Thuộc tính chung: `event_id`, `occurred_at`, `actor_role`, mã ẩn danh phiên/
tổ chức/hồ sơ cưới đã băm một chiều, `platform` (web/pwa/mobile), phiên bản
ứng dụng, giai đoạn tính năng. Thuộc tính miền chỉ từ danh sách cho phép ở
mục 3; thêm thuộc tính mới cần rà soát riêng tư.

## 3. Thuộc tính cho phép

| Thuộc tính | Dạng | Ví dụ |
|---|---|---|
| Danh mục dịch vụ | Mã taxonomy | `studio`, `makeup`, `venue` |
| Địa bàn | Tỉnh/thành | Mã địa bàn, không địa chỉ nhà |
| Khoảng ngân sách/giá | Khoảng đóng | `20_50m_vnd`, không số chính xác của hồ sơ |
| Thời gian tới ngày cưới | Khoảng ngày | `0_30`, `31_90`, `91_180`, `181_plus` |
| Quy mô tiệc | Khoảng bàn/khách | `20_40_tables` |
| Nguồn lead/attribution | Kênh | `search`, `referral_code`, `partner_link` |
| Kết quả | Enum đóng | `success`, `rejected_overlap`, `expired` |
| Gói thuê bao | Mã gói | Theo [pricing](../01-product/pricing-and-packages.md) |

Cấm thuộc tính tự do chứa văn bản người dùng nhập.

## 4. Danh mục sự kiện

### 4.1. Cặp đôi lập kế hoạch (GĐ1)

| Sự kiện | Khi nào | Dùng để |
|---|---|---|
| `couple.wedding_created` | Tạo hồ sơ cưới | Kích hoạt ban đầu |
| `couple.member_invited` | Mời bạn đời/gia đình | Cộng tác hai nhà |
| `couple.checklist_item_completed` | Hoàn thành việc | Tiến độ theo mốc ngày cưới |
| `couple.guest_import_completed` | Nhập khách xong, kèm số dòng khoảng | Ma sát nhập khách |
| `couple.invitation_published` | Công bố thiệp/website | Áp dụng thiệp online |
| `guest.rsvp_submitted` | Khách trả lời RSVP, kèm lễ/loại trả lời | Tỉ lệ phản hồi, không danh tính khách |
| `couple.table_plan_exported` | Xuất sơ đồ bàn | Hoàn thiện chuẩn bị tiệc |
| `couple.budget_item_recorded` | Ghi hạng mục ngân sách, chỉ danh mục/khoảng | Mức dùng ngân sách, không số tiền thật |

Không có sự kiện cho từng dòng sổ tiền mừng.

### 4.2. Marketplace (GĐ2)

| Sự kiện | Khi nào | Dùng để |
|---|---|---|
| `marketplace.search_performed` | Tìm kiếm, kèm danh mục/địa bàn/số kết quả khoảng | Nhu cầu theo thị trường |
| `marketplace.vendor_viewed` | Xem storefront | Phễu khám phá |
| `marketplace.shortlist_saved` | Lưu yêu thích/so sánh | Ý định mua |
| `marketplace.rfq_sent` | Gửi yêu cầu báo giá | Chuyển đổi lead |
| `marketplace.quote_received` | Vendor gửi báo giá, kèm thời gian phản hồi khoảng | SLA vendor |
| `marketplace.quote_compared` | Mở so sánh báo giá | Giá trị so sánh cùng cấu trúc |
| `marketplace.review_submitted` | Đánh giá sau booking | Niềm tin marketplace |
| `promotion.coupon_applied` | Áp mã thành công/thất bại theo lý do | Hiệu quả và lạm dụng coupon |

### 4.3. Booking và thanh toán (GĐ3)

| Sự kiện | Khi nào | Dùng để |
|---|---|---|
| `booking.hold_created` / `booking.hold_expired` | Giữ lịch/nhả lịch | Hiệu quả hold, lịch bị khóa |
| `booking.confirmed` | Booking xác nhận | Chuyển đổi lõi |
| `booking.rescheduled` / `booking.cancelled` | Đổi/hủy, kèm khoảng ngày tới sự kiện và lý do nhóm | Chính sách đổi/hủy |
| `contract.signed` | Ký hợp đồng/phụ lục | Hoàn thiện pháp lý |
| `payment.schedule_created` | Tạo lịch thanh toán, số mốc | Hành vi trả theo đợt |
| `payment.reconciliation_matched` / `payment.reconciliation_unmatched` | Đối soát khớp/chưa khớp theo lý do nhóm | Chất lượng VietQR |
| `payment.refund_completed` | Hoàn tiền xong, khoảng ngày xử lý | SLA hoàn tiền |
| `commission.clawback_recorded` | Đảo hoa hồng | Sức khỏe hoa hồng/đối tác |
| `dispute.opened` / `dispute.resolved` | Tranh chấp theo nhóm nguyên nhân | Chất lượng vận hành |

### 4.4. Nhà cung cấp vận hành (GĐ4)

| Sự kiện | Khi nào | Dùng để |
|---|---|---|
| `vendor.onboarding_completed` | Qua xác minh + bật lịch | Phễu tiếp nhận vendor |
| `vendor.availability_updated` | Cập nhật lịch/blackout | Độ tươi lịch trống |
| `vendor.lead_responded` | Phản hồi lead đầu tiên | SLA sale |
| `vendor.crew_assigned` | Phân công ekip | Vận hành nhân sự |
| `vendor.gallery_published` / `couple.photo_selection_completed` | Mở gallery/chọn ảnh xong | Chu trình studio |
| `vendor.banquet_guarantee_locked` | Chốt số bàn bảo đảm | Vận hành nhà hàng |
| `vendor.import_completed` | Nhập dữ liệu vendor | Di trú và kích hoạt SaaS |

### 4.5. Nền tảng và tăng trưởng (GĐ5)

`subscription.started/upgraded/cancelled`, `partner.referral_attributed`,
`partner.payout_completed`, `ai.assistant_answered` (chỉ nhóm câu hỏi, không
nội dung), `api.key_created`, `app.installed` khi có mobile #101.

## 5. Phễu chính

1. Cặp đôi: tạo hồ sơ → nhập khách → công bố thiệp → RSVP → RFQ → báo giá →
   hold → hợp đồng/cọc → hoàn thành → đánh giá.
2. Vendor: đăng ký → xác minh → storefront → bật lịch → lead đầu tiên →
   báo giá → booking → quyết toán → gia hạn thuê bao.
3. Thanh toán: lịch thu → QR phát hành → tiền về → đối soát khớp → biên nhận;
   nhánh chưa khớp → xử lý thủ công.
4. Studio sau cưới: gallery mở → chọn ảnh → duyệt retouch/album → giao file.

Mỗi phễu xem theo danh mục, địa bàn, khoảng thời gian tới ngày cưới, mùa vụ;
không xếp hạng vendor chỉ bằng một chỉ số gây trò chơi hóa (ví dụ phản hồi
nhanh nhưng báo giá rác).

## 6. Quản trị danh mục sự kiện

- Thêm/sửa sự kiện: cập nhật tài liệu này, rà soát thuộc tính riêng tư, kiểm
  thử không rò token/dữ liệu cá nhân vào payload.
- Sự kiện lỗi thời đánh dấu ngừng thu, giữ định nghĩa lịch sử để đọc báo cáo cũ.
- Kiểm tra chất lượng: tỉ lệ sự kiện thiếu thuộc tính, trùng `event_id`,
  lệch số booking/tiền giữa analytics và hệ thống nghiệp vụ.
- Quyền xem báo cáo theo vai; vendor chỉ xem số liệu tổ chức mình và tổng
  hợp thị trường ẩn danh.

## 7. Checklist trước khi bật đo lường thật

- [ ] Thông báo riêng tư/đồng ý phân tích đã rà soát.
- [ ] Payload mẫu đã kiểm tra không chứa dữ liệu cá nhân/token.
- [ ] Tắt đo lường vẫn dùng được chức năng cốt lõi.
- [ ] Thời hạn lưu dữ liệu thô và tổng hợp đã cấu hình.
- [ ] Báo cáo phễu đối chiếu được với số nghiệp vụ thật.
