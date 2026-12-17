# Mô Hình Dữ Liệu — Wedding Hub

> Phiên bản 1.0.0 · Thiết kế đích. Kiến trúc: [architecture](architecture.md);
> module: [module-detail](module-detail.md); quy tắc CSDL:
> [database-rules](database-rules.md); quy tắc tính toán:
> [platform-rules](platform-rules.md); tính năng đánh số theo
> [feature-catalog](../01-product/feature-catalog.md); thuật ngữ:
> [glossary](../01-product/glossary.md).

## 1. Quy ước đặt tên và kiểu dữ liệu

- Thực thể miền: PascalCase tiếng Anh (`WeddingProject`, `ResourceReservation`).
  Bảng: snake_case số nhiều (`wedding_projects`, `resource_reservations`).
  Cột: snake_case; khóa ngoại `<entity>_id`; JSON API camelCase (xem
  [api-specification](api-specification.md)).
- Khóa chính `uuid` (sinh phía ứng dụng hoặc `gen_random_uuid()`), trừ bảng
  danh mục ổn định có thể dùng khóa tự nhiên kèm mã slug.
- Tiền: `bigint` số nguyên VND, cột hậu tố `_vnd` khi cần phân biệt
  (`total_vnd`). Tỷ lệ: `integer` basis point (`commission_rate_bp`, 800 =
  8%). Số lượng đo lường (km, giờ phát sinh) dùng `numeric(10,2)` ở trường
  riêng, không dùng cho tiền.
- Thời điểm: `timestamptz` lưu UTC, hiển thị Asia/Saigon. Ngày thuần: `date`.
  Khoảng đặt chỗ dùng `tstzrange` sinh từ `start_at`/`end_at` gồm buffer để
  đặt exclusion constraint.
- Mọi bảng nghiệp vụ có `created_at`, `updated_at`, `created_by`,
  `updated_by`; bảng cần xóa mềm có `deleted_at`, `deleted_by`. Chi tiết ở
  [database-rules](database-rules.md).
- Trạng thái lưu dạng text có `CHECK` theo danh sách đóng của máy trạng thái,
  hoặc enum PostgreSQL khi danh sách ổn định; không lưu trạng thái tự do.

## 2. Phạm vi tenant: tổ chức nhà cung cấp vs dự án cưới

Hai phạm vi cách ly khác nhau, không trộn:

| Phạm vi | Gốc | Khóa phạm vi trên bảng con | Ai truy cập |
|---|---|---|---|
| Tenant nhà cung cấp | `organizations` | `organization_id` (bắt buộc) | Thành viên tổ chức theo vai trò; quản trị nền tảng qua use case riêng |
| Dự án cưới cặp đôi | `wedding_projects` | `wedding_project_id` (bắt buộc) | `COUPLE_OWNER`, `FAMILY_MEMBER` theo quyền phần; khách mời qua token phạm vi |
| Nền tảng | — | không khóa tenant, chỉ vai trò nền tảng | `PLATFORM_ADMIN/SUPPORT`, taxonomy, cẩm nang, cấu hình |

Booking là điểm giao hai phạm vi: thuộc một `organization_id` (nhà cung cấp
thực hiện) và tùy chọn nối `wedding_project_id` + `wedding_event_id` (khi cặp
đôi đặt qua nền tảng) hoặc khách lẻ do nhà cung cấp tự nhập (CRM). Cặp đôi chỉ
thấy booking của dự án mình; nhà cung cấp chỉ thấy booking của tổ chức mình;
không bên nào suy ra dữ liệu riêng của bên kia (sổ mừng, lương, giá vốn).

## 3. Thực thể theo nhóm

### 3.1. Tài khoản, tổ chức, phân quyền (4–8)

| Bảng | Trường chính | Quan hệ/ghi chú |
|---|---|---|
| `users` | `email`, `phone`, `full_name`, `status`, `email_verified_at`, `phone_verified_at` | Một tài khoản nhiều vai |
| `user_credentials` | `user_id`, `password_hash`, `password_changed_at` | Tách khỏi hồ sơ |
| `refresh_tokens` | `user_id`, `device_id`, `token_hash`, `expires_at`, `revoked_at`, `rotated_from_id` | Rotation + thu hồi theo thiết bị (5) |
| `organizations` | `name`, `slug`, `legal_name`, `tax_code`, `status`, `verification_status` | Tenant nhà cung cấp (7, 43) |
| `branches` | `organization_id`, `name`, `address`, `province_id`, `district_id`, `is_head_office` | Nhiều chi nhánh/thương hiệu (93) |
| `memberships` | `user_id`, `organization_id`, `branch_id` (nullable), `role`, `status` | Vai trò trong tổ chức; duy nhất (user, org) đang hoạt động |
| `service_categories` | `parent_id`, `slug`, `name_vi`, `sort_order`, `is_active` | Taxonomy chuẩn (8) |
| `provinces`, `districts` | `code`, `name_vi`, `province_id` | Địa bàn chuẩn (8) |
| `scoped_access_tokens` | `purpose` (rsvp/gallery/checkin), `scope_type`, `scope_id`, `token_hash`, `expires_at`, `revoked_at` | Token khách mời/gallery, chỉ lưu hash |
| `audit_logs` | `actor_user_id`, `actor_role`, `organization_id`, `wedding_project_id`, `action`, `target_type`, `target_id`, `before_json`, `after_json`, `reason`, `ip`, `created_at` | Chỉ thêm, không sửa/xóa (11) |

### 3.2. Kế hoạch cặp đôi (15–18, 25–27, 31, 33, 34)

| Bảng | Trường chính | Ghi chú |
|---|---|---|
| `wedding_projects` | `owner_user_id`, `partner_names`, `wedding_date`, `wedding_date_lunar`, `date_status` (tentative/confirmed), `province_id`, `total_budget_vnd`, `style_notes`, `status` | Gốc phạm vi cặp đôi |
| `couple_members` | `wedding_project_id`, `user_id`, `role` (COUPLE_OWNER/FAMILY_MEMBER), `side` (groom/bride/shared), `permissions_json`, `status` | Quyền theo phần: khách/việc/ngân sách/sổ mừng (16) |
| `wedding_events` | `wedding_project_id`, `event_type` (dam_ngo/an_hoi/gia_tien/ruoc_dau/tiec_nha_gai/tiec_nha_trai/bao_hy/lai_mat/other), `starts_at`, `event_date`, `event_date_lunar`, `venue_name`, `address`, `expected_guests`, `status` | Mỗi lễ riêng ngày/giờ/địa điểm (15) |
| `checklist_templates`, `checklist_template_items` | `region`, `religion`, `scale`, `title`, `offset_days_before_event`, `event_type`, `depends_on` | Mẫu theo vùng/miền/tôn giáo/quy mô (17) |
| `checklist_items` | `wedding_project_id`, `wedding_event_id`, `title`, `due_at`, `assignee_member_id`, `status`, `booking_id` (nullable) | Hạn tự dời khi đổi ngày lễ |
| `budget_categories` | `wedding_project_id`, `category_id`, `name`, `planned_vnd`, `payer_side` | Bên chi trả nhà trai/nhà gái/cặp đôi/chung (18) |
| `budget_entries` | `budget_category_id`, `kind` (estimate/quote/contracted/paid/extra), `amount_vnd`, `booking_id`, `note` | Dự toán→báo giá→đã ký→đã trả→còn nợ suy ra |
| `run_of_shows`, `run_of_show_cues` | `wedding_event_id`, `starts_at`, `title`, `owner_name`, `cue_notes`, `fallback_notes`, `sort_order` | Kịch bản theo phút (25) |
| `wedding_documents` | `wedding_project_id`, `kind`, `file_asset_id`, `visibility` | Giấy tờ/hợp đồng/hóa đơn (26) |
| `moodboard_items`, `planning_decisions` | `wedding_project_id`, `file_asset_id`, `color_hex`, `note`, `decided_by`, `decided_at` | Ý tưởng + nhật ký quyết định (27) |

### 3.3. Khách mời, thiệp, bàn tiệc, sổ mừng (19–24, 29, 30, 32)

| Bảng | Trường chính | Ghi chú |
|---|---|---|
| `guest_households` | `wedding_project_id`, `display_name`, `side`, `relationship`, `priority`, `phone`, `address`, `expected_count`, `children_count`, `dietary_notes`, `note` | Một hộ một thiệp (19) |
| `guests` | `guest_household_id`, `full_name`, `is_primary`, `dietary`, `allergy_notes` | Cá nhân trong hộ khi cần |
| `guest_event_invitations` | `guest_household_id`, `wedding_event_id`, `invited_count`, `rsvp_status`, `confirmed_count`, `confirmed_children`, `responded_at`, `response_note` | RSVP theo từng lễ (22); duy nhất (hộ, lễ) |
| `wedding_websites` | `wedding_project_id`, `slug`, `template_key`, `content_json`, `gift_qr_enabled`, `is_published`, `locale` | Thiệp/website cưới (21, 107) |
| `invitation_links` | `guest_household_id`, `scoped_access_token_id`, `sent_via`, `sent_at`, `first_viewed_at` | Link riêng từng hộ, thu hồi được |
| `table_plans` | `wedding_project_id`, `wedding_event_id`, `scenario` (expected/guaranteed/reserve), `status` | Kịch bản số bàn (23) |
| `banquet_tables` | `table_plan_id`, `label`, `capacity`, `position_x`, `position_y`, `zone` | Bàn và sức chứa |
| `table_assignments` | `banquet_table_id`, `guest_household_id`, `seat_count` | Duy nhất hộ trong một kịch bản (trừ tách hộ tường minh) |
| `gift_records` | `wedding_project_id`, `guest_household_id`, `side`, `kind` (cash/gold/gift), `amount_vnd`, `description`, `received_at`, `visibility` | Sổ mừng riêng tư, ẩn mặc định (24) |
| `guest_check_ins` | `guest_household_id`, `wedding_event_id`, `checked_in_at`, `checked_in_by`, `source` (qr/manual/offline_sync) | Check-in ngày cưới (29) |
| `guest_photos`, `guestbook_entries` | `wedding_project_id`, `file_asset_id`, `guest_name`, `moderation_status` | Album khách + lưu bút, duyệt trước khi hiện (30) |

### 3.4. Marketplace (35–52)

| Bảng | Trường chính | Ghi chú |
|---|---|---|
| `vendor_profiles` | `organization_id`, `slug`, `display_name`, `description`, `service_area_json`, `price_from_vnd`, `cancellation_summary`, `is_published`, `rating_avg`, `rating_count` | Storefront (35); rating là cột tổng hợp cập nhật từ đánh giá đã duyệt |
| `vendor_categories` | `organization_id`, `category_id`, `is_primary` | Tổ chức thuộc nhiều danh mục |
| `service_packages` | `organization_id`, `branch_id`, `category_id`, `name`, `description`, `price_from_vnd`, `conditions_json`, `is_published` | Gói dịch vụ (36) |
| `package_items` | `service_package_id`, `name`, `included`, `quantity`, `unit`, `unit_price_vnd`, `sort_order` | Gồm/không gồm tường minh |
| `price_rules` | `organization_id`, `service_package_id`, `rule_type` (season/weekday/lead_time/quantity), `condition_json`, `adjustment_bp`, `adjustment_vnd`, `valid_from`, `valid_to` | Giá theo mùa/ngày/số lượng (36, 45) |
| `quote_requests` | `wedding_project_id`, `category_id`, `event_date`, `province_id`, `guest_count`, `budget_min_vnd`, `budget_max_vnd`, `requirements`, `status` | RFQ chuẩn hóa (39) |
| `quote_request_recipients` | `quote_request_id`, `organization_id`, `lead_id`, `status`, `responded_at` | Gửi một/nhiều nhà cung cấp, chống trùng lead |
| `message_threads`, `messages` | `organization_id`, `wedding_project_id`, `lead_id`, `booking_id`, `sender_user_id`, `body`, `file_asset_id`, `read_at` | Nhắn tin gắn lead/booking (41) |
| `reviews` | `booking_id`, `organization_id`, `wedding_project_id`, `rating`, `body`, `vendor_reply`, `moderation_status` | Chỉ booking hoàn thành; duy nhất theo booking (42) |
| `promotions`, `coupons` | `owner_type` (platform/organization), `organization_id`, `code`, `discount_type`, `discount_bp`, `discount_vnd`, `max_discount_vnd`, `min_order_vnd`, `scope_json`, `valid_from`, `valid_to`, `total_limit`, `per_user_limit`, `cost_bearer` | Ai chịu chi phí giảm (44, 98) |
| `coupon_redemptions` | `coupon_id`, `booking_id`, `user_id`, `discount_vnd`, `redeemed_at`, `reversed_at` | Lượt dùng + đảo ngược khi hủy |
| `favorite_lists`, `favorite_items` | `wedding_project_id`, `organization_id`, `note`, `share_token_id` | Yêu thích/shortlist chia sẻ chỉ xem (47) |
| `freelancer_profiles` | `user_id`, `organization_id` (tổ chức một người), `category_id`, `bio`, `service_area_json`, `is_published` | Nhân sự tự do (48) |
| `guide_articles` | `slug`, `title`, `body`, `category_id`, `event_type`, `is_published` | Cẩm nang (52) |
| `combo_offers`, `combo_offer_items` | `name`, `organization_id` (đơn vị đứng đầu), `service_package_id`, `revenue_share_bp` | Combo liên kết, chia doanh thu rõ (46) |

### 3.5. Tài nguyên, đặt chỗ, booking (53–57, 64, 65, 69, 70)

| Bảng | Trường chính | Ghi chú |
|---|---|---|
| `resources` | `organization_id`, `branch_id`, `resource_type` (person/hall/studio_room/fitting_room/garment/vehicle/equipment/decor_item/tray_shell/team), `name`, `capacity`, `is_exclusive`, `default_buffer_before_minutes`, `default_buffer_after_minutes`, `status`, `ref_type`, `ref_id` | Mọi thứ bán được quy về tài nguyên; `ref` trỏ hồ sơ chi tiết (váy/xe/sảnh/người) |
| `availability_rules` | `resource_id`, `weekday`, `starts_at_time`, `ends_at_time`, `valid_from`, `valid_to` | Giờ phục vụ thường lệ (53) |
| `blackout_periods` | `resource_id`, `starts_at`, `ends_at`, `reason`, `kind` (leave/maintenance/private) | Nghỉ/bảo trì/khóa lịch |
| `holds` | `organization_id`, `wedding_project_id`, `quote_id`, `status` (active/converted/expired/released), `expires_at`, `extended_count` | Giữ lịch tạm có hạn (54) |
| `resource_reservations` | `organization_id`, `resource_id`, `booking_id` (nullable), `hold_id` (nullable), `starts_at`, `ends_at`, `buffer_before_minutes`, `buffer_after_minutes`, `occupied_range` (tstzrange sinh), `quantity`, `status` (held/confirmed/released/cancelled), `location` | Lõi chống trùng; xem mục 5 |
| `bookings` | `organization_id`, `branch_id`, `wedding_project_id`, `wedding_event_id`, `customer_name`, `customer_phone`, `category_id`, `event_date`, `location`, `total_vnd`, `discount_vnd`, `tax_vnd`, `commercial_status`, `schedule_status`, `payment_status`, `production_status`, `settlement_status`, `source` (marketplace/crm/partner), `lead_id`, `quote_id`, `contract_id` | Máy trạng thái tách khía cạnh, mục 6 |
| `booking_items` | `booking_id`, `service_package_id`, `name_snapshot`, `quantity`, `unit`, `unit_price_vnd`, `line_total_vnd`, `included_json`, `price_snapshot_json` | Chụp giá tại thời điểm đặt, sửa bảng giá không đổi đơn |
| `booking_change_requests` | `booking_id`, `kind` (reschedule/item_change/cancel), `requested_by`, `payload_json`, `price_delta_vnd`, `status`, `decided_by`, `decided_at` | Đổi/hủy có duyệt + chênh lệch (64, 65) |
| `waitlist_entries` | `organization_id`, `resource_id`, `service_package_id`, `desired_date`, `wedding_project_id`, `contact_phone`, `position`, `status`, `notified_at` | Danh sách chờ theo thứ tự đăng ký (69) |
| `onsite_extras` | `booking_id`, `name`, `quantity`, `unit_price_vnd`, `total_vnd`, `confirmed_by_name`, `confirmed_via` (signature/otp/photo), `confirmed_at` | Phát sinh tại sự kiện (70, 86) |

### 3.6. Báo giá, hợp đồng (58, 59, 72)

| Bảng | Trường chính | Ghi chú |
|---|---|---|
| `quotes` | `organization_id`, `quote_request_id`, `lead_id`, `wedding_project_id`, `current_version_id`, `status` (draft/sent/approved/expired/rejected) | Đầu báo giá |
| `quote_versions` | `quote_id`, `version_no`, `valid_until`, `subtotal_vnd`, `discount_vnd`, `tax_vnd`, `total_vnd`, `terms_json`, `created_by`, `approved_by`, `approved_at` | Bất biến sau khi gửi/duyệt; sửa = bản mới |
| `quote_lines` | `quote_version_id`, `name`, `included`, `quantity`, `unit`, `unit_price_vnd`, `line_total_vnd` | Hạng mục cùng cấu trúc để so sánh (40) |
| `contract_templates` | `organization_id` (nullable = mẫu nền tảng), `category_id`, `version_no`, `body_template`, `variables_json`, `is_active` | Mẫu có phiên bản (92) |
| `contracts` | `booking_id`, `organization_id`, `wedding_project_id`, `template_id`, `content_snapshot`, `content_hash`, `pdf_file_asset_id`, `status` (draft/sent/partially_signed/signed/terminated), `signed_at` | Bất biến sau ký (59) |
| `contract_appendices` | `contract_id`, `appendix_no`, `change_summary`, `content_snapshot`, `content_hash`, `status`, `signed_at` | Phụ lục đổi ngày/số bàn/giá |
| `signature_evidence` | `contract_id`/`appendix_id`, `signer_user_id`, `signer_role`, `method` (otp/click/digital_certificate/wet_scan), `ip`, `device_info`, `viewed_at`, `signed_at`, `certificate_ref` | Bằng chứng xem/ký |
| `settlement_documents` | `booking_id`, `kind` (receipt/confirmation/liquidation), `file_asset_id`, `issued_at` | Biên nhận/thanh lý (72) |

### 3.7. Thanh toán, đối soát, hoa hồng, sổ cái (60–63, 65–68)

| Bảng | Trường chính | Ghi chú |
|---|---|---|
| `payment_schedules` | `booking_id`, `organization_id`, `status` | Lịch thanh toán của booking |
| `receivables` | `payment_schedule_id`, `booking_id`, `kind` (deposit/prepayment/installment/settlement/security_deposit/platform_fee/subscription), `amount_vnd`, `due_at`, `status` (pending/partially_paid/paid/overdue/waived/refunded), `paid_vnd`, `reconciliation_code` (duy nhất), `payee_type` (organization/platform), `payee_organization_id` | Mỗi khoản thu một mã đối soát + VietQR riêng (60–63) |
| `bank_transactions` | `provider`, `provider_txn_id` (duy nhất theo provider), `bank_account_ref`, `amount_vnd`, `transfer_content`, `occurred_at`, `raw_payload_json`, `match_status` | Giao dịch gốc, chống xử lý trùng webhook (62) |
| `payment_transactions` | `receivable_id`, `bank_transaction_id` (nullable), `amount_vnd`, `method` (bank_transfer/cash/manual), `confirmed_by`, `confirm_reason`, `status` | Xác nhận tay bắt buộc lý do + audit |
| `reconciliation_cases` | `bank_transaction_id`, `reason` (amount_mismatch/code_not_found/duplicate/combined), `status`, `assigned_to`, `resolved_by`, `resolution_note` | Hàng đợi chưa khớp (62) |
| `refunds` | `booking_id`, `receivable_id`, `amount_vnd`, `reason`, `policy_snapshot_json`, `status` (requested/approved/processing/completed/rejected), `bank_account_snapshot`, `completed_at` | Hoàn theo chính sách tại thời điểm hủy (65) |
| `credit_balances`, `credit_entries` | `wedding_project_id`/`user_id`, `organization_id`, `amount_vnd`, `expires_at`, `kind` (grant/use/expire/reverse) | Bảo lưu credit khi hủy/đổi (65) |
| `invoices` | `organization_id`, `booking_id`, `receivable_id`, `kind` (sale/adjustment/replacement), `invoice_no`, `buyer_name`, `buyer_tax_code`, `buyer_address`, `buyer_email`, `subtotal_vnd`, `tax_vnd`, `total_vnd`, `provider`, `lookup_url`, `issued_at`, `status` | Hóa đơn điện tử/chứng từ (66) |
| `commission_entries` | `booking_id`, `beneficiary_type` (platform/partner/sales_staff), `beneficiary_id`, `organization_id`, `base_vnd`, `rate_bp`, `amount_vnd`, `status` (accrued/eligible/payable/paid/clawed_back), `eligible_at`, `clawback_of_id` | Ghi nhận + clawback (67) |
| `payout_batches`, `payout_items` | `period_start`, `period_end`, `beneficiary_type`, `beneficiary_id`, `total_vnd`, `status`, `bank_account_snapshot`, `paid_at`, `evidence_file_asset_id` | Đối soát/chi trả theo kỳ, ngưỡng tối thiểu (68) |
| `ledger_entries` | `organization_id` (nullable cho nền tảng), `booking_id`, `receivable_id`, `entry_type` (receivable_created/payment_received/refund_paid/commission_accrued/commission_clawback/payout_paid/credit_granted/credit_used/fee_charged), `amount_vnd` (có dấu), `currency` = VND, `idempotency_key` (duy nhất), `reversal_of_id`, `created_at` | Sổ cái chỉ thêm; sửa sai bằng bút toán đảo |

### 3.8. Vận hành nhà cung cấp (73–94)

| Bảng | Trường chính | Ghi chú |
|---|---|---|
| `crm_leads` | `organization_id`, `source`, `customer_name`, `phone`, `wedding_date`, `budget_vnd`, `category_id`, `status`, `assigned_staff_id`, `lost_reason`, `quote_request_id`, `booking_id` | Pipeline CRM, chống tranh nguồn (73) |
| `staff_profiles` | `organization_id`, `user_id`, `employment_type` (staff/freelancer), `skills_json`, `service_area_json`, `max_shifts_per_day`, `min_rest_hours`, `status` | Một người nhiều vai/kỹ năng (75) |
| `crew_assignments` | `booking_id`, `staff_profile_id`, `role_in_booking`, `resource_reservation_id`, `status` (invited/confirmed/declined/replaced/completed/absent), `is_named` (đích danh), `responded_at` | Mời–xác nhận–thay thế (76) |
| `shifts`, `leave_requests`, `attendances` | `staff_profile_id`, `starts_at`, `ends_at`, `kind`, `check_in_at`, `check_out_at`, `overtime_minutes`, `allowance_vnd` | Ca/nghỉ/chấm công (77) |
| `compensation_rules` | `organization_id`, `staff_profile_id`/`role`, `kind` (fixed/per_shift/per_product/percent_revenue), `amount_vnd`, `rate_bp`, `valid_from`, `valid_to` | Khoán/hoa hồng theo thời gian hiệu lực (78) |
| `payroll_periods`, `payslips`, `payslip_lines` | `organization_id`, `period_start`, `period_end`, `status` (open/locked/paid), `staff_profile_id`, `gross_vnd`, `deduction_vnd`, `net_vnd`, `line_kind`, `booking_id`, `amount_vnd` | Kỳ lương khóa không sửa, điều chỉnh kỳ sau (78) |
| `garment_units` | `organization_id`, `branch_id`, `serial` (duy nhất trong tổ chức), `product_name`, `size`, `color`, `measurements_json`, `rental_price_vnd`, `replacement_value_vnd`, `status` (available/reserved/fitting/cleaning/repair/retired), `resource_id` | Từng chiếc vật lý (79) |
| `fitting_appointments`, `alteration_jobs` | `garment_unit_id`, `booking_id`, `scheduled_at`, `measurements_json`, `heel_height_cm`, `alteration_notes`, `status`, `due_at` | Fitting/sửa size (80) |
| `garment_handovers`, `garment_inspections`, `cleaning_jobs` | `garment_unit_id`, `booking_id`, `kind` (handover/return), `photo_file_ids`, `checklist_json`, `damage_notes`, `deduction_vnd`, `security_deposit_receivable_id`, `status` | Bàn giao/kiểm tra/giặt/ký quỹ (80) |
| `equipment_units` | `organization_id`, `branch_id`, `serial`, `name`, `category`, `status`, `resource_id`, `maintenance_due_at` | Thiết bị/decor/vỏ tráp (81, 89) |
| `photo_sessions` | `booking_id`, `scheduled_at`, `location`, `shot_list_json`, `ingest_status`, `backup_status`, `checksum_manifest`, `selection_due_at` | Buổi chụp + sao lưu (82) |
| `photo_galleries`, `photo_assets` | `booking_id`, `scoped_access_token_id`, `expires_at`, `file_asset_id`, `preview_file_asset_id`, `sort_order`, `is_selected`, `selection_kind` (retouch/album/print), `comment` | Gallery proofing (83) |
| `retouch_jobs`, `retouch_revisions` | `photo_asset_id`, `assigned_staff_id`, `round_no`, `status`, `feedback`, `result_file_asset_id`, `approved_at`, `approved_by` | Retouch nhiều vòng (84) |
| `album_designs`, `print_orders`, `deliveries` | `booking_id`, `version_no`, `proof_file_asset_id`, `approved_at`, `printer_name`, `status`, `delivery_kind` (file/physical), `download_expires_at`, `retention_until` | Album/in/giao/lưu trữ (84) |
| `halls` | `organization_id`, `branch_id`, `name`, `min_tables`, `max_tables`, `layout_json`, `resource_id` | Sảnh và sức chứa (85) |
| `banquet_details` | `booking_id`, `hall_id`, `shift_label`, `expected_tables`, `guaranteed_tables`, `reserve_tables`, `actual_tables`, `guests_per_table`, `menu_id`, `table_count_deadline_at`, `guest_count_snapshot_json` | Bốn loại số bàn tách rõ (85) |
| `menus`, `menu_items`, `food_tastings` | `organization_id`, `name`, `price_per_table_vnd`, `items_json`, `tasting_at`, `feedback`, `status` | Thực đơn/thử món (85) |
| `beo_documents` | `booking_id`, `version_no`, `content_json`, `hall_layout_file_asset_id`, `status`, `confirmed_at` | Phiếu vận hành tiệc (86) |
| `makeup_subjects`, `makeup_trials` | `booking_id`, `subject_name`, `subject_role` (bride/groom/mother/bridesmaid/guest), `service_name`, `finish_by_at`, `allergy_notes`, `trial_at`, `look_profile_json`, `trial_photo_file_ids`, `status` | Mỗi khuôn mặt một dịch vụ (87) |
| `vehicles`, `transport_details` | `organization_id`, `plate_no`, `model`, `color`, `resource_id`, `booking_id`, `route_json`, `driver_staff_id`, `included_hours`, `included_km`, `extra_hours`, `extra_km` | Xe + tài xế lịch tách riêng (88) |
| `tray_sets`, `tray_items`, `tray_deliveries` | `booking_id`, `region_style`, `items_json`, `shell_unit_ids`, `deliver_at`, `collect_at`, `acceptance_photo_file_ids`, `team_size`, `status` | Bộ tráp/giao nhận/thu hồi vỏ (89) |
| `internal_tasks` | `organization_id`, `booking_id`, `title`, `assignee_staff_id`, `due_at`, `status`, `handover_from_id` | Việc nội bộ/bàn giao (90) |
| `vendor_templates` | `organization_id`, `kind` (quote/contract/script/checklist), `version_no`, `body_template`, `variables_json` | Mẫu riêng nhà cung cấp (92) |
| `resource_transfers` | `resource_id`, `from_branch_id`, `to_branch_id`, `scheduled_at`, `responsible_staff_id`, `status` | Chuyển tài nguyên giữa chi nhánh (93) |

### 3.9. Nền tảng, đối tác, thông báo, tích hợp (10, 43, 51, 71, 95–112)

| Bảng | Trường chính | Ghi chú |
|---|---|---|
| `vendor_verifications` | `organization_id`, `kind` (legal/address/portfolio), `evidence_file_ids`, `status`, `reviewed_by`, `reviewed_at`, `badge_revoked_reason` | Xác minh/huy hiệu (43) |
| `moderation_cases` | `target_type`, `target_id`, `reporter_user_id`, `reason`, `status`, `action_taken`, `handled_by` | Kiểm duyệt/báo cáo (51) |
| `dispute_cases` | `booking_id`, `opened_by`, `kind`, `evidence_file_ids`, `status`, `deadline_at`, `resolution`, `compensation_vnd` | Tranh chấp/phân xử (71) |
| `subscription_plans`, `organization_subscriptions` | `name`, `price_vnd`, `limits_json`, `organization_id`, `plan_id`, `status`, `current_period_end` | Gói SaaS + giới hạn thật (95) |
| `sponsored_placements` | `organization_id`, `placement`, `starts_at`, `ends_at`, `label` = sponsored | Quảng cáo gắn nhãn (96) |
| `partner_agreements`, `referral_codes`, `referral_attributions` | `partner_user_id`, `rate_bp`, `code`, `attribution_window_days`, `booking_id`, `source` (link/code/qr/manual), `status`, `commission_entry_id` | Đối tác/affiliate, chống tự giới thiệu (97) |
| `fraud_signals` | `signal_type`, `target_type`, `target_id`, `score`, `status`, `handled_by` | Chống gian lận (112) |
| `notifications`, `notification_deliveries`, `notification_templates`, `reminder_schedules` | `recipient_user_id`, `channel`, `template_key`, `payload_json`, `status`, `sent_at`, `due_at`, `scope_type`, `scope_id` | Thông báo/nhắc hạn (10, 28) |
| `consent_records` | `user_id`/`guest_household_id`, `purpose`, `granted`, `granted_at`, `revoked_at`, `source` | Đồng ý theo mục đích, tách marketing/ảnh quảng cáo |
| `file_assets`, `file_variants`, `file_access_grants` | `owner_scope_type`, `owner_scope_id`, `storage_key`, `content_type`, `size_bytes`, `checksum`, `variant_kind`, `expires_at`, `retention_until` | Media/file (9, 83, 84) |
| `integration_connections`, `webhook_deliveries`, `api_keys` | `organization_id`, `provider`, `status`, `config_json` (không chứa bí mật thô), `event_type`, `attempt_count`, `key_hash`, `scopes_json` | Tích hợp/API/webhook (102, 103) |
| `outbox_events` | `aggregate_type`, `aggregate_id`, `event_type`, `payload_json`, `published_at`, `attempt_count` | Sự kiện miền ghi cùng transaction |

## 4. Quan hệ chính

```text
Organization 1─n Branch, Membership, VendorProfile, ServicePackage,
                 Resource, Booking, CrmLead, StaffProfile, GarmentUnit, Hall
User n─n Organization (Membership); User 1─n WeddingProject (owner)
WeddingProject 1─n WeddingEvent, CoupleMember, GuestHousehold,
                   ChecklistItem, BudgetCategory, GiftRecord
GuestHousehold n─n WeddingEvent (GuestEventInvitation + RSVP)
QuoteRequest 1─n QuoteRequestRecipient n─1 Organization; Lead → Quote
Quote 1─n QuoteVersion 1─n QuoteLine; QuoteVersion duyệt → Booking + Contract
Booking 1─n BookingItem, ResourceReservation, Receivable (qua PaymentSchedule),
            CrewAssignment, OnsiteExtra, CommissionEntry, LedgerEntry
Resource 1─n ResourceReservation n─1 Booking/Hold
Contract 1─n ContractAppendix, SignatureEvidence
Receivable 1─n PaymentTransaction n─1 BankTransaction; Refund, Invoice
Booking 1─1 BanquetDetail/PhotoSession (theo danh mục); 1─n MakeupSubject
GarmentUnit/EquipmentUnit/Hall/Vehicle/StaffProfile 1─1 Resource (đặt chỗ)
Partner → ReferralAttribution → Booking → CommissionEntry → PayoutItem
```

## 5. Mô hình đặt chỗ tài nguyên (reservation)

Đây là lõi chống trùng lịch (53–55). Mỗi lần giữ tài nguyên tạo một
`resource_reservations` với:

- `starts_at`/`ends_at`: khoảng phục vụ thật (giờ lễ, giờ chụp, ngày thuê váy).
- `buffer_before_minutes`: chuẩn bị/setup/di chuyển tới; `buffer_after_minutes`:
  vệ sinh/giặt ủi/kiểm tra/tháo dỡ/di chuyển tiếp. Buffer mặc định theo loại
  tài nguyên, ghi đè theo khoảng cách địa điểm khi phân công người/xe.
- `occupied_range = tstzrange(starts_at - buffer_before, ends_at + buffer_after)`.
- `quantity`: số đơn vị chiếm dụng với tài nguyên có sức chứa (đội phục vụ,
  bàn ghế, thiết bị số lượng); tài nguyên độc quyền `quantity = 1`,
  `capacity = 1`.
- `status`: `held` (từ hold), `confirmed`, `released`, `cancelled`. Chỉ
  `held` còn hạn và `confirmed` chặn đặt chỗ khác.

Chống trùng hai lớp:

1. **Tài nguyên độc quyền** (người đích danh, sảnh/ca, phòng, chiếc váy, xe):
   exclusion constraint PostgreSQL trên (`resource_id`, `occupied_range`)
   với điều kiện trạng thái đang chặn — hai transaction đồng thời không thể
   cùng chèn khoảng chồng lấn; bên thua nhận lỗi ánh xạ `RESOURCE_CONFLICT`.
2. **Tài nguyên sức chứa**: khóa hàng tài nguyên (`SELECT … FOR UPDATE`)
   trong transaction, cộng `quantity` các đặt chỗ chồng lấn, từ chối nếu
   vượt `capacity` (`CAPACITY_EXCEEDED`).

Hold hết hạn: job nền chuyển `holds.status = expired`, đặt chỗ `held` →
`released`, phát `HoldExpired`, kích hoạt danh sách chờ (69). Xác nhận
booking chuyển đặt chỗ `held` → `confirmed` trong cùng transaction với điều
kiện cọc đã khớp (xem [platform-rules](platform-rules.md)). Đổi ngày: tạo
đặt chỗ mới kiểm tra xong mới nhả đặt chỗ cũ, trong một transaction (64).

Ví dụ buffer mặc định đề xuất (**Quyết định mở — cần chủ dự án chốt**, cấu
hình được theo tổ chức): makeup di chuyển 45 phút, váy giặt/kiểm tra 24 giờ
sau trả, xe vệ sinh/kết hoa 60 phút, decor setup theo khung venue cho phép,
studio phòng dọn/chuyển concept 30 phút.

## 6. Máy trạng thái

### 6.1. Booking — tách năm khía cạnh (57)

| Khía cạnh | Trạng thái | Chuyển chính |
|---|---|---|
| Thương mại `commercial_status` | `draft → quoted → contract_sent → signed → closed`; ngoại lệ `cancelled`, `disputed` | Duyệt báo giá, ký hợp đồng, thanh lý |
| Lịch `schedule_status` | `none → held → confirmed → in_progress → completed`; ngoại lệ `hold_expired`, `reschedule_requested`, `cancelled`, `no_show`, `vendor_cancelled` | Hold, cọc khớp, thực hiện |
| Thanh toán `payment_status` | `unpaid → partially_paid → paid → refunded/partially_refunded`; `overdue` là cờ suy ra từ hạn khoản thu | Đối soát từng khoản |
| Sản xuất `production_status` | `not_started → in_preparation → in_progress → delivered → accepted` | Phân công, fitting/thử, giao hàng |
| Quyết toán `settlement_status` | `open → settling → settled → closed`; ngoại lệ `disputed` | Phát sinh, hoàn ký quỹ, hóa đơn, thanh lý |

Không cho phép nhảy trạng thái ngoài bảng chuyển đổi định nghĩa trong domain;
mọi chuyển đổi ghi audit + sự kiện. Hủy booking là quy trình
(`cancel_requested → cancelled/refunding`) chứ không phải sửa một cột.

### 6.2. Thanh toán và khoản phải thu (60–63)

`receivables.status`: `pending → partially_paid → paid`; quá hạn suy ra
`due_at < now` khi chưa đủ; `waived` (miễn giảm có duyệt), `refunded`.
`bank_transactions.match_status`: `unmatched → matched | queued_manual |
ignored_duplicate`. Khớp tự động chỉ khi mã đối soát đúng **và** số tiền
khớp khoản còn thiếu (hoặc quy tắc gộp/thừa ở
[platform-rules](platform-rules.md)); ảnh chụp chuyển khoản không phải trạng
thái thanh toán.

### 6.3. Sản xuất studio/nhà hàng (82–86)

- Buổi chụp: `scheduled → shot → ingested → backed_up → gallery_published →
  selection_completed → retouching → album_design → printing → delivered →
  archived`. Hạn chọn ảnh và SLA giao hàng tính từ mốc khách hoàn thành chọn,
  không chỉ từ ngày chụp.
- Retouch từng ảnh: `queued → in_progress → awaiting_review →
  revision_requested → approved`.
- Tiệc/BEO: `draft → menu_confirmed → table_counts_confirmed → beo_issued →
  in_event → extras_confirmed → settled`. Số bàn bảo đảm khóa sau hạn chốt;
  thay đổi sau đó qua `booking_change_requests`.

### 6.4. Hoa hồng và chi trả (67, 68)

`commission_entries.status`: `accrued` (booking xác nhận) → `eligible` (đủ
điều kiện: thu đủ/hoàn thành/hết hạn hoàn theo thỏa thuận) → `payable` (vào
kỳ đối soát) → `paid`; hủy/hoàn tạo bút toán clawback đảo ngược, trạng thái
`clawed_back`. `payout_batches.status`: `open → approved → processing →
paid/failed`. Không chi trả hoa hồng chưa đủ điều kiện.

### 6.5. Lead, phân công, tồn kho

- CRM lead: `new → contacted → consulting → quoted → negotiating → won/lost`
  kèm `lost_reason` bắt buộc khi lost (73).
- Phân công ekip: `invited → confirmed/declined → replaced/completed/absent`
  (76); người đích danh bị thay phải có xác nhận của khách ghi trong booking.
- Chiếc váy: `available → reserved → fitting → rented_out → returned →
  cleaning/repair → available`; hư hỏng/mất chuyển `repair/retired` kèm khấu
  trừ ký quỹ có bằng chứng (79, 80).

## 7. Sổ cái và tính nhất quán tiền

- Mọi biến động tiền ghi `ledger_entries` chỉ thêm với `idempotency_key` duy
  nhất (ví dụ `payment:{bank_transaction_id}`, `refund:{refund_id}`,
  `commission:{booking_id}:{beneficiary}`); chạy lại job/webhook không tạo
  bút toán trùng.
- Số dư hiển thị (đã thu, còn nợ, hoa hồng chờ trả, credit) là tổng hợp từ
  khoản phải thu/bút toán, có cột tổng hợp đệm chỉ khi đo được nhu cầu và
  phải đối chiếu được về sổ cái.
- Nền tảng không mặc định giữ tiền hộ nhà cung cấp: khoản thu ghi rõ bên nhận
  (`payee_type`); phí/hoa hồng nền tảng là khoản riêng. Mô hình giữ tiền hộ
  nếu triển khai cần quyết định pháp lý/kế toán riêng — **Quyết định mở —
  cần chủ dự án chốt** (xem
  [booking-cancellation-refund-policy](../01-product/booking-cancellation-refund-policy.md)).

## 8. Chỉ mục và ràng buộc quan trọng

- Duy nhất: `users.email` (không phân biệt hoa/thường), `users.phone` khi đã
  xác thực, `organizations.slug`, `vendor_profiles.slug`,
  `wedding_websites.slug`, `receivables.reconciliation_code`,
  `bank_transactions(provider, provider_txn_id)`, `garment_units(organization_id, serial)`,
  `coupons.code` theo phạm vi chủ sở hữu, `ledger_entries.idempotency_key`,
  `reviews.booking_id`.
- Chỉ mục phạm vi + thời gian: `(organization_id, event_date)` trên bookings,
  `(organization_id, status, due_at)` trên receivables,
  `(wedding_project_id, side)` trên guest_households,
  `(resource_id, occupied_range)` GiST cho đặt chỗ, chỉ mục một phần cho
  hold đang hoạt động và khoản thu chưa đủ.
- Kiểm tra miền giá trị bằng `CHECK`: tiền không âm, khoảng giờ hợp lệ,
  rating 1–5, số bàn không âm, phần trăm basis point 0–10000.
- Khóa ngoại: xóa mềm ở bảng cha không xóa cứng con; ràng buộc `ON DELETE
  RESTRICT` mặc định cho dữ liệu nghiệp vụ/tiền.

Chi tiết quy tắc migration/chỉ mục/khóa: [database-rules](database-rules.md).
Riêng tư và vòng đời dữ liệu cá nhân:
[privacy-and-compliance](../04-security-privacy/privacy-and-compliance.md).
