# Chi Tiết Module — Wedding Hub

> Phiên bản 1.0.0 · Thiết kế đích. Kiến trúc tổng:
> [architecture](architecture.md); thực thể/bảng: [data-model](data-model.md);
> endpoint: [api-specification](api-specification.md); quy tắc tính toán:
> [platform-rules](platform-rules.md); tính năng đánh số theo
> [feature-catalog](../01-product/feature-catalog.md).

## Quy ước module

- Mỗi module sở hữu bảng của mình; module khác chỉ gọi giao diện công khai
  (service trait trong tiến trình) hoặc nghe sự kiện miền qua outbox. Cấm
  truy vấn trực tiếp bảng của module khác, cấm vòng phụ thuộc.
- Giao diện công khai nhận ngữ cảnh phạm vi tường minh (`ActorContext` gồm
  người dùng, vai trò, `organizationId` hoặc `weddingProjectId`) và tự kiểm
  quyền phạm vi; không nhận "đã kiểm quyền ở nơi gọi" làm tiền đề.
- Sự kiện miền đặt tên quá khứ tiếng Anh (`BookingConfirmed`,
  `PaymentMatched`), mang mã đối tượng + phạm vi + thời điểm, không mang dữ
  liệu nhạy cảm thừa; bên nhận idempotent.
- Lỗi miền trả về kiểu lỗi có mã ổn định ánh xạ ở
  [api-error-codes](api-error-codes.md).

## 1. `identity` — Tài khoản, phiên, RBAC (4–6)

- **Trách nhiệm**: đăng ký/đăng nhập, xác thực email/SĐT, đặt lại mật khẩu,
  JWT access ngắn hạn + refresh rotation + thu hồi theo thiết bị, vai trò và
  quyền `resource:action`, token khách mời/gallery theo phạm vi.
- **Thực thể**: `User`, `UserCredential`, `RefreshToken`, `DeviceSession`,
  `VerificationCode`, `Role`, `Permission`, `ScopedAccessToken`.
- **Giao diện công khai**: `authenticate`, `issue_session`, `revoke_sessions`,
  `check_permission(actor, resource, action, scope)`,
  `issue_scoped_token(purpose, scope, expires_at)`, `resolve_scoped_token`.
- **Sự kiện phát**: `UserRegistered`, `SessionRevoked`, `PasswordChanged`.
- **Phụ thuộc**: `notification` (OTP/email), `audit`.

## 2. `organization` — Tổ chức nhà cung cấp (7, 93, 95)

- **Trách nhiệm**: tổ chức, chi nhánh/thương hiệu, thành viên thuộc nhiều tổ
  chức, vai trò trong tổ chức (`VENDOR_OWNER/MANAGER/STAFF`, `FREELANCER`),
  gói thuê bao SaaS và giới hạn theo gói, chuyển tài nguyên giữa chi nhánh
  (phối hợp `vendor-operations`).
- **Thực thể**: `Organization`, `Branch`, `Membership`, `SubscriptionPlan`,
  `OrganizationSubscription`, `UsageLimit`.
- **Giao diện**: `create_organization`, `add_member`, `change_member_role`,
  `check_plan_limit(organization_id, resource)`, `list_branches`.
- **Sự kiện**: `OrganizationCreated`, `MemberRoleChanged`,
  `SubscriptionChanged`, `PlanLimitReached`.
- **Phụ thuộc**: `identity`, `payments` (phí thuê bao), `audit`.

## 3. `taxonomy` — Danh mục và địa bàn (8)

- **Trách nhiệm**: danh mục dịch vụ cưới chuẩn (studio, váy, makeup, nhà
  hàng, planner/decor, MC/band, xe, tráp, quay phim, thiệp, hoa, bánh…),
  địa bàn tỉnh/thành–quận/huyện, thuộc tính lọc theo danh mục.
- **Thực thể**: `ServiceCategory`, `Province`, `District`,
  `CategoryAttribute`.
- **Giao diện**: `list_categories`, `resolve_location`, `validate_category_attributes`.
- **Sự kiện**: `TaxonomyChanged` (vô hiệu hóa cache/tìm kiếm).
- **Phụ thuộc**: không (module nền).

## 4. `media` — File và ảnh (9)

- **Trách nhiệm**: cấp URL tải lên có ký, kiểm loại/kích thước/checksum, tạo
  biến thể thumbnail/preview, cấp URL tải xuống có hạn sau kiểm quyền, vòng
  đời lưu giữ/xóa.
- **Thực thể**: `FileAsset`, `FileVariant`, `FileAccessGrant`.
- **Giao diện**: `presign_upload(scope, purpose)`, `confirm_upload`,
  `presign_download(actor, file_id)`, `attach_file(owner_type, owner_id, file_id)`.
- **Sự kiện**: `FileUploaded`, `FileVariantsReady`, `FileExpired`.
- **Phụ thuộc**: `identity` (kiểm quyền), object storage qua `integrations`.

## 5. `notification` — Thông báo và nhắc hạn (10, 28)

- **Trách nhiệm**: mẫu thông báo theo sự kiện, gửi email/trong ứng dụng
  (Zalo OA/SMS/push qua `integrations`), nhắc hạn thật của checklist/booking
  (cọc, fitting, thử makeup/món, chốt số bàn, thanh toán, chọn ảnh), chống
  gửi trùng, tùy chọn nhận tin và đồng ý marketing tách riêng.
- **Thực thể**: `NotificationTemplate`, `Notification`, `NotificationDelivery`,
  `ReminderSchedule`, `NotificationPreference`, `ConsentRecord` (phối hợp
  riêng tư).
- **Giao diện**: `notify(event, recipients, payload)`,
  `schedule_reminder(scope, due_at, kind)`, `cancel_reminders(scope, kind)`.
- **Sự kiện**: `NotificationSent`, `NotificationFailed`.
- **Phụ thuộc**: `integrations` (kênh gửi), hàng đợi job.

## 6. `audit` — Nhật ký kiểm toán (11)

- **Trách nhiệm**: ghi không sửa được ai làm gì lúc nào cho quản trị, giá,
  lịch, thanh toán, phân quyền, xuất dữ liệu, xác nhận tay; tra cứu theo
  phạm vi cho quản trị.
- **Thực thể**: `AuditLog`.
- **Giao diện**: `record(actor, action, target, before, after, reason)`,
  `search_audit(scope, filters)` (chỉ vai trò quản trị).
- **Sự kiện**: không phát; là bên nhận ghi từ mọi module trong cùng transaction.
- **Phụ thuộc**: không.

## 7. `wedding-planning` — Kế hoạch cặp đôi (15–18, 25–27, 31, 33, 34)

- **Trách nhiệm**: dự án cưới, thành viên gia đình và quyền theo phần, nhiều
  lễ với ngày âm/dương, checklist theo mẫu vùng/miền/tôn giáo/quy mô tự dời
  hạn khi đổi ngày, ngân sách hai nhà, kịch bản run-of-show, giấy tờ/kho tài
  liệu, moodboard, đếm ngược/lịch âm tham khảo, tổng quan tiến độ, theo dõi
  hạng mục nối booking thật.
- **Thực thể**: `WeddingProject`, `CoupleMember`, `WeddingEvent`,
  `ChecklistTemplate`, `ChecklistItem`, `BudgetCategory`, `BudgetEntry`,
  `RunOfShow`, `RunOfShowCue`, `WeddingDocument`, `MoodboardItem`,
  `PlanningDecision`.
- **Giao diện**: `create_project`, `invite_member`, `upsert_event`,
  `apply_checklist_template`, `shift_checklist_on_date_change`,
  `budget_summary`, `link_booking_to_category`.
- **Sự kiện**: `WeddingDateChanged`, `ChecklistItemDue`,
  `BudgetThresholdExceeded`.
- **Phụ thuộc**: `identity`, `media`, `notification`, `booking` (đọc trạng
  thái hạng mục qua giao diện), `guests` (số khách cho tổng quan).

## 8. `guests` — Khách mời, thiệp, RSVP, bàn tiệc (19–24, 29, 30, 32)

- **Trách nhiệm**: khách theo hộ/phía mời/quan hệ/ưu tiên/lễ được mời, nhập
  Excel/CSV/dán danh sách phát hiện trùng, website cưới/thiệp online, link
  riêng từng hộ và RSVP theo lễ, sơ đồ bàn kéo thả + kịch bản số bàn, sổ
  tiền mừng/quà riêng tư, QR check-in, album ảnh khách + sổ lưu bút, xuất
  PDF/Excel.
- **Thực thể**: `GuestHousehold`, `Guest`, `GuestEventInvitation`, `Rsvp`,
  `WeddingWebsite`, `InvitationLink`, `TablePlan`, `BanquetTable`,
  `TableAssignment`, `GiftRecord`, `GuestCheckIn`, `GuestPhoto`,
  `GuestbookEntry`.
- **Giao diện**: `import_guests`, `issue_invitation_links`,
  `submit_rsvp(token, answers)`, `seating_scenarios`, `export_guest_list`,
  `check_in_guest(qr_token)`.
- **Sự kiện**: `RsvpSubmitted`, `GuestCountChanged`, `GuestCheckedIn`.
- **Phụ thuộc**: `wedding-planning`, `identity` (token phạm vi), `media`,
  `notification`, `vendor-operations` (gửi số bàn/BEO qua sự kiện, không ghi
  trực tiếp).

## 9. `marketplace` — Khám phá, lead, đánh giá, khuyến mãi (35–52)

- **Trách nhiệm**: hồ sơ nhà cung cấp công khai, gói/bảng giá, tìm kiếm/lọc
  theo địa bàn/ngày/ngân sách/phong cách/đánh giá, trang danh mục SEO, RFQ
  chuẩn hóa chống spam/trùng lead, so sánh báo giá (đọc từ `contracts`),
  nhắn tin gắn lead/booking, đánh giá sau booking thật, coupon/khuyến mãi,
  ưu đãi lịch trống, combo liên kết, yêu thích/shortlist, hồ sơ freelancer,
  gợi ý giải thích được, báo cáo lead, cẩm nang cưới.
- **Thực thể**: `VendorProfile`, `ServicePackage`, `PackageItem`,
  `PriceRule`, `Lead` (phía marketplace), `QuoteRequest`, `MessageThread`,
  `Message`, `Review`, `Promotion`, `Coupon`, `CouponRedemption`,
  `FavoriteList`, `FreelancerProfile`, `GuideArticle`, `ComboOffer`.
- **Giao diện**: `search_vendors(filters)`, `get_storefront(slug)`,
  `create_quote_request`, `validate_coupon`, `redeem_coupon` (transaction
  cùng booking), `submit_review`.
- **Sự kiện**: `QuoteRequestCreated`, `ReviewPublished`, `CouponRedeemed`.
- **Phụ thuộc**: `organization`, `taxonomy`, `booking` (lịch khả dụng),
  `contracts` (báo giá), `platform-admin` (kiểm duyệt/xác minh).

## 10. `booking` — Lịch, hold, đặt dịch vụ (53–57, 64, 65, 69, 70)

- **Trách nhiệm**: lịch khả dụng của người/sảnh/phòng/váy/xe/thiết bị, ca
  làm/nghỉ/blackout (đọc từ `vendor-operations`), hold có thời hạn tự giải
  phóng/gia hạn, chống trùng nguyên tử gồm buffer và sức chứa, booking nhiều
  hạng mục/tài nguyên/địa điểm, máy trạng thái tách khía cạnh, đổi
  ngày/hạng mục, hủy, danh sách chờ, xác nhận phát sinh tại sự kiện.
- **Thực thể**: `Resource`, `AvailabilityRule`, `BlackoutPeriod`,
  `ResourceReservation`, `Hold`, `Booking`, `BookingItem`,
  `BookingChangeRequest`, `WaitlistEntry`, `OnsiteExtra`.
- **Giao diện**: `check_availability(resource_ids, range)`,
  `create_hold`, `extend_hold`, `confirm_booking_from_hold`,
  `request_reschedule`, `cancel_booking`, `join_waitlist`,
  `record_onsite_extra`.
- **Sự kiện**: `HoldCreated`, `HoldExpired`, `BookingConfirmed`,
  `BookingRescheduled`, `BookingCancelled`, `WaitlistSlotAvailable`,
  `OnsiteExtraConfirmed`.
- **Phụ thuộc**: `organization`, `contracts` (báo giá/hợp đồng),
  `payments` (điều kiện cọc), `notification`, `audit`. Đây là module tranh
  chấp cao nhất: mọi ghi đặt chỗ trong transaction + exclusion constraint
  (xem [data-model](data-model.md), [platform-rules](platform-rules.md)).

## 11. `contracts` — Báo giá, hợp đồng điện tử (58, 59, 72)

- **Trách nhiệm**: mẫu báo giá/hợp đồng, báo giá có phiên bản + phụ lục thay
  đổi + lịch sử duyệt, hợp đồng điện tử bất biến sau ký với hash/dấu thời
  gian/bằng chứng xem-ký, biên nhận/phiếu xác nhận/thanh lý.
- **Thực thể**: `Quote`, `QuoteVersion`, `QuoteLine`, `ContractTemplate`,
  `Contract`, `ContractAppendix`, `SignatureEvidence`, `SettlementDocument`.
- **Giao diện**: `create_quote_version`, `approve_quote`,
  `generate_contract`, `sign_contract`, `create_appendix`,
  `verify_contract_hash`.
- **Sự kiện**: `QuoteApproved`, `ContractSigned`, `AppendixSigned`.
- **Phụ thuộc**: `media` (bản PDF bất biến), `integrations` (ký số/timestamp),
  `audit`.

## 12. `payments` — Thanh toán, đối soát, hoa hồng, sổ cái (60–63, 65–68)

- **Trách nhiệm**: lịch thanh toán nhiều mốc, phân biệt đặt cọc/thanh toán
  trước/ký quỹ tài sản/hoàn tiền, VietQR riêng từng khoản thu với mã đối
  soát duy nhất, đối soát chuyển khoản tự động + hàng đợi chưa khớp, hoàn
  tiền/credit bảo lưu, hóa đơn điện tử/chứng từ, hoa hồng nền tảng/đối tác
  + clawback, đối soát và payout, sổ cái bút toán bất biến.
- **Thực thể**: `PaymentSchedule`, `Receivable`, `PaymentTransaction`,
  `BankTransaction`, `ReconciliationCase`, `Refund`, `CreditBalance`,
  `Invoice`, `CommissionEntry`, `PayoutBatch`, `PayoutItem`, `LedgerEntry`.
- **Giao diện**: `create_payment_schedule`, `issue_vietqr(receivable_id)`,
  `ingest_bank_transaction`, `match_payment`, `approve_refund`,
  `accrue_commission`, `clawback_commission`, `run_payout_batch`.
- **Sự kiện**: `PaymentMatched`, `PaymentMismatchQueued`, `RefundApproved`,
  `CommissionClawedBack`, `PayoutCompleted`.
- **Phụ thuộc**: `booking`, `contracts`, `integrations` (ngân hàng, hóa đơn),
  `audit`. Không module nào khác tự ghi bút toán tiền.

## 13. `vendor-operations` — Vận hành nhà cung cấp (73–94)

- **Trách nhiệm**: CRM lead/pipeline, lịch vận hành chung, nhân viên/kỹ
  năng/khu vực/giới hạn ca, phân công ekip + freelancer, ca làm/nghỉ
  phép/chấm công, lương khoán/hoa hồng sale/upsell/kỳ lương/phiếu lương đầu
  vào, tồn kho váy theo serial + fitting/giao-trả/giặt/ký quỹ, thiết bị/
  decor/vỏ tráp + bảo trì, studio (buổi chụp, ingest/sao lưu, gallery
  proofing, retouch, album/in/giao file/lưu trữ), nhà hàng (sảnh/ca/thực
  đơn/thử món/số bàn bốn loại/BEO/sơ đồ sảnh), makeup theo khuôn mặt, xe
  cưới, tráp/lễ vật/đội bê tráp, công việc nội bộ/bàn giao, báo cáo, mẫu tài
  liệu, nhập Excel.
- **Thực thể**: `CrmLead`, `StaffProfile`, `Skill`, `CrewAssignment`,
  `Shift`, `LeaveRequest`, `Attendance`, `CompensationRule`,
  `PayrollPeriod`, `Payslip`, `GarmentUnit`, `FittingAppointment`,
  `AlterationJob`, `GarmentHandover`, `CleaningJob`, `EquipmentUnit`,
  `PhotoSession`, `PhotoGallery`, `PhotoAsset`, `PhotoSelection`,
  `RetouchJob`, `AlbumDesign`, `PrintOrder`, `Delivery`, `Hall`,
  `BanquetBookingDetail`, `Menu`, `FoodTasting`, `BeoDocument`,
  `MakeupSubject`, `MakeupTrial`, `Vehicle`, `TransportDetail`, `TraySet`,
  `TrayDelivery`, `InternalTask`, `VendorTemplate`.
- **Giao diện**: `assign_crew`, `check_shift_limits`, `handover_garment`,
  `inspect_return`, `publish_gallery`, `approve_retouch`,
  `confirm_table_counts`, `generate_beo`, `import_vendor_data`.
- **Sự kiện**: `CrewAssigned`, `CrewDeclined`, `GarmentReturned`,
  `GalleryPublished`, `SelectionCompleted`, `DeliveryCompleted`,
  `TableCountsConfirmed`.
- **Phụ thuộc**: `organization`, `booking` (tài nguyên/đặt chỗ), `media`,
  `payments` (ký quỹ, lương đầu vào), `notification`.
- **Ghi chú ranh giới**: module này lớn nhất; khi code, tách thư mục con theo
  miền con (crm, staff, inventory, studio, venue, services) nhưng giữ một
  module logic cho tới khi có ADR tách. Tài nguyên đặt chỗ (váy/xe/sảnh/
  người) đăng ký vào `booking.Resource`, không tự giữ lịch riêng.

## 14. `platform-admin` — Quản trị nền tảng (43, 51, 71, 95–98, 112)

- **Trách nhiệm**: xác minh nhà cung cấp/huy hiệu tin cậy, kiểm duyệt nội
  dung/ảnh/đánh giá/báo cáo vi phạm, tranh chấp/khiếu nại/phân xử, gói thuê
  bao và quảng cáo nổi bật gắn nhãn, chương trình đối tác/affiliate, chiến
  dịch coupon toàn nền tảng, chống gian lận/rủi ro, báo cáo điều hành, phân
  tích thị trường ẩn danh (104), concierge (106).
- **Thực thể**: `VendorVerification`, `ModerationCase`, `DisputeCase`,
  `PartnerAgreement`, `ReferralCode`, `ReferralAttribution`,
  `SponsoredPlacement`, `FraudSignal`, `PlatformCampaign`.
- **Giao diện**: `verify_vendor`, `moderate_content`, `resolve_dispute`,
  `attribute_referral`, `flag_fraud_signal`.
- **Sự kiện**: `VendorVerified`, `VendorBadgeRevoked`, `DisputeResolved`,
  `ReferralAttributed`.
- **Phụ thuộc**: mọi module qua giao diện công khai; mọi hành động ghi
  `audit`. `PLATFORM_SUPPORT` chỉ đọc/tra cứu và xử lý theo quy trình, không
  sửa tiền/lịch trực tiếp (xem
  [rbac-permission-matrix](../04-security-privacy/rbac-permission-matrix.md)).

## 15. `integrations` — Cổng tích hợp ngoài (61, 62, 66, 99–103)

- **Trách nhiệm**: adapter cho ngân hàng/VietQR đối soát, Zalo OA, email/SMS/
  push, bản đồ/chỉ đường, ký số/timestamp, hóa đơn điện tử, kế toán, lịch
  Google/Apple, AI, API công khai + webhook cho nhà cung cấp. Mỗi adapter có
  đường dự phòng thủ công và xử lý lỗi/timeout/chống trùng riêng.
- **Thực thể**: `IntegrationConnection`, `WebhookDelivery`, `ApiKey`,
  `ExternalSyncState`.
- **Giao diện**: trait theo loại (`BankGateway`, `MessageGateway`,
  `ESignGateway`, `EInvoiceGateway`, `AiGateway`…), `verify_webhook_signature`,
  `deliver_webhook`.
- **Sự kiện**: `IntegrationFailed`, `WebhookDeliveryFailed`.
- **Phụ thuộc**: cấu hình/bí mật môi trường; không chứa quy tắc nghiệp vụ —
  quyết định nghiệp vụ nằm ở module gọi. Chi tiết:
  [external-integrations](external-integrations.md).

## 16. Luồng xuyên module tiêu biểu

**RFQ → booking xác nhận**: `marketplace` tạo `QuoteRequest` → nhà cung cấp
báo giá qua `contracts` (phiên bản) → cặp đôi duyệt → `booking` tạo hold giữ
tài nguyên → `contracts` sinh hợp đồng, hai bên ký → `payments` tạo lịch
thanh toán + VietQR khoản cọc → tiền về khớp mã/số tiền → `payments` phát
`PaymentMatched` → `booking` xác nhận chính thức, `vendor-operations` sinh
việc chuẩn bị/phân công, `notification` nhắc các hạn, `wedding-planning` cập
nhật ngân sách/hạng mục. Hủy/hoàn đi ngược: `booking` tính chính sách,
`payments` hoàn tiền + clawback hoa hồng, `contracts` phụ lục/thanh lý.

**RSVP → số bàn → BEO**: `guests` nhận RSVP theo lễ → phát
`GuestCountChanged` → cặp đôi chốt kịch bản bàn → gửi nhà hàng →
`vendor-operations` xác nhận số bàn bảo đảm/dự phòng, sinh BEO → phát sinh
tại tiệc ghi ở `booking`/`vendor-operations` → `payments` quyết toán.

Kiểm thử ranh giới module và luồng xuyên module nằm trong
[test-plan](../05-quality-process/test-plan.md); vận hành/onboarding nhà
cung cấp ở
[vendor-onboarding](../06-operations-customers/vendor-onboarding.md).
