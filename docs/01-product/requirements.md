# SRS — Đặc tả yêu cầu Wedding Hub

Đặc tả yêu cầu phần mềm (Software Requirements Specification). Phạm vi chuẩn
là [feature-catalog.md](feature-catalog.md): 112 tính năng đánh số cố định
1–112 theo giai đoạn GĐ0–GĐ5. Tài liệu này diễn giải yêu cầu chức năng theo
phía tham gia và giai đoạn, truy vết tới số tính năng; luồng thao tác ở
[user-flows.md](user-flows.md), user story/use case ở
[user-stories-use-cases.md](user-stories-use-cases.md), thuật ngữ ở
[glossary.md](glossary.md), yêu cầu phi chức năng chi tiết ở
[nonfunctional-requirements.md](../05-quality-process/nonfunctional-requirements.md).

> Trạng thái: thiết kế đích khởi tạo 17/12/2026, chưa có mã nguồn. Mọi mặc
> định về giá, tỷ lệ cọc/hoa hồng, thời hạn hold, bậc hoàn tiền là **quyết
> định mở — cần chủ dự án chốt** (xem
> [pricing-and-packages.md](pricing-and-packages.md),
> [booking-cancellation-refund-policy.md](booking-cancellation-refund-policy.md)).

## 1. Quy ước chung

- **Định danh:** thực thể tiếng Anh PascalCase, bảng/cột snake_case, API
  `/api/v1` kebab-case, JSON camelCase, mã lỗi SCREAMING_SNAKE_CASE
  ([api-specification.md](../03-backend-data/api-specification.md),
  [api-error-codes.md](../03-backend-data/api-error-codes.md)).
- **Vai trò:** `PLATFORM_ADMIN`, `PLATFORM_SUPPORT`, `VENDOR_OWNER`,
  `VENDOR_MANAGER`, `VENDOR_STAFF`, `FREELANCER`, `COUPLE_OWNER`,
  `FAMILY_MEMBER`, `GUEST` (link token), `PARTNER`. Ma trận quyền:
  [rbac-permission-matrix.md](../04-security-privacy/rbac-permission-matrix.md).
- **Đa tenant:** mọi dữ liệu nghiệp vụ nhà cung cấp thuộc một
  `Organization` (`organization_id`); truy vấn luôn lọc theo tenant, kiểm
  tra phạm vi dữ liệu chống IDOR ở mọi endpoint.
- **Tiền:** lưu số nguyên đồng (VND), không dùng số thực; hiển thị định dạng
  Việt Nam. Mọi biến động tiền ghi `LedgerEntry`, không sửa trực tiếp số dư.
- **Thời gian:** lưu UTC, hiển thị Asia/Ho_Chi_Minh; ngày lễ hiển thị kèm
  âm lịch. Hạn chót (cọc, chốt số bàn, hold) tính theo giờ nghiệp vụ.
- **Bất biến sau duyệt:** báo giá đã duyệt, hợp đồng đã ký, biên bản đã xác
  nhận không sửa trực tiếp — thay đổi bằng phiên bản mới/phụ lục.
- **Audit:** hành động quản trị, giá, lịch, thanh toán, phân quyền, xuất dữ
  liệu đều ghi `AuditLog` không sửa được.

## 2. GĐ0 — Nền tảng (tính năng 1–14)

### 2.1. Hạ tầng và cấu hình (#1, #2, #3, #9, #13, #14)

- Backend Rust Axum modular monolith duy nhất phục vụ web/PWA và mobile sau
  này; thiếu biến môi trường bắt buộc thì không khởi động (fail-fast), thông
  báo rõ biến nào thiếu.
- PostgreSQL với migration sqlx có phiên bản; Redis cho cache ngắn hạn, hàng
  đợi job nền (thông báo, đối soát, hết hạn hold, nhắc hạn) và giới hạn tần
  suất chống spam RFQ/đăng nhập.
- Media qua object storage tương thích S3: upload trực tiếp bằng URL có ký,
  kiểm tra loại/kích thước file, sinh biến thể thumbnail/preview, quyền truy
  cập theo chủ sở hữu; file riêng tư (hợp đồng, gallery khách) không có URL
  công khai vĩnh viễn.
- Healthcheck, logging cấu trúc, metric; CI kiểm tra tài liệu (link nội bộ,
  catalog đủ 112 mục) và kiểm thử khi có mã nguồn.
- Dữ liệu mẫu demo/seed taxonomy, địa bàn, mẫu checklist; môi trường demo
  không chứa dữ liệu thật.

### 2.2. Tài khoản, phiên, phân quyền (#4, #5, #6, #11)

- Một tài khoản dùng cho nhiều vai: cặp đôi, nhà cung cấp, nhân sự,
  freelancer, đối tác. Đăng ký/đăng nhập bằng email hoặc số điện thoại, xác
  thực, đặt lại mật khẩu qua kênh đã xác thực.
- Phiên JWT: access token ngắn hạn, refresh token xoay vòng, thu hồi theo
  thiết bị, đăng xuất từ xa; đổi mật khẩu thu hồi mọi phiên khác.
- RBAC dạng `resource:action` kèm phạm vi dữ liệu: nhân viên chỉ thấy việc
  được giao, freelancer chỉ thấy lịch của mình, gia đình chỉ thấy phần được
  cấp, khách mời chỉ thấy lễ được mời. Kiểm tra quyền ở backend, không tin
  frontend.
- Audit log cho đăng nhập nhạy cảm, thay đổi giá/lịch/thanh toán/quyền, xuất
  dữ liệu hàng loạt.

### 2.3. Tổ chức, taxonomy, thông báo, frontend khung (#7, #8, #10, #12)

- Tổ chức nhà cung cấp có nhiều chi nhánh; một người thuộc nhiều tổ chức với
  vai khác nhau; chuyển ngữ cảnh tổ chức rõ ràng trên giao diện.
- Taxonomy dùng chung: danh mục dịch vụ cưới (studio, váy, makeup, nhà hàng,
  decor/planner, MC/band, xe, nhẫn, thiệp, tráp, trăng mật…) và địa bàn
  tỉnh/thành, quận/huyện — dùng cho tìm kiếm, gói dịch vụ, báo cáo.
- Thông báo email + trong ứng dụng theo mẫu sự kiện (nhắc hạn cọc/fitting/
  chốt số bàn, đổi lịch, thanh toán, hold sắp hết hạn); Zalo OA/SMS/push bổ
  sung giai đoạn sau qua cùng một hệ mẫu.
- Khung frontend Nuxt 4 + Nuxt UI v4, design system dùng chung; trang công
  khai (nhà cung cấp, danh mục × địa bàn, thiệp) SSR cho SEO và tốc độ mở từ
  Zalo; dashboard responsive/PWA.

## 3. GĐ1 — Cặp đôi lập kế hoạch + thiệp/RSVP (tính năng 15–34)

### 3.1. Hồ sơ cưới nhiều lễ và cộng tác gia đình (#15, #16, #34)

- `WeddingProject` gồm nhiều `WeddingEvent`: dạm ngõ, ăn hỏi, gia tiên,
  rước dâu, tiệc nhà gái, tiệc nhà trai, báo hỷ, lại mặt; mỗi lễ có
  ngày/giờ âm-dương, địa điểm, khách được mời, timeline và nhà cung cấp
  riêng. Đổi ngày một lễ không tự đổi các lễ khác.
- Mời bạn đời và gia đình hai bên cùng quản lý với quyền riêng theo phần:
  xem/sửa khách, việc, lịch trình; ngân sách và sổ mừng mặc định chỉ chủ hồ
  sơ thấy. Thu hồi quyền có hiệu lực ngay, ghi audit.
- Trang tổng quan tiến độ: việc sắp đến hạn, ngân sách đã trả/còn nợ, RSVP
  theo lễ, hạng mục chưa có nhà cung cấp — một màn hình biết còn thiếu gì.

### 3.2. Checklist, ngân sách, giấy tờ, nhắc việc (#17, #18, #24, #26, #27, #28, #31)

- Checklist mẫu theo vùng miền, tôn giáo, quy mô; hạn tính ngược từ ngày
  từng lễ; đổi ngày cưới thì hạn việc chưa làm tự dời theo, việc đã xong giữ
  nguyên lịch sử. Việc có người phụ trách, việc phụ thuộc, bằng chứng hoàn
  thành tuỳ chọn.
- Ngân sách hai nhà theo hạng mục: dự toán, báo giá, đã ký, đã trả, còn nợ,
  bên chi trả (`groom_family`/`bride_family`/`couple`/`shared`); cảnh báo
  vượt ngân sách; hạng mục nối với booking/báo giá thật khi đã đặt (#33),
  số đã trả lấy từ đối soát chứ không nhập tay hai lần.
- Sổ tiền mừng/quà/vàng theo phía nhà, ẩn mặc định, không lộ cho khách mời
  và thành viên gia đình không được cấp quyền.
- Danh sách giấy tờ đăng ký kết hôn dạng checklist nhắc việc; kho tài liệu
  cưới (hợp đồng, báo giá, hoá đơn) có phân quyền. Hệ thống không khẳng định
  tư vấn pháp lý.
- Moodboard ý tưởng/tone màu và ghi chú quyết định hai gia đình; đếm ngược,
  lịch âm/dương, thông tin xem ngày chỉ ở mức tham khảo.
- Nhắc việc tự động theo hạn thật của checklist/booking: cọc, fitting, thử
  makeup/món, chốt số bàn, thanh toán, trả váy/vỏ tráp — không nhắc chung
  chung.

### 3.3. Khách mời, thiệp, RSVP, bàn tiệc (#19–#23, #25, #29, #30, #32)

- Khách theo hộ: một hộ một thiệp, ghi số người đi kèm, trẻ em, ăn chay/dị
  ứng, phía mời, quan hệ, mức ưu tiên, lễ được mời. Nhập từ Excel/CSV và dán
  danh sách: ánh xạ cột, xem trước, phát hiện trùng tên/số điện thoại trước
  khi lưu, không ghi đè im lặng.
- Website cưới/thiệp online: mẫu giao diện, album, lịch trình từng lễ, bản
  đồ, đếm ngược, lời chúc, QR mừng cưới tuỳ chọn (tiền về thẳng tài khoản
  cặp đôi; nền tảng không giữ tiền mừng).
- Link thiệp riêng từng hộ/khách qua Zalo/Messenger: khách chỉ thấy lễ mình
  được mời, RSVP theo từng lễ cập nhật thẳng danh sách khách và kịch bản số
  bàn. Token khó đoán, thu hồi/tạo lại được, không lộ danh sách khách hay sổ
  mừng.
- Sơ đồ bàn kéo thả: sức chứa, nhóm nên/không nên ngồi cùng, kịch bản số bàn
  dự kiến/bảo đảm/dự phòng tính từ RSVP; xuất PDF/Excel gửi nhà hàng kèm
  thời điểm xuất (#32).
- Kịch bản ngày cưới run-of-show theo phút: cue từng đầu mối, người phụ
  trách, phương án dự phòng, dời giờ dây chuyền khi một mốc trễ.
- QR check-in khách mời và danh sách đón khách ngày cưới, dùng được khi mạng
  yếu rồi đồng bộ; album ảnh khách mời qua QR có duyệt trước khi hiện, sổ
  lưu bút.

## 4. GĐ2 — Marketplace (tính năng 35–52)

### 4.1. Hồ sơ, gói dịch vụ, khám phá (#35–#38, #47–#49)

- Hồ sơ nhà cung cấp công khai: giới thiệu, portfolio, khu vực phục vụ, địa
  chỉ/giờ làm, giá từ, điều khoản huỷ tóm tắt, huy hiệu xác minh, đánh giá
  sau booking. Chỉ hồ sơ đã qua kiểm duyệt mới hiện công khai (#43, #51).
- Gói dịch vụ và bảng giá theo danh mục: hạng mục gồm/không gồm, phụ phí
  thường gặp (di chuyển, OT, VAT/phí phục vụ) ghi rõ để báo giá không gây
  sốc chi phí.
- Tìm kiếm/lọc theo địa bàn, ngày còn lịch (khi nhà cung cấp đã bật lịch khả
  dụng), ngân sách, phong cách, đánh giá; trang danh mục × địa bàn tối ưu
  SEO kèm nội dung hướng dẫn (#38, #52).
- Danh sách yêu thích, so sánh nhà cung cấp, chia sẻ shortlist chỉ xem cho
  gia đình; gợi ý nhà cung cấp theo ngân sách/địa điểm/phong cách/lịch trống
  kèm lý do giải thích được, không bán vị trí trá hình.
- Hồ sơ freelancer (photographer, makeup, MC, ban nhạc, đội bê tráp): lịch
  và đánh giá riêng, nhận việc trực tiếp hoặc qua nhà cung cấp.

### 4.2. RFQ, báo giá, nhắn tin, đánh giá (#39–#42, #50)

- RFQ chuẩn hoá: ngày/giờ lễ, địa điểm, quy mô, ngân sách, nhu cầu chi tiết;
  gửi một hoặc nhiều nhà cung cấp; chống spam/trùng lead (giới hạn tần suất,
  phát hiện gửi trùng, xác thực liên hệ trước khi lộ số điện thoại).
- So sánh báo giá cùng cấu trúc: hạng mục, điều khoản, hạn báo giá, tổng chi
  phí gồm/chưa gồm VAT/phí — cặp đôi thấy rõ khoản chưa gồm.
- Nhắn tin trong nền tảng gắn với yêu cầu/booking; thoả thuận quan trọng
  (đổi hạng mục, chốt giá) phải chốt thành báo giá/phụ lục, không chỉ nằm
  trong chat.
- Đánh giá chỉ từ booking thật đã hoàn thành, có kiểm duyệt và quyền phản
  hồi của nhà cung cấp; báo cáo lead cho nhà cung cấp: lượt xem, yêu cầu, tỷ
  lệ/thời gian phản hồi, chuyển đổi lead → báo giá → booking.

### 4.3. Xác minh, khuyến mãi, combo, kiểm duyệt (#43–#46, #51)

- Xác minh nhà cung cấp: pháp nhân/hộ kinh doanh, địa chỉ thật, portfolio;
  huy hiệu tin cậy thu hồi khi vi phạm. Quy trình onboarding:
  [vendor-onboarding.md](../06-operations-customers/vendor-onboarding.md).
- Coupon/khuyến mãi theo nhà cung cấp, danh mục, ngày sự kiện: điều kiện,
  giới hạn lượt toàn hệ thống/theo khách, trần giảm, không cộng dồn hoặc thứ
  tự cộng dồn, **ai chịu chi phí giảm giá** ghi rõ để quyết toán và hoa hồng
  đúng.
- Ưu đãi lịch trống gắn lịch trống thật (ngày thường, giờ trống makeup/
  studio, sảnh còn trống, đặt sớm, phút chót); combo liên kết nhiều nhà cung
  cấp với chia doanh thu/hoa hồng rõ ràng từng đơn vị.
- Kiểm duyệt nội dung/ảnh/đánh giá, hàng đợi duyệt, ẩn nội dung, lịch sử xử
  lý báo cáo vi phạm.

## 5. GĐ3 — Đặt lịch, hợp đồng, thanh toán (tính năng 53–72)

Đây là lõi giao dịch; chính sách chi tiết ở
[booking-cancellation-refund-policy.md](booking-cancellation-refund-policy.md).

### 5.1. Lịch tài nguyên, hold, chống trùng (#53–#57, #64, #69)

- Mọi tài nguyên khan hiếm có lịch riêng: nhân sự (ca, ngày nghỉ, blackout,
  giới hạn ca/ngày, giờ nghỉ tối thiểu), sảnh/phòng (sức chứa, chia khu),
  váy theo chiếc, xe và tài xế tách riêng, thiết bị/đạo cụ, đội thi công.
  Tài nguyên có sức chứa (đội phục vụ, nhiều phòng chụp) không ép thành độc
  quyền 1–1.
- Hold giữ lịch tạm có thời hạn, tự giải phóng khi hết hạn, gia hạn theo
  chính sách; hiển thị phân biệt hold / chưa cọc / đã cọc / lịch nội bộ. Thời
  hạn hold mặc định là quyết định mở kèm đề xuất trong tài liệu chính sách.
- Chống trùng lịch nguyên tử: đặt chỗ gồm `start_at`, `end_at`,
  `buffer_before`, `buffer_after` (chuẩn bị, di chuyển, vệ sinh/giặt, bảo
  trì, setup/tháo dỡ); kiểm tra và ghi trong một transaction, hai yêu cầu
  đồng thời chỉ một thành công, yêu cầu thua nhận lỗi rõ ràng kèm lựa chọn
  thay thế.
- Booking nhiều hạng mục/tài nguyên/địa điểm; máy trạng thái tách năm trục
  thương mại/lịch/thanh toán/sản xuất/quyết toán, trạng thái ngoại lệ gồm
  hết hạn hold, yêu cầu đổi/huỷ, tranh chấp, no-show, nhà cung cấp huỷ.
- Đổi ngày/hạng mục: kiểm tra lại toàn bộ tài nguyên ở ngày mới và tính
  chênh lệch giá mùa vụ **trước khi** nhả ngày cũ; danh sách chờ khi hết lịch
  và thông báo khi có chỗ trống theo thứ tự đăng ký.

### 5.2. Báo giá, hợp đồng, chứng từ (#58, #59, #70, #72)

- Báo giá có phiên bản, phụ lục thay đổi, lịch sử duyệt; báo giá hết hạn
  không đặt cọc được nếu chưa gia hạn/xác nhận lại giá.
- Hợp đồng điện tử theo mẫu từng loại dịch vụ/nhà cung cấp: biến dữ liệu,
  điều khoản tuỳ chọn, bản bất biến sau ký kèm hash, dấu thời gian, nhật ký
  xem/ký, xác thực người ký (OTP/thiết bị; chữ ký số cho giao dịch giá trị
  cao là quyết định mở). Phân biệt xác nhận báo giá, xác nhận giữ lịch, hợp
  đồng dịch vụ, biên bản bàn giao/phát sinh, thanh lý.
- Xác nhận phát sinh tại sự kiện (bàn thêm, đồ uống, giờ kéo dài) ghi tại
  chỗ, đại diện hai bên xác nhận, chốt trước quyết toán; biên nhận, phiếu
  xác nhận và thanh lý sau quyết toán.

### 5.3. Thanh toán, đối soát, hoàn tiền, hoa hồng (#60–#63, #65–#68, #71)

- Lịch thanh toán nhiều mốc (cọc, thanh toán trước, đợt hai, quyết toán) với
  hạn, số tiền, trạng thái từng đợt, nhắc hạn tự động.
- Phân biệt và ghi sổ riêng: **đặt cọc** (`Deposit`), **thanh toán trước**
  (`Prepayment`), **ký quỹ tài sản** (`SecurityDeposit`), hoàn tiền
  (`Refund`) — cách gọi ảnh hưởng chính sách huỷ, thời điểm hoá đơn và kế
  toán, hệ thống không cho nhập một khoản "cọc" mơ hồ.
- VietQR riêng từng khoản thu: đúng số tiền, mã đối soát duy nhất không dấu;
  đối soát tự động khớp mã + số tiền từ biến động số dư/webhook/sao kê,
  chống xử lý trùng webhook, hàng đợi giao dịch chưa khớp (thiếu/thừa/gộp/
  sai nội dung) cho xử lý tay có audit. **Không bao giờ xác nhận đã thu bằng
  ảnh chụp màn hình**; xác nhận tay là ngoại lệ cần quyền, lý do và audit.
- Huỷ booking/hoàn tiền theo bậc thời gian tới ngày sự kiện, tách chi phí đã
  phát sinh không hoàn (vải đã cắt, in ấn, hoa tươi, nguyên liệu, vé địa
  điểm), lựa chọn bảo lưu credit; bậc mặc định là quyết định mở, cấu hình
  được theo nhà cung cấp/dịch vụ trong khung nền tảng.
- Hoá đơn điện tử/chứng từ thu đúng thời điểm theo loại khoản thu, điều
  chỉnh khi hoàn/giảm hạng mục; cảnh báo khoản đã thu chưa xuất hoá đơn.
- Hoa hồng nền tảng/đối tác ghi nhận khi đủ điều kiện (đã thu/hoàn thành/
  hết hạn hoàn), clawback khi huỷ/hoàn; đối soát và chi trả payout theo kỳ,
  ngưỡng chi trả, chứng từ. Ai giữ tiền khách là quyết định mở (mặc định đề
  xuất: khách trả thẳng nhà cung cấp, nền tảng đối soát và thu hoa hồng
  riêng).
- Tranh chấp/khiếu nại: hồ sơ bằng chứng từ booking/hợp đồng/chat/đối soát,
  hạn xử lý, kết quả và bồi thường nếu có; nhà cung cấp tự huỷ có nghĩa vụ
  hoàn tiền/tìm thay thế theo chính sách.

## 6. GĐ4 — Vận hành nhà cung cấp B2B SaaS (tính năng 73–94)

### 6.1. CRM, lịch vận hành, nhân sự, lương (#73–#78, #90, #91)

- CRM lead: nguồn, ngày cưới, ngân sách, trạng thái pipeline, phân công sale,
  lý do mất; chống tranh chấp nguồn khách (một lead một sale phụ trách, lịch
  sử chăm sóc). Khách tự kiếm ngoài nền tảng vẫn nhập được để vận hành và
  tính hoa hồng nội bộ.
- Lịch vận hành chung: tư vấn, fitting, thử makeup/món, khảo sát, ngày thực
  hiện, bàn giao — cùng một lịch với lịch tài nguyên ở GĐ3, không hai nguồn
  sự thật.
- Nhân viên nhiều vai/kỹ năng, khu vực phục vụ, giới hạn ca; phân công ekip
  theo booking với trạng thái mời–xác nhận–từ chối–thay thế–hoàn thành–vắng,
  gồm freelancer; nhân sự đích danh cam kết trong hợp đồng thì thay người
  phải có đồng ý của khách.
- Ca làm, nghỉ phép, chấm công hiện trường, cảnh báo quá tải mùa cưới (giới
  hạn ca/ngày, giờ nghỉ tối thiểu, làm liên tục cuối tuần).
- Lương khoán theo ca/sản phẩm, hoa hồng sale/upsell theo doanh thu đủ điều
  kiện, thưởng/phạt, tạm ứng, kỳ lương và phiếu lương đầu vào; đảo ngược khi
  booking huỷ/hoàn. Nhân viên không thấy lương người khác; giá vốn/lương/
  hoa hồng phân quyền riêng.
- Công việc nội bộ gắn booking, nhắc hạn, bàn giao khi nhân viên nghỉ: thu
  hồi quyền, chuyển booking/file khách, không để dữ liệu nằm ở tài khoản cá
  nhân.

### 6.2. Tồn kho váy và thiết bị (#79–#81, #93)

- Váy/áo dài/vest theo **chiếc vật lý**: serial, size/số đo, màu, chất liệu,
  giá thuê, giá trị thay thế, phụ kiện, vị trí chi nhánh, tình trạng, lịch
  sử thuê/sửa/giặt. Lịch giữ gồm thử, sửa, giao, ngày cưới, trả, giặt/kiểm
  tra, ngày sẵn sàng tiếp theo.
- Fitting ghi số đo/yêu cầu sửa; giao/trả có ảnh tình trạng và checklist phụ
  kiện; kiểm tra hư hỏng/bẩn/mất đồ; khấu trừ ký quỹ phải có dòng chi tiết,
  ảnh bằng chứng và xác nhận.
- Thiết bị, đạo cụ decor, vỏ tráp: tài sản cho thuê có lịch, ký quỹ,
  giao–nhận–thu hồi, bảo trì. Nhiều chi nhánh/thương hiệu và chuyển tài
  nguyên giữa chi nhánh có lịch và người chịu trách nhiệm.

### 6.3. Quy trình theo ngành (#82–#89, #92, #94)

- **Studio:** buổi chụp, shot list, sao lưu file có checksum và nhật ký
  ingest thẻ nhớ; gallery khách hàng/proofing chọn ảnh, bình luận từng ảnh,
  duyệt retouch nhiều vòng; thiết kế album, in ấn, giao file có thời hạn;
  bán thêm ảnh/in là dòng đơn hàng riêng. Hạn chọn ảnh của khách tách khỏi
  SLA giao hàng để tránh tranh chấp.
- **Nhà hàng:** sảnh/ca tiệc, thực đơn, thử món, số bàn dự kiến/bảo đảm/dự
  phòng/thực tế và hạn chốt số bàn; BEO phiếu vận hành dùng chung sale, bếp,
  phục vụ, decor; sơ đồ sảnh; xác nhận phát sinh tại tiệc.
- **Makeup:** booking theo từng khuôn mặt (cô dâu, chú rể, mẹ hai bên, phù
  dâu), thử tone, hồ sơ dị ứng/sản phẩm, lịch di chuyển ekip, dặm lại/thay
  layout.
- **Xe cưới:** lộ trình nhiều điểm, tài xế/biển số, giá theo ca/km, phát
  sinh giờ/km, lịch xe và tài xế tách riêng.
- **Tráp/lễ vật:** cấu hình bộ tráp theo vùng miền, nghiệm thu ảnh trước
  giao, giao nhận/thu hồi vỏ, đội bê tráp theo số người/trang phục/điểm tập
  trung.
- Mẫu báo giá/hợp đồng/kịch bản/checklist riêng của nhà cung cấp có phiên
  bản và biến dữ liệu; nhập dữ liệu từ Excel (khách, dịch vụ, nhân sự, tồn
  kho) với ánh xạ cột, xem trước lỗi, không ghi đè im lặng.
- Báo cáo doanh thu, công nợ, lịch sử dụng tài nguyên, hiệu quả sale theo
  chi nhánh/danh mục/thời gian, xuất đối chiếu có audit.

## 7. GĐ5 — Tăng trưởng nền tảng (tính năng 95–112)

- Gói thuê bao SaaS và giới hạn theo gói áp dụng thật (chi nhánh/thương
  hiệu/sảnh, tính năng mở theo gói); quảng cáo nổi bật gắn nhãn tách khỏi
  xếp hạng chất lượng.
- Đối tác giới thiệu/affiliate/mã khách cũ: attribution link/mã/QR, thời
  hạn ghi nhận, điều kiện ghi nhận, chống tự giới thiệu/gian lận; chiến dịch
  coupon toàn nền tảng đồng tài trợ chia chi phí.
- Trợ lý AI hỏi đáp dựa trên kế hoạch và dữ liệu thật (ngày cưới, ngân sách,
  lịch trống) — không bịa giá/lịch; AI nhập khách, đọc báo giá, gợi ý xếp
  bàn/ngân sách với người dùng duyệt trước khi lưu.
- Ứng dụng di động cho cặp đôi/nhà cung cấp/nhân sự hiện trường (push, QR
  check-in, lịch ekip) dùng chung API; API công khai/webhook cho nhà cung cấp
  tích hợp hệ ngoài (khoá theo tổ chức, ký webhook, rate limit); tích hợp
  Zalo OA, lịch Google/Apple, phần mềm kế toán với kiểm soát xung đột.
- Phân tích thị trường từ dữ liệu giao dịch thật đã ẩn danh/tổng hợp: giá
  trung vị theo địa bàn/danh mục/mùa, nhu cầu, dự báo lịch trống.
- Chăm sóc sau cưới (cảm ơn khách, kỷ niệm, giới thiệu bạn bè), concierge/
  planner người thật hỗ trợ đàm phán/kiểm tra báo giá trên dữ liệu nền tảng,
  đa ngôn ngữ Việt/Anh cho thiệp trước rồi dashboard, storefront tên miền
  riêng, điểm thưởng/hạng thân thiết, bảo hiểm và trăng mật qua đối tác đủ
  điều kiện pháp lý.
- Quản trị nền tảng nâng cao: tín hiệu gian lận coupon/đánh giá/lead, quản
  trị rủi ro, báo cáo điều hành toàn nền tảng.

## 8. Yêu cầu phi chức năng (tóm tắt)

Chi tiết đo được ở
[nonfunctional-requirements.md](../05-quality-process/nonfunctional-requirements.md);
bảo mật ở [security-rules.md](../04-security-privacy/security-rules.md);
quyền riêng tư ở
[privacy-and-compliance.md](../04-security-privacy/privacy-and-compliance.md).

- **Đúng đắn giao dịch:** không trùng lịch tài nguyên, không xác nhận thanh
  toán hai lần cho một giao dịch ngân hàng, không mất hold/booking khi job
  nền chạy lại (idempotency cho webhook, đối soát, hết hạn hold).
- **Hiệu năng cảm nhận:** trang công khai/thiệp SSR mở nhanh trên mạng di
  động; tìm kiếm/lọc nhà cung cấp và lịch trống phản hồi trong ngân sách đã
  định; tải gallery ảnh lớn dùng biến thể kích thước và URL có ký.
- **Khả dụng mùa cưới:** tải đỉnh theo lịch (cuối tuần, ngày đẹp, tháng cao
  điểm) chứ không đều theo tháng; hệ thống chịu được đỉnh RFQ/hold/đối soát
  của ngày đẹp mà không overbook.
- **Bảo mật:** RBAC + phạm vi dữ liệu chống IDOR, mã hoá khi truyền/lưu cho
  dữ liệu nhạy cảm, rate limit chống spam, audit không sửa được, thu hồi
  quyền ngay khi nhân viên nghỉ/thành viên bị loại.
- **Riêng tư:** đồng ý xử lý dữ liệu theo mục đích; dữ liệu khách mời nhập
  bởi cặp đôi không đồng nghĩa đồng ý marketing; sổ mừng/ngân sách/ảnh cưới
  phân quyền mặc định đóng; quy trình truy cập/sửa/xoá dữ liệu.
- **Dùng được khi mạng yếu:** check-in khách/ekip, danh sách bàn, liên hệ
  khẩn cấp, run-of-show hoạt động offline rồi đồng bộ có kiểm soát xung đột.
- **Accessibility:** WCAG AA cho chữ/trạng thái, không truyền đạt chỉ bằng
  màu, vùng chạm đủ lớn trên điện thoại (xem
  [ui-design-rules.md](../02-design-frontend/ui-design-rules.md)).
- **Quan sát được:** log/metric/tracing, cảnh báo đối soát kẹt, hold không
  giải phóng, job nền lỗi; SLO và runbook ở
  [observability-and-slo.md](../06-operations-customers/observability-and-slo.md).

## 9. Truy vết

Mỗi tính năng #1–112 trong catalog phải có: issue riêng, kiểm thử tương ứng
trong [test-plan.md](../05-quality-process/test-plan.md) /
[test-cases.md](../05-quality-process/test-cases.md), và tài liệu liên quan
đã cập nhật trước khi đóng. Tiêu chí nghiệm thu MVP và cổng giai đoạn:
[mvp-acceptance-criteria.md](mvp-acceptance-criteria.md).
