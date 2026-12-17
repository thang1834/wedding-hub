# Ma Trận Phân Quyền RBAC — Wedding Hub

> Thiết kế đích v1.0.0 cho tính năng #6 và #16, áp dụng toàn catalog
> [112 tính năng](../01-product/feature-catalog.md). Quy tắc thực thi:
> [security-rules.md](security-rules.md). Quyền dạng `resource:action` kèm
> phạm vi dữ liệu; có quyền mà ngoài phạm vi vẫn bị từ chối.

## 1. Mười vai trò

| Vai | Là ai | Phạm vi mặc định |
|---|---|---|
| `PLATFORM_ADMIN` | Quản trị nền tảng Wedding Hub | Toàn nền tảng, thao tác nhạy cảm có audit |
| `PLATFORM_SUPPORT` | Chăm sóc khách hàng, kiểm duyệt, tranh chấp | Hàng đợi được giao; **không** truy cập im lặng dữ liệu khách |
| `VENDOR_OWNER` | Chủ tổ chức nhà cung cấp (studio, nhà hàng, planner…) | Toàn tổ chức của mình, mọi chi nhánh |
| `VENDOR_MANAGER` | Quản lý chi nhánh/sale trưởng/điều phối trưởng | Chi nhánh được giao trong tổ chức |
| `VENDOR_STAFF` | Nhân viên sale, photographer, makeup, retouch, phục vụ… | Việc/booking được phân công + phần việc theo chức năng |
| `FREELANCER` | Cộng tác viên cá nhân nhận việc (#48, #76) | Chỉ ca/booking được mời và đã xác nhận |
| `COUPLE_OWNER` | Cô dâu/chú rể chủ hồ sơ cưới | Toàn hồ sơ cưới của mình |
| `FAMILY_MEMBER` | Người nhà hai bên được mời (#16) | Phần được cấp trong một hồ sơ cưới; ngân sách/sổ mừng ẩn mặc định |
| `GUEST` | Khách mời qua token link (#22) | Một hộ khách + lễ được mời; không tài khoản |
| `PARTNER` | Đối tác giới thiệu/affiliate (#97) | Mã giới thiệu, hoa hồng, payout của chính mình |

Một người giữ nhiều vai ở nhiều phạm vi khác nhau (ví dụ vừa là
`COUPLE_OWNER` của đám cưới mình, vừa `FREELANCER` makeup cho studio khác).
Quyền không cộng dồn xuyên phạm vi: đang ở ngữ cảnh tổ chức A thì không
dùng được quyền của tổ chức B hay hồ sơ cưới.

## 2. Ký hiệu

| Ký hiệu | Nghĩa |
|---|---|
| ● | Có quyền trong phạm vi mặc định của vai |
| ◐ | Có quyền một phần: theo phần được cấp, chi nhánh, assignment hoặc điều kiện trạng thái (ghi chú ở mục 4) |
| ○ | Chỉ xem phần công khai/được chia sẻ |
| — | Không có quyền |

Quyền ghi trong bảng là quyền tối đa của vai; tổ chức/hồ sơ cưới có thể thu
hẹp thêm (ví dụ tắt quyền export của manager), không mở rộng vượt bảng nếu
chưa sửa tài liệu này và [ADR](../adr/README.md) tương ứng.

## 3. Ma trận theo miền

### 3.1. Nền tảng và kiểm duyệt (#8, #43, #51, #95, #112)

| Quyền | PLATFORM_ADMIN | PLATFORM_SUPPORT | VENDOR_OWNER | VENDOR_MANAGER | VENDOR_STAFF | FREELANCER | COUPLE_OWNER | FAMILY_MEMBER | GUEST | PARTNER |
|---|---|---|---|---|---|---|---|---|---|---|
| `taxonomy:manage` | ● | — | — | — | — | — | — | — | — | — |
| `vendor_verification:review` | ● | ◐ hàng đợi giao | ○ hồ sơ mình | ○ | — | — | — | — | — | — |
| `content_moderation:review` | ● | ◐ hàng đợi giao | ◐ báo cáo nội dung mình | — | — | — | ◐ báo cáo | — | — | — |
| `review:moderate` | ● | ◐ | ◐ phản hồi đánh giá mình | ◐ phản hồi | — | ◐ phản hồi mình | ◐ đánh giá booking mình | — | — | — |
| `platform_config:manage` | ● | — | — | — | — | — | — | — | — | — |
| `subscription:manage` | ● gói nền tảng | ○ xem trạng thái | ● gói của tổ chức | ○ | — | — | — | — | — | — |
| `fraud_signal:review` | ● | ◐ hàng đợi giao | — | — | — | — | — | — | — | — |
| `audit_log:read` | ● phạm vi nền tảng | ◐ vụ việc được giao | ◐ tổ chức mình | ◐ chi nhánh | — | — | ◐ hồ sơ cưới mình | — | — | ◐ của mình |

### 3.2. Tổ chức nhà cung cấp và nhân sự (#7, #75–#78, #90, #93)

| Quyền | PLATFORM_ADMIN | PLATFORM_SUPPORT | VENDOR_OWNER | VENDOR_MANAGER | VENDOR_STAFF | FREELANCER | COUPLE_OWNER | FAMILY_MEMBER | GUEST | PARTNER |
|---|---|---|---|---|---|---|---|---|---|---|
| `organization:create` | ● | — | ● tạo tổ chức mới | — | — | ◐ hồ sơ cá nhân #48 | — | — | — | — |
| `organization:update` | ◐ theo vụ việc | — | ● | ◐ chi nhánh | — | ◐ hồ sơ mình | — | — | — | — |
| `branch:manage` | — | — | ● | ◐ chi nhánh mình | — | — | — | — | — | — |
| `membership:invite` / `membership:revoke` | — | — | ● | ◐ staff chi nhánh | — | — | — | — | — | — |
| `staff_profile:manage` | — | — | ● | ◐ chi nhánh | ◐ hồ sơ mình | ◐ hồ sơ mình | — | — | — | — |
| `shift:manage` / `leave:approve` | — | — | ● | ● chi nhánh | ◐ đăng ký nghỉ của mình | ◐ lịch bận của mình | — | — | — | — |
| `crew_assignment:manage` | — | — | ● | ● chi nhánh | ◐ xác nhận/từ chối ca mình | ◐ ca được mời | — | — | — | — |
| `attendance:record` | — | — | ● | ● | ◐ check-in của mình | ◐ ca mình | — | — | — | — |
| `compensation_rule:manage` | — | — | ● | — | — | — | — | — | — | — |
| `payroll:read` | — | — | ● toàn tổ chức | ◐ tổng chi nhánh, không chi tiết lương từng người trừ khi được cấp | ◐ phiếu của mình | ◐ khoản của mình | — | — | — | — |
| `payroll:approve` | — | — | ● | — | — | — | — | — | — | — |
| `bank_account:manage` (nhận tiền) | — | — | ● + xác thực lại | — | — | ◐ của mình | — | — | — | ◐ của mình |

Nhân viên không bao giờ xem lương/hoa hồng của người khác; manager mặc định
chỉ thấy tổng quỹ lương chi nhánh. *Quyết định mở — cần chủ dự án chốt:*
manager có được cấp quyền xem chi tiết lương nhân viên chi nhánh mình không.

### 3.3. Hồ sơ cưới, khách mời, thiệp (#15–#34)

| Quyền | PLATFORM_ADMIN | PLATFORM_SUPPORT | VENDOR_OWNER | VENDOR_MANAGER | VENDOR_STAFF | FREELANCER | COUPLE_OWNER | FAMILY_MEMBER | GUEST | PARTNER |
|---|---|---|---|---|---|---|---|---|---|---|
| `wedding:create` / `wedding:update` | — | — | — | — | — | — | ● | ◐ phần được cấp | — | — |
| `wedding_member:invite` | — | — | — | — | — | — | ● | — | — | — |
| `checklist:manage` | — | — | — | — | — | — | ● | ◐ việc được giao/xem | — | — |
| `budget:read` / `budget:manage` | — | — | — | — | — | — | ● | ◐ **ẩn mặc định**, cấp riêng từng phía | — | — |
| `guest_list:manage` | — | — | — | — | — | — | ● | ◐ phía nhà mình nếu được cấp | — | — |
| `guest_import:create` | — | — | — | — | — | — | ● | ◐ nếu được cấp quản lý khách | — | — |
| `invitation:manage` | — | — | — | — | — | — | ● | ◐ xem/gửi link phía mình | ○ thiệp của hộ mình | — |
| `rsvp:respond` | — | — | — | — | — | — | ◐ ghi hộ khi khách nhờ, có audit | ◐ ghi hộ phía mình | ● hộ mình, lễ được mời | — |
| `table_plan:manage` | — | — | ○ bản gửi nhà hàng | ○ bản gửi | — | — | ● | ◐ xem nếu được cấp | ○ bàn của mình nếu bật hiển thị | — |
| `gift_ledger:read` / `gift_ledger:manage` | — | — | — | — | — | — | ● | ◐ **ẩn mặc định**, cấp riêng | — | — |
| `run_of_show:manage` | — | — | ◐ phần liên quan booking mình | ◐ | ◐ cue của ca mình | ◐ cue của ca mình | ● | ◐ xem | ○ lịch trình công khai trên thiệp | — |
| `wedding_document:manage` | — | — | ◐ chứng từ booking mình | ◐ | — | — | ● | ◐ tài liệu được chia sẻ | — | — |
| `guest_checkin:record` | — | — | ◐ nếu được giao đón khách | ◐ | ◐ ca đón khách | — | ● | ◐ nếu được giao | ○ mã QR của mình | — |
| `guest_album:moderate` | — | ◐ nội dung bị báo cáo | — | — | — | — | ● | ◐ nếu được cấp | ◐ tải ảnh, chờ duyệt | — |
| `export:create` (kế hoạch/khách/bàn) | — | — | ◐ dữ liệu tổ chức mình | ◐ chi nhánh | — | — | ● | ◐ phần được cấp, không gồm sổ mừng trừ khi có quyền sổ mừng | — | ◐ báo cáo của mình |

### 3.4. Marketplace, lead, báo giá (#35–#52, #73)

| Quyền | PLATFORM_ADMIN | PLATFORM_SUPPORT | VENDOR_OWNER | VENDOR_MANAGER | VENDOR_STAFF | FREELANCER | COUPLE_OWNER | FAMILY_MEMBER | GUEST | PARTNER |
|---|---|---|---|---|---|---|---|---|---|---|
| `storefront:manage` | ◐ ẩn khi vi phạm | ◐ ẩn theo kiểm duyệt | ● | ◐ chi nhánh | — | ◐ hồ sơ mình | ○ công khai | ○ | ○ | ○ |
| `package:manage` / `price:manage` | — | — | ● | ◐ gói chi nhánh nếu được cấp | — | ◐ gói của mình | ○ giá công khai | ○ | ○ | ○ |
| `promotion:manage` | ● chiến dịch nền tảng | — | ● mã của tổ chức | ◐ nếu được cấp | — | ◐ mã của mình | ○ áp mã | — | — | ◐ mã giới thiệu mình |
| `rfq:create` | — | — | — | — | — | — | ● | ◐ nếu được cấp tìm nhà cung cấp | — | — |
| `lead:read` / `lead:manage` | ◐ số liệu tổng hợp | ◐ vụ việc | ● tổ chức | ● chi nhánh | ◐ lead được phân công | ◐ yêu cầu gửi mình | ◐ yêu cầu mình gửi | — | — | — |
| `quote:create` / `quote:revise` | — | — | ● | ● chi nhánh | ◐ sale được phân công | ◐ báo giá của mình | — | — | — | — |
| `quote:approve` (phía cặp đôi) | — | — | — | — | — | — | ● | ◐ xem so sánh nếu được cấp, không duyệt thay | — | — |
| `message:send` | ◐ vụ tranh chấp | ◐ vụ việc | ● hội thoại tổ chức | ● chi nhánh | ◐ hội thoại được giao | ◐ hội thoại mình | ● hội thoại mình | — | — | — |
| `shortlist:manage` | — | — | — | — | — | — | ● | ○ bản chia sẻ chỉ xem | — | — |

Sale chỉ thấy lead được phân công hoặc lead chưa phân công của chi nhánh;
chuyển lead giữa sale ghi audit để xử lý tranh chấp nguồn khách/hoa hồng.

### 3.5. Lịch, booking, hợp đồng (#53–#59, #64, #69–#72, #74)

| Quyền | PLATFORM_ADMIN | PLATFORM_SUPPORT | VENDOR_OWNER | VENDOR_MANAGER | VENDOR_STAFF | FREELANCER | COUPLE_OWNER | FAMILY_MEMBER | GUEST | PARTNER |
|---|---|---|---|---|---|---|---|---|---|---|
| `availability:manage` | — | — | ● | ● chi nhánh | ◐ lịch bận của mình | ◐ lịch của mình | ○ mức còn/hết công khai | ○ | ○ | — |
| `hold:create` / `hold:extend` | — | — | ● | ● | ◐ booking được giao | ◐ lịch mình | ◐ yêu cầu giữ lịch | — | — | — |
| `booking:create` / `booking:update` | — | — | ● | ● chi nhánh | ◐ booking được giao | ◐ booking mình nhận | ◐ tạo yêu cầu/xác nhận phía mình | — | — | — |
| `booking:cancel` / `booking:reschedule` | ◐ theo tranh chấp | ◐ ghi nhận vụ việc | ● phía nhà cung cấp | ◐ đề xuất, chủ duyệt nếu đã cọc | — | ◐ yêu cầu hủy ca mình | ● yêu cầu phía cặp đôi | — | — | — |
| `contract:manage_template` | ◐ mẫu nền tảng | — | ● mẫu tổ chức | ◐ dùng mẫu | — | ◐ mẫu mình | — | — | — | — |
| `contract:sign` | — | — | ● đại diện tổ chức | ◐ nếu được ủy quyền ghi trong hệ thống | — | ● booking mình | ● | — | — | — |
| `onsite_change:confirm` (#70) | — | — | ● | ● | ◐ ghi nhận tại chỗ | — | ● hoặc đại diện được chỉ định trong booking | ◐ nếu là đại diện được chỉ định | — | — |
| `dispute:create` / `dispute:respond` | ● phân xử | ◐ tiếp nhận/hồ sơ | ● vụ của tổ chức | ◐ chuẩn bị bằng chứng | — | ● vụ của mình | ● vụ của mình | — | — | ◐ vụ hoa hồng mình |
| `waitlist:manage` | — | — | ● | ● | ◐ | — | ◐ đăng ký/hủy của mình | — | — | — |

### 3.6. Thanh toán, hoàn tiền, hoa hồng, payout (#60–#68)

| Quyền | PLATFORM_ADMIN | PLATFORM_SUPPORT | VENDOR_OWNER | VENDOR_MANAGER | VENDOR_STAFF | FREELANCER | COUPLE_OWNER | FAMILY_MEMBER | GUEST | PARTNER |
|---|---|---|---|---|---|---|---|---|---|---|
| `payment_schedule:manage` | — | — | ● | ● chi nhánh | ◐ xem booking được giao | ◐ khoản của mình | ○ lịch trả của mình | — | — | — |
| `payment:reconcile` | ◐ giao dịch nền tảng | — | ● tổ chức | ◐ nếu được cấp, không tự duyệt xác nhận tay của mình | — | — | — | — | — | — |
| `payment:confirm_manual` | — | — | ● + lý do + audit | ◐ ngưỡng tiền thấp nếu được cấp | — | — | — | — | — | — |
| `refund:request` | — | — | ● phía nhà cung cấp | ◐ đề xuất | — | ◐ khoản mình | ● phía cặp đôi | — | — | — |
| `refund:approve` | ◐ phần phí nền tảng | — | ● phần của tổ chức | — | — | — | — | — | — | — |
| `invoice:manage` | ◐ hóa đơn phí nền tảng | — | ● hóa đơn tổ chức | ◐ lập/xem chi nhánh | — | ◐ chứng từ của mình | ○ hóa đơn của mình | — | — | ○ chứng từ hoa hồng mình |
| `commission:read` | ● toàn nền tảng | ◐ vụ việc | ◐ hoa hồng phải trả của tổ chức | ◐ tổng chi nhánh | ◐ của mình | ◐ của mình | — | — | — | ● của mình |
| `payout:approve` | ● payout nền tảng chi | — | ● payout nội bộ tổ chức | — | — | — | — | — | — | ○ trạng thái của mình |

Không vai nào sửa/xóa giao dịch đã đối soát; sửa sai bằng bút toán đảo và
quyền duyệt tương ứng. `PLATFORM_SUPPORT` không có quyền tiền nào.

### 3.7. Vận hành nhà cung cấp: tồn kho, studio, nhà hàng (#79–#89, #91–#94)

| Quyền | PLATFORM_ADMIN | PLATFORM_SUPPORT | VENDOR_OWNER | VENDOR_MANAGER | VENDOR_STAFF | FREELANCER | COUPLE_OWNER | FAMILY_MEMBER | GUEST | PARTNER |
|---|---|---|---|---|---|---|---|---|---|---|
| `inventory:manage` (váy/thiết bị/tráp) | — | — | ● | ● chi nhánh | ◐ cập nhật tình trạng việc được giao | — | — | — | — | — |
| `garment_handover:record` | — | — | ● | ● | ◐ ca giao/trả được giao | — | ◐ ký nhận phía mình | — | — | — |
| `gallery:manage` | — | ◐ vụ việc | ● | ● chi nhánh | ◐ gallery được phân công | ◐ buổi chụp mình phụ trách | ○ gallery của mình theo quyền cấp | ○ nếu cặp đôi chia sẻ | ◐ token gallery | — |
| `gallery:select` / `retouch:comment` | — | — | ○ xem lựa chọn khách | ○ | ◐ xử lý retouch được giao | ◐ việc được giao | ● | ◐ nếu được cấp | — | — |
| `album:approve` | — | — | — | — | — | — | ● duyệt cuối | — | — | — |
| `banquet:manage` (sảnh/menu/BEO #85–#86) | — | — | ● | ● chi nhánh | ◐ phần việc ca tiệc | ◐ ca được giao | ◐ xác nhận menu/số bàn phía mình | — | — | — |
| `report:read` (doanh thu/công nợ #91) | ◐ tổng hợp nền tảng | — | ● tổ chức | ◐ chi nhánh | ◐ hiệu quả của mình | ◐ của mình | — | — | — | ◐ của mình |
| `template:manage` (#92) | ◐ mẫu nền tảng | — | ● | ◐ dùng/sửa bản nháp | — | ◐ của mình | — | — | — | — |
| `import:create` (#94) | — | — | ● | ◐ chi nhánh, không ghi đè im lặng | — | — | ◐ nhập khách #20 | — | — | — |
| `api_key:manage` / `webhook:manage` (#102) | ● khóa nền tảng | — | ● khóa tổ chức | — | — | — | — | — | — | — |

## 4. Quy tắc phạm vi đặc biệt

### 4.1. Cặp đôi và gia đình

- Hai `COUPLE_OWNER` ngang quyền; hành động hủy booking đã cọc, xóa hồ sơ
  cưới, xuất sổ mừng ghi audit và thông báo cho người còn lại.
  *Quyết định mở — cần chủ dự án chốt:* hủy booking giá trị cao có cần cả
  hai xác nhận không.
- `FAMILY_MEMBER` được cấp theo từng phần: khách mời phía mình, checklist,
  thiệp, sơ đồ bàn, tài liệu chia sẻ. **Ngân sách và sổ tiền mừng ẩn mặc
  định**, cấp riêng từng người, thu hồi được, và việc cấp/thu ghi audit.
- Gia đình không duyệt báo giá, không ký hợp đồng, không yêu cầu hoàn tiền
  thay cặp đôi trừ khi được chỉ định đại diện phát sinh tại tiệc (#70) —
  quyền đó chỉ gồm xác nhận phát sinh của booking cụ thể.
- Người trả cọc là bố mẹ không tự thành chủ hồ sơ; biên nhận ghi người trả
  nhưng quyền quản lý vẫn thuộc cặp đôi.

### 4.2. Nhân sự và freelancer

- `VENDOR_STAFF` thấy dữ liệu theo chức năng + assignment: sale thấy lead/
  booking được giao; photographer/makeup thấy lịch, địa điểm, đầu mối, ghi
  chú thực hiện của ca mình; retoucher thấy gallery được giao. Không thấy
  giá vốn, lương người khác, toàn bộ danh sách khách của cặp đôi.
- `FREELANCER` chỉ thấy ca đã mời/xác nhận, hết quyền xem chi tiết khách sau
  khi ca kết thúc một khoảng đề xuất 7 ngày (trừ chứng từ thu nhập của
  mình). Lịch bận cá nhân của freelancer không lộ tên khách/studio khác.
- Thu hồi membership: phiên đăng nhập, token gallery, khóa API cá nhân bị
  vô hiệu ngay; booking tương lai phải bàn giao trước khi thu hồi hoàn tất
  hoặc hệ thống cảnh báo việc chưa bàn giao (#90).

### 4.3. Nền tảng hỗ trợ không truy cập im lặng

- `PLATFORM_SUPPORT` mặc định chỉ thấy metadata vụ việc: mã booking, trạng
  thái, mốc thời gian, nội dung người dùng gửi trong phiếu hỗ trợ/tranh chấp.
- Muốn xem dữ liệu chi tiết (khách mời, hợp đồng, gallery, sổ mừng) phải qua
  **break-glass**: gắn phiếu hỗ trợ/tranh chấp, nêu lý do, chủ dữ liệu đồng
  ý hoặc căn cứ tranh chấp #71, thời hạn tối đa đề xuất 72 giờ, mọi lượt xem
  ghi audit và hiển thị trong nhật ký của chủ dữ liệu.
- `PLATFORM_ADMIN` cũng qua break-glass cho dữ liệu nội dung khách; quyền
  toàn nền tảng chỉ áp cho cấu hình, taxonomy, kiểm duyệt và số liệu tổng hợp.
- Không vai nền tảng nào có quyền sửa giá, lịch, trạng thái thanh toán của
  nhà cung cấp/cặp đôi thay họ; hỗ trợ hướng dẫn hoặc tạo yêu cầu để chủ dữ
  liệu tự xác nhận, trừ quyết định phân xử tranh chấp có biên bản.

### 4.4. Khách mời và đối tác

- `GUEST` token không đổi thành tài khoản, không xem được dữ liệu hộ khác,
  không biết số tiền mừng của ai kể cả chính mình nếu cặp đôi không bật.
- `PARTNER` thấy lượt giới thiệu đã ẩn danh khách (mã booking rút gọn, trạng
  thái ghi nhận hoa hồng), không thấy SĐT/danh sách khách/ngân sách cặp đôi.

## 5. Leo thang quyền và kiểm thử

- Không tự nâng vai: mời thành viên, đổi vai, chuyển quyền chủ đều cần vai
  cao hơn trong cùng phạm vi và ghi audit; `VENDOR_MANAGER` không tạo được
  `VENDOR_OWNER`, `FAMILY_MEMBER` không mời thêm người.
- Mọi quyền trong bảng phải có test cho phép + test từ chối + test chéo phạm
  vi theo [security-testing-plan.md](security-testing-plan.md) và
  [test-cases.md](../05-quality-process/test-cases.md).
- Thêm quyền mới: cập nhật bảng này, [api-specification.md](../03-backend-data/api-specification.md)
  và test trong cùng PR; xem [git-and-review-rules.md](../05-quality-process/git-and-review-rules.md).

## 6. Quyết định mở

- *Quyết định mở — cần chủ dự án chốt:* manager xem chi tiết lương chi nhánh;
  hai cặp đôi cùng xác nhận hủy giá trị cao; thời hạn break-glass và điều
  kiện đồng ý; freelancer giữ quyền xem bao lâu sau ca; gia đình có được
  cấp quyền ngân sách theo phía nhà trai/nhà gái tách riêng không (mặc định
  đề xuất: có, tách phía).
