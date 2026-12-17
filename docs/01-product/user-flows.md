# Luồng người dùng Wedding Hub

Luồng thao tác chính theo vai trò. Yêu cầu chi tiết:
[requirements.md](requirements.md); tính năng theo số # trong
[feature-catalog.md](feature-catalog.md); story/use case:
[user-stories-use-cases.md](user-stories-use-cases.md). Mọi luồng tiền/lịch
đều kết thúc bằng chứng từ xem lại được (biên nhận, hợp đồng, phụ lục, biên
bản) và ghi audit.

Vai trò: `COUPLE_OWNER`, `FAMILY_MEMBER`, `GUEST`, `VENDOR_OWNER`,
`VENDOR_MANAGER`, `VENDOR_STAFF`, `FREELANCER`, `PLATFORM_ADMIN`,
`PLATFORM_SUPPORT`, `PARTNER`.

## 1. Luồng vòng giao dịch chuẩn (xương sống của nền tảng)

Đây là luồng mọi danh mục dịch vụ dùng chung, từ RFQ tới đánh giá. Các luồng
theo vai trò ở mục sau là lát cắt của vòng này.

```text
Cặp đôi tạo hồ sơ cưới + lễ (#15)
  → Tìm nhà cung cấp theo địa bàn/ngày/ngân sách (#35-#37)
  → Gửi RFQ chuẩn hoá cho 1..n nhà cung cấp (#39)
  → Nhà cung cấp kiểm tra lịch tài nguyên, gửi báo giá có hạn (#53, #58)
  → Cặp đôi so sánh báo giá cùng cấu trúc (#40), nhắn tin làm rõ (#41)
  → Chọn báo giá → hệ thống giữ lịch tạm (hold) có thời hạn (#54)
  → Ký hợp đồng điện tử / xác nhận giữ lịch (#59)
  → Đặt cọc qua VietQR riêng từng khoản, đối soát tự động (#60-#63)
  → Booking xác nhận chính thức, lịch tài nguyên khoá (#55-#57)
  → Chuẩn bị: phân công ekip, fitting/thử makeup/thử món, nhắc hạn (#28, #74-#76)
  → Ngày sự kiện: check-in, run-of-show/BEO, xác nhận phát sinh (#25, #70, #86)
  → Bàn giao/nghiệm thu: sản phẩm, váy trả, số bàn thực tế (#80, #83, #85)
  → Quyết toán: thu phần còn lại, hoàn ký quỹ/cọc thừa, hoá đơn, thanh lý (#65-#68, #72)
  → Đánh giá sau booking thật (#42), hoa hồng ghi nhận/clawback nếu huỷ-hoàn (#67)
```

Quy tắc bất biến của vòng này:

- **Hold trước, cọc mới khoá.** Hold hết hạn tự nhả tài nguyên; chỉ khoản
  cọc đã đối soát từ biến động số dư/sao kê mới chuyển booking sang xác nhận
  chính thức. Ảnh chụp màn hình chuyển khoản không bao giờ là bằng chứng đã
  thu.
- **Báo giá/hợp đồng có phiên bản.** Đổi hạng mục, ngày, số bàn, giá sau khi
  đã duyệt/ký đều đi qua phiên bản mới hoặc phụ lục, hai bên xác nhận lại.
- **Đổi ngày kiểm tra lại từ đầu.** Ngày mới phải trống toàn bộ tài nguyên
  và tính chênh lệch giá mùa vụ trước khi nhả ngày cũ (#64).
- **Huỷ/hoàn theo bậc có sẵn.** Số tiền hoàn tính từ chính sách đã ghi trong
  hợp đồng, tách chi phí đã phát sinh; không thương lượng lại từ con số 0
  (xem [booking-cancellation-refund-policy.md](booking-cancellation-refund-policy.md)).

## 2. Cặp đôi (`COUPLE_OWNER`)

### 2.1. Khởi tạo hồ sơ cưới và kế hoạch (GĐ1)

1. Tạo hồ sơ cưới không cần tài khoản ở bước nháp; đăng ký khi lưu/gửi RFQ.
   Nhập tên hai người, ngày cưới dự kiến (âm/dương), địa phương hai nhà,
   ngân sách tổng, phong cách.
2. Hệ thống sinh các lễ mặc định theo vùng miền/tôn giáo (dạm ngõ, ăn hỏi,
   gia tiên, rước dâu, tiệc hai nhà, lại mặt) để cặp đôi thêm/bớt/đổi tên;
   mỗi lễ đặt ngày/giờ/địa điểm riêng (#15).
3. Checklist tự sinh tính ngược từ ngày từng lễ, gán người phụ trách; ngân
   sách chia hạng mục và bên chi trả (#17, #18).
4. Mời bạn đời và gia đình hai bên với quyền theo phần; mặc định người nhà
   không thấy ngân sách/sổ mừng (#16, #24).
5. Theo dõi tổng quan tiến độ: việc đến hạn, hạng mục chưa có nhà cung cấp,
   đã trả/còn nợ (#34, #33).

### 2.2. Khách mời, thiệp, RSVP, bàn tiệc (GĐ1)

1. Nhập khách theo hộ bằng tay, Excel/CSV hoặc dán danh sách; xem trước và
   xử lý trùng trước khi lưu (#19, #20).
2. Gán khách vào lễ được mời, phía mời, mức ưu tiên; chọn mẫu thiệp, điền
   nội dung/album/lịch trình/bản đồ, bật QR mừng cưới nếu muốn (#21).
3. Gửi link thiệp riêng từng hộ qua Zalo/Messenger; khách RSVP theo lễ, số
   người và nhu cầu ăn uống cập nhật thẳng danh sách (#22).
4. Xếp sơ đồ bàn theo kịch bản dự kiến/bảo đảm/dự phòng; xuất PDF/Excel gửi
   nhà hàng khi chốt (#23, #32).
5. Ngày cưới: QR check-in khách, danh sách đón khách dùng khi mạng yếu;
   sau cưới duyệt album ảnh khách mời và sổ lưu bút (#29, #30).

### 2.3. Tìm và đặt nhà cung cấp (GĐ2 → GĐ3)

1. Tìm/lọc theo danh mục, địa bàn, ngày còn lịch, ngân sách, phong cách,
   đánh giá; lưu shortlist, chia sẻ bản chỉ xem cho gia đình (#35–#37, #47).
2. Gửi RFQ một lần cho nhiều nhà cung cấp cùng nhu cầu; nhận báo giá, so
   sánh hạng mục/điều khoản/tổng chi phí, nhắn tin làm rõ (#39–#41).
3. Chọn báo giá → hold tài nguyên → ký hợp đồng điện tử → đặt cọc VietQR →
   nhận xác nhận chính thức và lịch thanh toán các mốc còn lại (#54, #59–#61).
4. Theo dõi chuẩn bị: hẹn fitting/thử makeup/thử món, nhắc hạn cọc đợt hai,
   chốt số bàn; yêu cầu đổi ngày/hạng mục qua phụ lục (#28, #64).
5. Ngày sự kiện xem run-of-show, xác nhận phát sinh tại chỗ; sau sự kiện
   nghiệm thu, quyết toán, nhận hoá đơn/thanh lý, đánh giá nhà cung cấp
   (#25, #70, #72, #42).

### 2.4. Khi có sự cố

- Muốn huỷ/đổi: gửi yêu cầu trong booking, hệ thống tính tiền hoàn/credit
  theo bậc chính sách và chi phí đã phát sinh, hai bên xác nhận trước khi
  thực hiện (#65).
- Nhà cung cấp huỷ/không thực hiện: nhận thông báo, lựa chọn hoàn tiền +
  hỗ trợ tìm thay thế, mở tranh chấp nếu cần với hồ sơ bằng chứng có sẵn
  (#71).
- Chuyển khoản sai/thiếu: booking ở trạng thái chờ đối soát, hướng dẫn bổ
  sung đúng mã/số tiền; không bị mất hold ngay nếu còn trong thời hạn xử lý
  theo chính sách.

## 3. Thành viên gia đình (`FAMILY_MEMBER`)

1. Nhận lời mời vào hồ sơ cưới, thấy đúng phần được cấp: khách phía nhà
   mình, việc được giao, lịch trình lễ liên quan.
2. Bổ sung khách mời phía nhà mình, cập nhật RSVP hộ người lớn tuổi, xem sơ
   đồ bàn bản được chia sẻ.
3. Không thấy ngân sách, sổ mừng, hợp đồng/booking trừ khi chủ hồ sơ cấp
   quyền riêng; mọi sửa đổi ghi tên người sửa để hai nhà đối chiếu.

## 4. Khách mời (`GUEST`, link token)

1. Mở link thiệp từ Zalo/Messenger, không đăng nhập; chỉ thấy lễ mình được
   mời, địa điểm/bản đồ, lịch trình, đếm ngược (#21, #22).
2. RSVP: đi/không, số người đi kèm, trẻ em, ăn chay/dị ứng, nhu cầu xe đưa
   đón nếu được hỏi; sửa lại được trước hạn RSVP.
3. Gửi lời chúc, mừng cưới qua QR nếu cặp đôi bật (tiền về thẳng tài khoản
   cặp đôi).
4. Ngày cưới quét QR check-in; sau cưới tải ảnh vào album khách mời qua QR
   tại bàn tiệc (#29, #30).
5. Không thấy danh sách khách khác, ngân sách, sổ mừng; link bị thu hồi thì
   không truy cập được nữa.

## 5. Nhà cung cấp (`VENDOR_OWNER` / `VENDOR_MANAGER` / `VENDOR_STAFF`)

### 5.1. Lên nền tảng và mở bán (GĐ2)

1. Đăng ký tổ chức, khai pháp nhân/hộ kinh doanh, địa chỉ, chi nhánh;
   nền tảng xác minh trước khi hồ sơ hiện công khai (#7, #43).
2. Tạo gói dịch vụ/bảng giá theo danh mục, điều kiện gồm/không gồm, phụ phí
   thường gặp; tải portfolio; đặt khu vực phục vụ (#35, #36).
3. Khai lịch khả dụng tài nguyên (nhân sự, sảnh, phòng, váy, xe, thiết bị)
   và chính sách hold/cọc/huỷ trong khung nền tảng (#53, chính sách ở
   [booking-cancellation-refund-policy.md](booking-cancellation-refund-policy.md)).
4. Nhập dữ liệu sẵn có từ Excel: khách, dịch vụ, nhân sự, tồn kho — xem
   trước lỗi, không ghi đè im lặng (#94).

### 5.2. Nhận lead và chốt booking (GĐ2 → GĐ3)

1. Nhận RFQ vào CRM pipeline kèm nguồn; kiểm tra lịch tài nguyên thật trước
   khi báo giá (#39, #73).
2. Gửi báo giá có phiên bản và hạn hiệu lực; theo dõi cặp đôi đã xem, nhắc
   trước hạn; báo giá hết hạn phải xác nhận lại giá (#58).
3. Cặp đôi chọn → hold → hợp đồng điện tử → chờ cọc đối soát; sale không tự
   xác nhận "đã cọc" bằng ảnh chụp, hệ thống báo khi tiền khớp mã (#54, #62).
4. Booking xác nhận: phân công ekip, đặt vật tư/tài nguyên, hẹn fitting/thử
   makeup/thử món/khảo sát, nhắc việc tự động (#74–#76, #90).

### 5.3. Vận hành ngày sự kiện và sau cưới (GĐ4)

1. Trưởng ekip xem lịch ngày, check-in nhân sự/tài nguyên, ghi phát sinh có
   xác nhận của đại diện khách (#70, #77, #86).
2. Theo ngành: studio sao lưu file, gửi gallery chọn ảnh, retouch/duyệt
   album/giao file (#82–#84); váy giao/trả kiểm tra hư hỏng, giặt ủi, hoàn
   ký quỹ (#79, #80); nhà hàng chốt số bàn thực tế, đồ uống, BEO quyết toán
   (#85, #86); makeup theo khuôn mặt và di chuyển (#87); xe theo lộ trình
   (#88); tráp giao nhận/thu hồi vỏ (#89).
3. Quyết toán: thu phần còn lại, hoàn ký quỹ/cọc thừa, xuất hoá đơn, thanh
   lý; lương khoán/hoa hồng nhân sự ghi nhận theo điều kiện (#66, #72, #78).
4. Chăm sóc sau cưới, mời đánh giá, xử lý khiếu nại nếu có; xem báo cáo
   doanh thu/công nợ/hiệu quả sale và lead (#42, #50, #91).

### 5.4. Nhân viên và freelancer

- `VENDOR_STAFF`: xem ca/việc được giao, xác nhận/từ chối phân công, chấm
  công hiện trường, báo sự cố; chỉ thấy dữ liệu cần cho ca của mình.
- `FREELANCER`: duy trì hồ sơ/lịch cá nhân, nhận mời phân công từ nhiều nhà
  cung cấp, xác nhận/từ chối, xem lịch sử việc và khoản khoán; lịch đã xác
  nhận ở một nơi tự chặn trùng ở nơi khác trong nền tảng (#48, #76).

## 6. Quản trị và hỗ trợ nền tảng (`PLATFORM_ADMIN` / `PLATFORM_SUPPORT`)

1. Xác minh nhà cung cấp, duyệt hồ sơ/portfolio/đánh giá, xử lý báo cáo vi
   phạm, thu hồi huy hiệu khi cần (#43, #51).
2. Theo dõi hàng đợi đối soát chưa khớp, giao dịch bất thường, hold kẹt, tín
   hiệu gian lận coupon/đánh giá/lead (#62, #112).
3. Xử lý tranh chấp: mở hồ sơ bằng chứng (báo giá, hợp đồng, chat, đối soát,
   biên bản), yêu cầu bổ sung, ra kết quả trong hạn, thực hiện hoàn/bồi
   thường và clawback hoa hồng nếu có (#65, #67, #71).
4. Đối soát kỳ và chi trả payout cho nhà cung cấp/đối tác, xuất chứng từ
   (#68); quản lý coupon/chiến dịch đồng tài trợ và quảng cáo gắn nhãn
   (#44, #96, #98).
5. Hỗ trợ người dùng theo phân công, mọi can thiệp vào giá/lịch/tiền đều cần
   quyền, lý do và audit; không sửa trực tiếp dữ liệu giao dịch.

## 7. Đối tác giới thiệu (`PARTNER`)

1. Nhận link/mã/QR giới thiệu; khách đến qua kênh đối tác được ghi attribution
   kèm thời hạn và điều kiện ghi nhận (#97).
2. Theo dõi lead/booking/hoa hồng của mình, kỳ đối soát và chi trả; hoa hồng
   bị clawback hiển thị rõ lý do khi booking huỷ/hoàn (#67, #68).
3. Không thấy dữ liệu cá nhân của cặp đôi ngoài mức cần thiết để đối chiếu.
