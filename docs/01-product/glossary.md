# Glossary — Từ điển thuật ngữ Wedding Hub

Ánh xạ thuật ngữ nghiệp vụ tiếng Việt sang định danh tiếng Anh dùng trong
code, API và cơ sở dữ liệu. Quy ước: thực thể PascalCase, bảng/cột
snake_case, API `/api/v1` kebab-case, JSON camelCase, mã lỗi
SCREAMING_SNAKE_CASE, vai trò SCREAMING_SNAKE_CASE. Mọi định danh và comment
trong code viết tiếng Anh; tiếng Việt chỉ cho chuỗi hiển thị và tài liệu —
xem [conventions.md](../05-quality-process/conventions.md). Mô hình dữ liệu
chi tiết: [data-model.md](../03-backend-data/data-model.md).

## 1. Vai trò (roles)

| Tiếng Việt | Định danh | Phạm vi |
|---|---|---|
| Quản trị nền tảng | `PLATFORM_ADMIN` | Toàn nền tảng: cấu hình, xác minh, kiểm duyệt, đối soát, báo cáo điều hành |
| Hỗ trợ nền tảng | `PLATFORM_SUPPORT` | Hỗ trợ khách hàng, xử lý tranh chấp theo phân công; không sửa giá/tiền tuỳ tiện |
| Chủ nhà cung cấp | `VENDOR_OWNER` | Toàn quyền trong tổ chức nhà cung cấp của mình, gồm giá, nhân sự, tài chính |
| Quản lý nhà cung cấp | `VENDOR_MANAGER` | Vận hành chi nhánh/đội được giao: lead, lịch, booking, phân công |
| Nhân viên nhà cung cấp | `VENDOR_STAFF` | Việc được giao: lịch ca, booking phụ trách, tồn kho theo quyền |
| Cộng tác viên tự do | `FREELANCER` | Hồ sơ cá nhân, lịch riêng, nhận phân công từ nhiều nhà cung cấp |
| Chủ hồ sơ cưới | `COUPLE_OWNER` | Cô dâu/chú rể sở hữu hồ sơ cưới, toàn quyền kế hoạch và ngân sách |
| Thành viên gia đình | `FAMILY_MEMBER` | Người nhà được mời cùng quản lý theo phần được cấp quyền |
| Khách mời | `GUEST` | Vào bằng link token, không tài khoản; chỉ thấy lễ mình được mời |
| Đối tác | `PARTNER` | Đối tác giới thiệu/affiliate, xem attribution và hoa hồng của mình |

Một tài khoản người dùng (`User`) có thể mang nhiều vai ở nhiều tổ chức:
vừa là `COUPLE_OWNER` của đám cưới mình, vừa là `VENDOR_STAFF` của một
studio, vừa là `FREELANCER` nhận việc ngoài.

## 2. Lễ cưới và hồ sơ cưới

| Tiếng Việt | Định danh | Giải thích |
|---|---|---|
| Hồ sơ cưới / dự án cưới | `WeddingProject` | Toàn bộ đám cưới của một cặp đôi: nhiều lễ, ngân sách, khách, nhà cung cấp |
| Lễ / sự kiện cưới | `WeddingEvent` | Một buổi lễ trong hồ sơ: dạm ngõ, ăn hỏi, gia tiên, rước dâu, tiệc, lại mặt |
| Dạm ngõ | `engagement_visit` | Lễ gặp mặt hai gia đình, thống nhất hôn sự (tên gọi thay đổi theo vùng) |
| Ăn hỏi / lễ hỏi | `betrothal_ceremony` | Lễ trao tráp/lễ vật, hỏi cưới chính thức |
| Lễ gia tiên / vu quy | `ancestral_ceremony` | Lễ bái gia tiên tại nhà gái trước khi rước dâu |
| Rước dâu | `bride_procession` | Đoàn nhà trai đón dâu về nhà trai |
| Tiệc cưới nhà gái / nhà trai | `bride_reception` / `groom_reception` | Tiệc chiêu đãi từng nhà; có thể gộp một tiệc chung |
| Báo hỷ | `wedding_announcement` | Tiệc/thông báo sau cưới cho khách không dự lễ chính |
| Lại mặt | `return_visit` | Vợ chồng về thăm nhà gái sau cưới theo phong tục |
| Ngày âm / ngày dương | `lunar_date` / `solar_date` | Ngày lễ hiển thị cả hai lịch; lưu trữ theo dương lịch kèm múi giờ |
| Ngày đẹp | `auspicious_date` | Ngày được coi là tốt để cưới; thông tin tham khảo, hệ thống không khẳng định thay gia đình |
| Checklist cưới | `ChecklistItem` | Việc cần làm tính ngược từ ngày lễ, có người phụ trách và hạn |
| Kịch bản ngày cưới | `RunOfShow` | Timeline theo phút, cue cho từng đầu mối (MC, nhạc, ánh sáng, nghi lễ) |
| Moodboard | `ConceptBoard` | Bảng ý tưởng phong cách, tone màu để trao đổi với nhà cung cấp |
| Ngân sách hai nhà | `WeddingBudget` | Dự toán/báo giá/đã ký/đã trả/còn nợ, tách bên chi trả |
| Bên chi trả | `payer_side` | `groom_family` / `bride_family` / `couple` / `shared` |
| Sổ tiền mừng | `GiftLedger` | Ghi phong bì/vàng/quà theo phía nhà; riêng tư, ẩn mặc định |
| Giấy tờ đăng ký kết hôn | `marriage_registration_documents` | Checklist giấy tờ nhắc việc; không phải tư vấn pháp lý |

## 3. Khách mời, thiệp và bàn tiệc

| Tiếng Việt | Định danh | Giải thích |
|---|---|---|
| Hộ khách mời | `GuestHousehold` | Một hộ nhận một thiệp, có thể nhiều người đi kèm |
| Khách mời | `Guest` | Cá nhân trong hộ; phía mời, quan hệ, mức ưu tiên |
| Phía mời | `inviting_side` | `groom` / `bride` / `both` |
| Thiệp online / website cưới | `WeddingWebsite` | Trang thiệp: album, lịch trình, bản đồ, đếm ngược, lời chúc |
| Link thiệp riêng | `invitation_token` | Token khó đoán theo hộ/khách, thu hồi được, gắn đúng lễ được mời |
| Xác nhận tham dự | `RSVP` | Trả lời theo từng lễ: đi/không, số người, trẻ em, ăn chay/dị ứng |
| Sơ đồ bàn tiệc | `TablePlan` | Bố trí bàn, sức chứa, vị trí khách; xuất gửi nhà hàng |
| Số bàn dự kiến | `expected_tables` | Ước lượng ban đầu để báo giá |
| Số bàn bảo đảm | `guaranteed_tables` | Cam kết tài chính tối thiểu sau hạn chốt |
| Số bàn dự phòng | `reserve_tables` | Bàn chuẩn bị thêm, tính tiền theo điều khoản riêng |
| Số bàn thực tế | `actual_tables` | Nghiệm thu sau tiệc, căn cứ quyết toán |
| Check-in khách | `GuestCheckIn` | Quét QR trên thiệp khi khách đến; dùng được khi mạng yếu |
| Album khách mời | `GuestAlbum` | Khách tải ảnh qua QR, cặp đôi duyệt trước khi hiện |
| Sổ lưu bút | `GuestBook` | Lời chúc của khách mời trên thiệp/website cưới |

## 4. Nhà cung cấp và marketplace

| Tiếng Việt | Định danh | Giải thích |
|---|---|---|
| Nhà cung cấp | `VendorOrganization` (`Organization`) | Doanh nghiệp/hộ kinh doanh cưới; tenant của hệ thống |
| Chi nhánh | `Branch` | Địa điểm vận hành của nhà cung cấp; tài nguyên gắn theo chi nhánh |
| Thành viên tổ chức | `Membership` | Quan hệ người dùng ↔ tổ chức kèm vai trò |
| Danh mục dịch vụ | `ServiceCategory` | Taxonomy chuẩn: studio, váy, makeup, nhà hàng, decor… |
| Gói dịch vụ | `ServicePackage` | Gói bán: hạng mục gồm/không gồm, giá từ, điều kiện |
| Hạng mục gói | `PackageItem` | Dòng cấu thành gói: số lượng, đơn giá, tuỳ chọn |
| Giá từ | `price_from` | Giá khởi điểm hiển thị công khai; báo giá thật theo nhu cầu |
| Hồ sơ công khai | `VendorStorefront` | Trang giới thiệu, portfolio, khu vực phục vụ, điều khoản tóm tắt |
| Khu vực phục vụ | `service_area` | Tỉnh/thành, quận/huyện nhà cung cấp nhận việc, phí di chuyển ngoài vùng |
| Yêu cầu báo giá | `QuoteRequest` (RFQ) | Nhu cầu chuẩn hoá: ngày, địa điểm, quy mô, ngân sách gửi một/nhiều nhà cung cấp |
| Lead | `Lead` | Khách tiềm năng của nhà cung cấp kèm nguồn, trạng thái, lý do mất |
| Đánh giá sau booking | `Review` | Chỉ khách có booking hoàn thành mới đánh giá được |
| Huy hiệu tin cậy | `trust_badge` | Xác minh pháp nhân/địa chỉ/portfolio; thu hồi khi vi phạm |
| Mã giảm giá | `Coupon` | Ưu đãi theo điều kiện, giới hạn lượt, ghi rõ ai chịu chi phí |
| Ưu đãi lịch trống | `availability_deal` | Giảm giá gắn lịch trống thật: ngày thường, giờ trống, phút chót |
| Combo liên kết | `VendorCombo` | Gói chung nhiều nhà cung cấp, chia doanh thu/hoa hồng rõ ràng |
| Danh sách yêu thích | `Shortlist` | Lưu/so sánh nhà cung cấp, chia sẻ bản chỉ xem cho gia đình |
| Quảng cáo nổi bật | `featured_listing` | Vị trí hiển thị trả phí, luôn gắn nhãn quảng cáo |

## 5. Đặt lịch, báo giá, hợp đồng

| Tiếng Việt | Định danh | Giải thích |
|---|---|---|
| Tài nguyên | `Resource` | Thứ khan hiếm đặt được: người, sảnh, phòng, váy, xe, thiết bị |
| Lịch khả dụng | `AvailabilityRule` | Ca làm, ngày nghỉ, blackout của tài nguyên |
| Giữ lịch tạm | `Hold` (`ResourceHold`) | Khoá tài nguyên có thời hạn, tự giải phóng khi hết hạn |
| Chống trùng lịch | `anti_double_booking` | Kiểm tra nguyên tử trong transaction, gồm buffer |
| Thời gian đệm | `buffer_before` / `buffer_after` | Chuẩn bị, di chuyển, vệ sinh, bảo trì quanh một đặt chỗ |
| Đặt dịch vụ | `Booking` | Đơn dịch vụ nhiều hạng mục/tài nguyên/địa điểm |
| Hạng mục booking | `BookingItem` | Dòng dịch vụ trong booking, giá và điều kiện riêng |
| Báo giá | `Quote` | Đề xuất giá có hạn hiệu lực, điều khoản gồm/không gồm |
| Phiên bản báo giá | `QuoteVersion` | Không sửa trực tiếp bản đã duyệt; thay đổi là bản mới |
| Hợp đồng điện tử | `Contract` | Bản bất biến sau ký, hash, dấu thời gian, nhật ký xem/ký |
| Phụ lục hợp đồng | `ContractAppendix` | Thay đổi ngày/số bàn/hạng mục/giá sau khi đã ký |
| Bằng chứng ký | `SignatureEvidence` | OTP/thiết bị/IP/thời gian chứng minh đúng người ký |
| Yêu cầu thay đổi | `ChangeRequest` | Đổi ngày/hạng mục: kiểm tra lại tài nguyên, tính chênh lệch |
| Danh sách chờ | `WaitlistEntry` | Chờ khi hết lịch, thông báo khi có chỗ trống |
| Phát sinh tại sự kiện | `OnsiteCharge` | Bàn thêm, đồ uống, giờ kéo dài; đại diện xác nhận tại chỗ |
| Tranh chấp | `Dispute` | Khiếu nại booking, hồ sơ bằng chứng, phân xử của nền tảng |
| Thanh lý hợp đồng | `ContractSettlement` | Chứng từ đóng vòng đời đơn sau quyết toán |

Máy trạng thái booking tách năm trục: thương mại (`commercial_status`),
lịch (`schedule_status`), thanh toán (`payment_status`), sản xuất
(`production_status`), quyết toán (`settlement_status`) — không dùng một
trạng thái duy nhất cho mọi khía cạnh. Chi tiết:
[data-model.md](../03-backend-data/data-model.md).

## 6. Tiền: cọc, thanh toán, hoàn, hoa hồng

Phân biệt đúng bốn loại tiền là yêu cầu pháp lý/kế toán, không chỉ là cách
gọi — xem [booking-cancellation-refund-policy.md](booking-cancellation-refund-policy.md).

| Tiếng Việt | Định danh | Giải thích |
|---|---|---|
| Tiền đặt cọc | `Deposit` | Bảo đảm giao kết/thực hiện hợp đồng; xử lý mất/hoàn theo thoả thuận và pháp luật dân sự |
| Thanh toán trước | `Prepayment` | Trả trước một phần giá dịch vụ; không mang tính đặt cọc |
| Ký quỹ tài sản | `SecurityDeposit` | Bảo đảm thuê váy/vỏ tráp/thiết bị; hoàn theo kiểm tra bàn giao |
| Lịch thanh toán | `PaymentSchedule` | Các mốc: cọc, đợt hai, quyết toán; hạn và số tiền từng đợt |
| Khoản phải thu | `Receivable` | Một khoản thu cụ thể, có mã đối soát duy nhất và VietQR riêng |
| Mã đối soát | `reconciliation_code` | Mã ngắn không dấu trong nội dung chuyển khoản |
| Đối soát | `Reconciliation` | Khớp giao dịch ngân hàng với khoản phải thu theo mã + số tiền |
| Giao dịch chưa khớp | `unmatched_transaction` | Chuyển thiếu/thừa/gộp/sai nội dung, vào hàng đợi xử lý tay |
| Hoàn tiền | `Refund` | Trả lại tiền theo bậc chính sách, tách chi phí đã phát sinh |
| Bảo lưu credit | `credit_balance` | Chuyển giá trị đã trả thành số dư dùng cho ngày/dịch vụ khác |
| Hoá đơn điện tử | `Invoice` | Lập đúng thời điểm theo loại khoản thu; điều chỉnh khi hoàn/giảm |
| Hoa hồng nền tảng | `platform_commission` | Phí trên booking hoàn tất qua nền tảng |
| Hoa hồng đối tác | `partner_commission` | Chia cho người giới thiệu theo attribution |
| Đảo ngược hoa hồng | `commission_clawback` | Thu hồi hoa hồng đã ghi nhận khi booking huỷ/hoàn tiền |
| Đối soát chi trả | `PayoutBatch` | Kỳ chi trả cho nhà cung cấp/đối tác, ngưỡng và chứng từ |
| Sổ cái | `LedgerEntry` | Bút toán ghi nhận mọi biến động tiền, không sửa trực tiếp |

## 7. Vận hành nhà cung cấp

| Tiếng Việt | Định danh | Giải thích |
|---|---|---|
| CRM lead | `LeadPipeline` | Pipeline tư vấn: nguồn, ngày cưới, ngân sách, trạng thái, lý do mất |
| Nhân sự / hồ sơ nhân viên | `StaffProfile` | Vai trò, kỹ năng, khu vực phục vụ, giới hạn ca |
| Kỹ năng | `Skill` | Chụp, quay, makeup, retouch, điều phối… mỗi kỹ năng một mức khoán |
| Phân công ekip | `CrewAssignment` | Mời–xác nhận–từ chối–thay thế–hoàn thành–vắng theo booking |
| Ca làm | `Shift` | Lịch làm, nghỉ phép, giới hạn ca/ngày, giờ nghỉ tối thiểu |
| Chấm công | `Attendance` | Check-in hiện trường, OT, đi tỉnh, phụ cấp |
| Lương khoán | `piece_rate_pay` | Trả theo ca/sản phẩm/dịch vụ hoàn thành |
| Hoa hồng sale/upsell | `sales_commission` | Theo doanh thu đủ điều kiện, đảo ngược khi huỷ/hoàn |
| Kỳ lương / phiếu lương | `PayrollPeriod` / `Payslip` | Đầu vào lương; hệ thống không thay phần mềm kế toán chuyên dụng |
| Tồn kho váy | `GarmentUnit` | Mỗi chiếc váy vật lý một serial: size, màu, tình trạng, vị trí |
| Thử váy | `FittingAppointment` | Hẹn fitting, ghi số đo và yêu cầu sửa |
| Sửa size | `AlterationJob` | Thu eo/nới/cắt gấu, người phụ trách, deadline |
| Giao/trả váy | `GarmentHandover` | Ảnh tình trạng, checklist phụ kiện, biên bản hư hỏng |
| Giặt ủi / bảo trì | `CleaningJob` / `MaintenanceJob` | Thời gian váy/thiết bị chưa sẵn sàng cho khách tiếp theo |
| Tồn kho thiết bị/đạo cụ | `EquipmentUnit` | Tài sản cho thuê có lịch, ký quỹ, giao–nhận–thu hồi |
| Buổi chụp | `PhotoSession` | Lịch chụp, shot list, địa điểm, ekip, trang phục |
| Gallery khách hàng | `PhotoGallery` | Album riêng có hạn truy cập, chọn ảnh, bình luận |
| Chọn ảnh / proofing | `PhotoSelection` | Đánh dấu ảnh retouch/in album, ghi chú từng ảnh |
| Retouch | `RetouchJob` / `RetouchRevision` | Chỉnh sửa nhiều vòng, duyệt cuối có dấu thời gian |
| Thiết kế/in album | `AlbumDesign` / `PrintOrder` | Dàn trang, duyệt bản mềm, in ấn, kiểm tra chất lượng |
| Giao file | `FileAccessGrant` | Link tải có thời hạn theo quyền, nhật ký tải |
| Sảnh tiệc | `Hall` | Sức chứa, sơ đồ, giờ nhận sảnh/setup/tháo dỡ |
| Thực đơn / thử món | `Menu` / `FoodTasting` | Món, định lượng, chay/dị ứng/trẻ em, đồ uống, phí kèm |
| Phiếu vận hành tiệc | `BanquetEventOrder` (BEO) | Một phiếu dùng chung sale, bếp, phục vụ, decor |
| Makeup theo khuôn mặt | `MakeupSubject` | Mỗi người một dịch vụ: tone, tóc, giờ hoàn thành, dị ứng |
| Thử makeup | `MakeupTrial` | Thử tone trước, ảnh trước/sau, bản chốt sản phẩm/màu |
| Xe cưới / lộ trình | `Vehicle` / `RouteLeg` | Xe và tài xế lịch tách riêng; giá theo ca/km, phát sinh |
| Bộ tráp / lễ vật | `TraySet` / `TrayItem` | Cấu hình theo vùng miền, nghiệm thu ảnh trước giao |
| Vỏ tráp | `TrayShellUnit` | Tài sản cho thuê có ký quỹ, giao–nhận–thu hồi |
| Đội bê tráp | `TrayTeamAssignment` | Số người, trang phục, điểm tập trung, điều phối |
| Mẫu tài liệu nhà cung cấp | `VendorTemplate` | Mẫu báo giá/hợp đồng/kịch bản có phiên bản và biến dữ liệu |
| Báo cáo vận hành | `VendorReport` | Doanh thu, công nợ, sử dụng tài nguyên, hiệu quả sale |

## 8. Nền tảng, bảo mật, dữ liệu

| Tiếng Việt | Định danh | Giải thích |
|---|---|---|
| Tổ chức (tenant) | `Organization` | Đơn vị cách ly dữ liệu; mọi bảng nghiệp vụ nhà cung cấp mang `organization_id` |
| Phân quyền | `RBAC` | Quyền dạng `resource:action` kèm kiểm tra phạm vi dữ liệu chống IDOR |
| Nhật ký kiểm toán | `AuditLog` | Ai làm gì lúc nào; không sửa được |
| Thông báo | `Notification` | Email/trong ứng dụng; Zalo OA/SMS/push bổ sung sau |
| Đồng ý xử lý dữ liệu | `ConsentRecord` | Đồng ý theo mục đích: vận hành, thông báo, marketing, dùng ảnh quảng cáo |
| Quyền dùng ảnh | `MediaRelease` | Cho phép dùng ảnh cưới cho portfolio/quảng cáo, rút lại được |
| Yêu cầu chủ thể dữ liệu | `DataSubjectRequest` | Truy cập/sửa/xoá dữ liệu, rút đồng ý |
| Xác minh nhà cung cấp | `VendorVerification` | Kiểm duyệt pháp nhân/địa chỉ/portfolio trước khi hiện công khai |
| Kiểm duyệt nội dung | `ContentModeration` | Hàng đợi duyệt ảnh/đánh giá, xử lý báo cáo vi phạm |
| Đối tác giới thiệu | `ReferralAttribution` | Ghi nhận nguồn khách qua link/mã/QR, thời hạn và điều kiện |
| Gói thuê bao | `SubscriptionPlan` | Gói SaaS nhà cung cấp và giới hạn áp dụng thật theo gói |
| Trợ lý AI | `ai_assistant` | Hỏi đáp trên dữ liệu thật của kế hoạch/lịch trống; không bịa giá |
