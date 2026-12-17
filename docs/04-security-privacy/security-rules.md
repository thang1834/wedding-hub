# Quy Tắc Bảo Mật — Wedding Hub

> Trạng thái: thiết kế đích v1.0.0, chưa có code (17/12/2026). Áp dụng cho mọi
> tính năng trong [catalog 112 tính năng](../01-product/feature-catalog.md),
> đặc biệt GĐ0 #4–#6, #9, #11 và lõi giao dịch GĐ3 #53–#72.
> Liên quan: [ma trận RBAC](rbac-permission-matrix.md),
> [quyền riêng tư](privacy-and-compliance.md),
> [kế hoạch kiểm thử bảo mật](security-testing-plan.md),
> [quy tắc backend](../03-backend-data/backend-rules.md),
> [kiến trúc](../03-backend-data/architecture.md).

## 1. Nguyên tắc chung

1. **Mặc định từ chối (deny by default).** Endpoint, trường dữ liệu và file
   không có quy tắc quyền rõ ràng thì không trả về. Thêm tính năng mới phải
   khai báo quyền `resource:action` và phạm vi dữ liệu trước khi merge.
2. **Backend là nơi quyết định.** Frontend Nuxt ẩn nút chỉ để trải nghiệm;
   mọi kiểm tra quyền, trạng thái booking, giá, coupon, lịch trống đều lặp
   lại ở Rust Axum. Không tin `organization_id`, `wedding_id`, giá, tổng tiền,
   trạng thái thanh toán do client gửi.
3. **Cách ly đa tenant là bất biến.** Dữ liệu nhà cung cấp lọc theo
   `organization_id`; dữ liệu cặp đôi lọc theo `wedding_project_id`. Thiếu
   phạm vi trong truy vấn nghiệp vụ là lỗi bảo mật, không phải lỗi hiển thị.
4. **Tiền chỉ đổi trạng thái bằng bằng chứng hệ thống.** Ảnh chụp chuyển
   khoản, tin nhắn Zalo, lời xác nhận miệng không xác nhận đã thu. Chỉ giao
   dịch ngân hàng/cổng thanh toán đã đối soát (#62) hoặc xác nhận tay có
   quyền + lý do + audit mới đổi trạng thái khoản thu.
5. **Không sửa lịch sử.** Báo giá/hợp đồng đã duyệt, audit log, sổ hoa hồng,
   giao dịch thanh toán là bất biến; sửa sai bằng phiên bản mới, phụ lục,
   bút toán đảo ngược.
6. **Ít dữ liệu nhất.** Nhân sự/freelancer/khách mời chỉ thấy phần việc của
   mình; ngân sách và sổ tiền mừng ẩn mặc định với gia đình (#16, #24).
7. **Clean-room.** Không sao chép mã, nội dung, mẫu hợp đồng, ảnh portfolio
   của đối thủ; chỉ học mẫu hình vận hành công khai.

## 2. Mô hình đe dọa

| Tác nhân | Mục tiêu điển hình | Kiểm soát chính |
|---|---|---|
| Khách mời có link thiệp | Xem danh sách khách, sổ mừng, lễ không được mời | Token theo hộ/lễ, phạm vi hẹp, thu hồi được (#22) |
| Cặp đôi/gia đình tò mò | Ngân sách nhà kia, sổ mừng, ghi chú riêng | Quyền theo phần, ẩn mặc định (#16) |
| Nhân viên sale | Xuất danh sách khách/lead, chốt ngoài hệ thống, xem lương người khác | RBAC theo chi nhánh/booking, audit export, ẩn giá vốn |
| Freelancer nhiều studio | Lịch/khách của studio khác, file gallery | Phạm vi theo assignment, hết hạn quyền sau ca |
| Nhà cung cấp cạnh tranh | Giá, lịch trống thật, lead, đánh giá giả | Cách ly tenant, đánh giá chỉ sau booking thật (#42) |
| Kẻ gian coupon/affiliate | Tự giới thiệu, dùng mã nhiều lần, hoa hồng ảo | Giới hạn lượt, attribution, clawback (#44, #67, #97) |
| Kẻ giả mạo thanh toán | Ảnh chụp giả, webhook giả, chuyển thiếu/sai mã | VietQR theo khoản thu, verify webhook, đối soát (#61–#62) |
| Bot/spam | RFQ rác, RSVP rác, dò token, đăng ký hàng loạt | Rate limit, captcha khi cần, token entropy cao |
| Nhân viên nền tảng | Xem dữ liệu khách không lý do | Support không truy cập im lặng, break-glass có audit |
| Tấn công web phổ biến | IDOR/BOLA, XSS, CSRF, SQLi, SSRF, upload độc | Mục 4–8 dưới đây, kiểm thử ở [security-testing-plan](security-testing-plan.md) |

Tài sản cần bảo vệ nhất: lịch tài nguyên ngày đẹp (trùng lịch gây thiệt hại
không khôi phục được), tiền cọc/ký quỹ và sổ đối soát, hợp đồng đã ký, danh
sách khách + sổ tiền mừng, ảnh/video gốc của cặp đôi, thông tin ngân hàng
nhận payout, khóa API/webhook secret.

## 3. Xác thực, phiên đăng nhập

Áp dụng cho #4–#5. Một tài khoản người dùng có thể giữ nhiều vai (cặp đôi,
chủ nhà cung cấp, nhân sự, freelancer, đối tác); vai gắn với membership của
tổ chức/hồ sơ cưới, không gắn cứng vào tài khoản.

- Mật khẩu: băm Argon2id (tham số theo khuyến nghị hiện hành), tối thiểu 10
  ký tự, chặn mật khẩu phổ biến/đã lộ, không ép đổi định kỳ. Không lưu, log
  hay gửi mật khẩu gốc qua email/Zalo.
- Đăng ký xác thực email hoặc SĐT bằng mã OTP 6 số, hạn ≤10 phút, tối đa 5
  lần thử, mã băm khi lưu. Đặt lại mật khẩu dùng token một lần, hạn ≤30 phút,
  vô hiệu mọi refresh token sau khi đổi.
- Access token JWT ngắn hạn (đề xuất 15 phút), ký bằng khóa bất đối xứng,
  chứa `sub`, `session_id`, thời điểm hết hạn; **không** chứa danh sách
  quyền đầy đủ (quyền tra cứu phía máy chủ để thu hồi tức thì khi nhân viên
  nghỉ việc).
- Refresh token xoay vòng (rotation) mỗi lần dùng, lưu bản băm phía máy chủ,
  gắn thiết bị; dùng lại refresh token cũ (reuse detection) → thu hồi toàn
  bộ họ token và cảnh báo người dùng.
- Danh sách thiết bị/phiên, đăng xuất từ xa từng thiết bị và tất cả thiết bị.
- Khóa đăng nhập lũy tiến theo tài khoản + IP khi sai nhiều lần; thông báo
  đăng nhập thiết bị lạ qua email.
- 2FA (TOTP) bắt buộc đề xuất cho `PLATFORM_ADMIN`, `VENDOR_OWNER` khi đổi
  tài khoản nhận tiền/payout; khuyến khích cho mọi vai quản trị.
  *Quyết định mở — cần chủ dự án chốt:* bắt buộc 2FA cho vai nào ở v1.0.0.
- Hành động nhạy cảm yêu cầu xác thực lại (re-auth/OTP): đổi tài khoản ngân
  hàng nhận tiền, xuất dữ liệu hàng loạt, xóa hồ sơ cưới, chuyển quyền chủ
  tổ chức, ký hợp đồng giá trị cao.
- Khách mời (`GUEST`) không có tài khoản: truy cập bằng token link (mục 6),
  không nâng cấp thành phiên đăng nhập.

## 4. Phân quyền và chống IDOR/BOLA

Chi tiết vai/quyền ở [rbac-permission-matrix.md](rbac-permission-matrix.md);
quy tắc thực thi ở đây là bắt buộc cho mọi endpoint (#6).

1. Mọi endpoint khai báo: quyền `resource:action` yêu cầu, loại phạm vi
   (platform / organization / branch / wedding / assignment / token), và
   điều kiện trạng thái nghiệp vụ (ví dụ chỉ hủy booking chưa thực hiện).
2. Kiểm tra theo thứ tự: đã xác thực → có quyền → đối tượng thuộc phạm vi
   của người gọi → điều kiện nghiệp vụ. Đối tượng ngoài phạm vi trả 404
   (không lộ tồn tại) với dữ liệu tenant/cặp đôi; 403 chỉ khi người gọi đã
   biết đối tượng thuộc phạm vi mình nhưng thiếu quyền hành động.
3. ID trong URL/body không bao giờ tự chứng minh quyền. Truy vấn luôn kèm
   điều kiện phạm vi lấy từ phiên/membership, không lấy từ client.
4. Lọc trường theo vai (field-level): cùng một booking, freelancer thấy giờ,
   địa điểm, đầu mối liên lạc của ca mình; không thấy giá bán, giá vốn,
   hoa hồng sale, ghi chú nội bộ của nhà cung cấp.
5. Thay đổi membership/vai có hiệu lực ngay, ghi audit; nhân viên nghỉ việc
   bị thu hồi phiên và quyền gallery/file trong cùng thao tác bàn giao (#90).
6. Không có tài khoản "admin xem tất cả" dùng hằng ngày. `PLATFORM_SUPPORT`
   không truy cập im lặng dữ liệu cặp đôi/nhà cung cấp: cần phiếu hỗ trợ,
   lý do, thời hạn, và hiển thị dấu vết cho chủ dữ liệu (xem ma trận RBAC).

## 5. Cách ly đa tenant

- Mọi bảng nghiệp vụ nhà cung cấp mang `organization_id` (#2); bảng thuộc
  cặp đôi mang `wedding_project_id`; bảng giao dịch nối hai phía (booking,
  quote, contract) mang cả hai và kiểm tra cả hai phía.
- Lớp truy cập dữ liệu (repository) nhận `TenantScope` bắt buộc; không có
  hàm truy vấn nghiệp vụ nào chạy không phạm vi. Kiểm thử tự động quét
  truy vấn thiếu phạm vi và test chéo tenant (mục kiểm thử bảo mật).
- Cache Redis, khóa rate-limit, tên file object storage, kênh thông báo đều
  chứa tiền tố tenant; không dùng chung khóa giữa các tổ chức.
- Job nền chạy theo tenant, mang `organization_id`/`wedding_project_id`
  trong payload và kiểm tra lại khi thực thi; job của tenant A không được
  đọc/ghi dữ liệu tenant B dù payload bị sửa.
- Tìm kiếm marketplace chỉ lộ trường công khai đã duyệt (#35, #43, #51);
  lịch trống công khai hiển thị mức "còn/hết/hỏi thêm", không lộ tên khách,
  giá đã chốt hay lịch nội bộ của nhà cung cấp.

## 6. Token link: thiệp/RSVP, gallery, album khách, ký hợp đồng

Áp dụng #21–#22, #29–#30, #59, #83–#84. Đây là bề mặt tấn công lớn nhất vì
khách mời không đăng nhập.

- Token sinh bằng bộ sinh ngẫu nhiên mật mã, entropy ≥128 bit, không chứa
  ID tuần tự, SĐT hay ngày cưới suy đoán được. Lưu bản băm token phía máy
  chủ; token gốc chỉ hiện trong link gửi đi.
- Phạm vi tối thiểu: token thiệp gắn một hộ khách + các lễ được mời; khách
  chỉ RSVP cho hộ mình, không xem danh sách khách, bàn của hộ khác, ngân
  sách, sổ mừng. Token gallery gắn một gallery + quyền xem/chọn/tải riêng.
- Mỗi token có hạn dùng, thu hồi được từng link và thu hồi hàng loạt (ví dụ
  gửi nhầm nhóm Zalo), xoay token mới không ảnh hưởng link khác.
- Rate limit theo IP + token; dò token thất bại nhiều lần bị chậm dần và
  ghi log; trang lỗi không phân biệt "token sai" với "token hết hạn" cho
  người ngoài.
- Link nhạy cảm (gallery tải file gốc, ký hợp đồng) có thể đặt thêm mã PIN
  hoặc xác thực OTP email/SĐT. *Quyết định mở — cần chủ dự án chốt:* PIN mặc
  định cho gallery hay chỉ tùy chọn.
- Token không xuất hiện trong log, analytics, referrer: đặt
  `Referrer-Policy: no-referrer` cho trang token, che token trong log truy
  cập, không gửi token tới bên thứ ba (bản đồ, font, analytics).
- QR check-in (#29) là mã riêng theo khách, dùng một lần cho mỗi lễ, kiểm
  tra được khi mạng yếu bằng danh sách đã ký tải trước; quét lại báo trùng,
  không tạo bản ghi đến hai lần.
- Album khách qua QR (#30): khách tải ảnh vào hàng chờ duyệt, không xem
  được ảnh chưa duyệt của khách khác, giới hạn dung lượng/tần suất theo
  token, cặp đôi duyệt trước khi hiển thị.

## 7. Tải lên, lưu trữ và tải xuống file

Áp dụng #9, #26, #30, #35, #80, #82–#84, #94.

- Upload trực tiếp lên object storage S3-compatible bằng URL ký ngắn hạn
  (presigned), ràng buộc kích thước, loại nội dung và khóa đối tượng do máy
  chủ cấp; client không tự đặt đường dẫn.
- Kiểm tra phía máy chủ sau upload: magic bytes thật (không tin đuôi file),
  danh sách loại cho phép theo mục đích (ảnh, PDF, Excel/CSV), quét mã độc
  trước khi file được chia sẻ/tải xuống, loại bỏ metadata EXIF vị trí khỏi
  ảnh công khai/portfolio.
- Ảnh biến thể (thumbnail/preview) sinh phía máy chủ; file gốc gallery và
  RAW không bao giờ có URL công khai đoán được — tải qua URL ký hết hạn,
  gắn người/token được phép, ghi audit lượt tải file gốc.
- Chống SVG/HTML chứa script: không phục vụ file người dùng tải lên cùng
  domain ứng dụng; dùng domain media riêng, `Content-Disposition` và
  `Content-Type` an toàn, CSP chặt cho domain media.
- Giới hạn dung lượng theo gói/mục đích; chống zip bomb và ảnh "bom giải
  nén" khi sinh biến thể; job xử lý media chạy cách ly, không có quyền mạng
  thừa.
- Xóa file: xóa mềm theo chính sách lưu trữ ở
  [privacy-and-compliance.md](privacy-and-compliance.md), xóa thật khỏi
  storage và bản sao lưu theo lịch; thu hồi link tải ngay khi quyền bị rút.

## 8. Thanh toán, webhook và đối soát

Áp dụng #60–#68. Nguyên tắc tiền tệ ở
[booking-cancellation-refund-policy.md](../01-product/booking-cancellation-refund-policy.md)
và [external-integrations.md](../03-backend-data/external-integrations.md).

- Mỗi khoản thu có mã đối soát duy nhất, ngắn, không dấu; VietQR riêng từng
  khoản (#61). QR chứa đúng số tiền và nội dung mã; hệ thống vẫn kiểm tra
  số tiền + mã khi tiền về vì người trả có thể sửa nội dung ở app ngân hàng.
- Webhook ngân hàng/cổng thanh toán: xác thực chữ ký/HMAC hoặc IP allowlist
  theo nhà cung cấp, kiểm tra dấu thời gian chống replay, xử lý idempotent
  theo mã giao dịch gốc — webhook gửi lại không cộng tiền hai lần (#62).
- Không khớp mã/số tiền → hàng đợi đối soát thủ công, không tự đoán booking.
  Khớp một phần/thừa/gộp nhiều khoản đều vào hàng đợi với gợi ý, người có
  quyền `payment:reconcile` mới chốt, kèm lý do và audit.
- Tách ba loại tiền không trộn sổ: đặt cọc, thanh toán trước, ký quỹ tài sản
  (#63). Hoàn tiền, clawback hoa hồng (#67), payout (#68) là bút toán riêng,
  không sửa giao dịch gốc.
- Thông tin tài khoản nhận tiền của nhà cung cấp/đối tác: chỉ vai chủ/quản
  trị tổ chức sửa, xác thực lại + thông báo cho chủ tổ chức, thay đổi có
  hiệu lực chậm đề xuất 24 giờ cho payout. *Quyết định mở — cần chủ dự án
  chốt:* thời gian chờ và ngưỡng duyệt hai người.
- Không lưu số thẻ ngân hàng trên hệ thống; nếu sau này nhận thẻ qua cổng
  thanh toán, chỉ lưu token của cổng.
- Mọi thao tác tiền (xác nhận tay, hoàn, điều chỉnh, payout) cần quyền
  riêng, lý do, và đối chiếu bốn mắt (người tạo ≠ người duyệt) trên ngưỡng
  tiền. *Quyết định mở — cần chủ dự án chốt:* ngưỡng bốn mắt.

## 9. Bảo vệ trình duyệt và API

- HTTPS mọi nơi, HSTS; cookie phiên `HttpOnly`, `Secure`, `SameSite=Lax`
  (hoặc `Strict` cho khu quản trị); token trong bộ nhớ ứng dụng thay vì
  `localStorage` nếu dùng Bearer.
- CSRF token cho mọi thay đổi trạng thái bằng cookie; CORS allowlist đúng
  domain web/PWA, không `*` cho endpoint có xác thực.
- CSP chặt cho web app và trang thiệp; nội dung người dùng (lời chúc, mô tả
  nhà cung cấp, đánh giá) luôn escape khi render, kiểm duyệt trước khi công
  khai (#51); link người dùng nhập chỉ cho phép `https:`.
- SQL chỉ qua sqlx tham số hóa; không nối chuỗi SQL. Sắp xếp/lọc theo danh
  sách cột cho phép.
- SSRF: URL người dùng cung cấp (ảnh đại diện từ link, webhook đối tác #102)
  phải qua allowlist/kiểm tra IP đích, chặn địa chỉ nội bộ/metadata cloud,
  giới hạn chuyển hướng và dung lượng tải về.
- Header bảo mật: `X-Content-Type-Options: nosniff`, `Referrer-Policy`,
  `Permissions-Policy` tối thiểu; trang thiệp/gallery token thêm
  `noindex` và chống nhúng iframe lạ.

## 10. Rate limit và chống lạm dụng

Redis (#3) giữ bộ đếm; giới hạn theo tổ hợp IP + tài khoản/token + hành động.

| Hành động | Đề xuất mặc định | Ghi chú |
|---|---|---|
| Đăng nhập/OTP/đặt lại mật khẩu | Chậm dần + khóa tạm | Mục 3 |
| RFQ gửi nhà cung cấp (#39) | Theo cặp đôi/ngày, chống trùng nội dung | Lead rác làm mất niềm tin vendor |
| RSVP/lời chúc/tải ảnh khách | Theo token + IP | Chống spam thiệp |
| Dò token link | Chậm lũy tiến, cảnh báo | Mục 6 |
| Tìm kiếm/lọc marketplace (#37) | Theo IP, cache kết quả công khai | Chống cào dữ liệu giá/lịch |
| Coupon thử mã (#44) | Theo tài khoản + mã | Chống dò mã giảm giá |
| Export dữ liệu | Theo vai + số dòng/ngày | Mục 12 |
| API công khai/webhook (#102) | Theo khóa API + gói thuê bao | GĐ5 |

Vượt giới hạn trả 429 kèm `Retry-After`, không lộ ngưỡng chính xác cho hành
động dò token/mã. Captcha chỉ bật khi tín hiệu lạm dụng, không chặn khách
mời lớn tuổi ở luồng RSVP bình thường.

## 11. Bí mật và cấu hình

- Bí mật (khóa ký JWT, mật khẩu DB/Redis, khóa object storage, webhook
  secret, khóa API đối tác) nằm trong secret manager/biến môi trường của
  môi trường triển khai, không nằm trong git, tài liệu, log hay ảnh chụp.
- Thiếu biến bắt buộc → backend không khởi động (fail-fast, #1), thông báo
  nêu tên biến thiếu, không in giá trị bí mật.
- Xoay khóa định kỳ và ngay khi nhân sự quản trị nghỉ; khóa API của nhà cung
  cấp (#102) băm khi lưu, hiện một lần lúc tạo, thu hồi được từng khóa.
- Môi trường demo/staging không chứa dữ liệu thật, không dùng chung bí mật
  với production; dữ liệu mẫu theo #14.
- Không gửi bí mật/dữ liệu cá nhân cho công cụ AI/analytics bên ngoài ngoài
  phạm vi đã đồng ý (xem [privacy](privacy-and-compliance.md) và
  [analytics-events](../06-operations-customers/analytics-events.md)).

## 12. Audit log và kiểm soát xuất dữ liệu

Áp dụng #11, #32, #91, #94.

- Ghi audit cho: đăng nhập/thu hồi phiên, đổi vai/membership, sửa giá/bảng
  giá, giữ/hủy/đổi lịch, xác nhận thanh toán tay, hoàn tiền, payout, sửa
  tài khoản nhận tiền, duyệt nhà cung cấp/đánh giá, truy cập hỗ trợ
  (break-glass), xuất dữ liệu, tải file gốc gallery, xóa dữ liệu.
- Mỗi bản ghi: người/token thực hiện, vai và phạm vi, đối tượng, hành động,
  giá trị trước/sau (che trường nhạy cảm), thời gian máy chủ, IP/thiết bị,
  lý do nếu bắt buộc. Audit không sửa/xóa được từ ứng dụng; lưu tách khỏi
  dữ liệu nghiệp vụ, sao lưu riêng.
- Xuất Excel/PDF (khách mời, sổ mừng, báo cáo doanh thu, danh sách lead):
  quyền riêng `export:create`, giới hạn số dòng, đóng dấu người xuất + thời
  điểm lên file, link tải hết hạn, ghi audit. Sổ tiền mừng và danh sách
  khách kèm SĐT là export nhạy cảm nhất — chỉ chủ hồ sơ cưới/chủ tổ chức.
- Chống xuất hàng loạt lặng lẽ: cảnh báo khi một tài khoản xuất vượt ngưỡng
  thường lệ; nền tảng xem được báo cáo export theo tổ chức mà không xem nội
  dung file.

## 13. Xử lý sự cố bảo mật

- Kênh báo cáo lỗ hổng riêng cho nhà nghiên cứu; không phạt người báo cáo
  thiện chí. *Quyết định mở — cần chủ dự án chốt:* địa chỉ liên hệ và chính
  sách công bố.
- Sự cố nghi lộ dữ liệu: cô lập (thu hồi phiên/token/khóa), bảo toàn bằng
  chứng audit, đánh giá phạm vi theo tenant, thông báo chủ dữ liệu và cơ
  quan theo nghĩa vụ ở [privacy-and-compliance.md](privacy-and-compliance.md).
- Sự cố trùng lịch/mất tiền do lỗi hệ thống đi theo quy trình tranh chấp
  #71, không xử lý miệng ngoài hệ thống.
- Sau sự cố: viết biên bản nguyên nhân, bổ sung test hồi quy vào
  [test-cases.md](../05-quality-process/test-cases.md), cập nhật sổ rủi ro
  [risk-register.md](../06-operations-customers/risk-register.md).

## 14. Checklist bảo mật cho tính năng mới

- [ ] Khai báo quyền `resource:action`, phạm vi dữ liệu, trường dữ liệu theo vai.
- [ ] Truy vấn có phạm vi tenant/hồ sơ cưới; có test chéo tenant/IDOR.
- [ ] Đầu vào kiểm tra phía máy chủ theo [validation-rules](../02-design-frontend/validation-rules.md); tiền/ngày/giờ theo [conventions](../05-quality-process/conventions.md).
- [ ] Nếu có token link: entropy, hạn, thu hồi, rate limit, che log.
- [ ] Nếu có upload: loại file, quét mã độc, URL ký, EXIF.
- [ ] Nếu chạm tiền/lịch: idempotency, giao dịch nguyên tử, audit, bút toán đảo thay vì sửa.
- [ ] Nếu xuất dữ liệu: quyền export, đóng dấu, audit, giới hạn dòng.
- [ ] Log/metric không chứa mật khẩu, token, SĐT đầy đủ, nội dung sổ mừng.
- [ ] Test bảo mật tương ứng trong [security-testing-plan.md](security-testing-plan.md) đã chạy.

## 15. Quyết định mở

- *Quyết định mở — cần chủ dự án chốt:* 2FA bắt buộc cho vai nào; PIN gallery
  mặc định hay tùy chọn; ngưỡng bốn mắt cho hoàn tiền/payout; thời gian chờ
  khi đổi tài khoản nhận tiền; nền tảng có giữ tiền hộ hay khách trả thẳng
  nhà cung cấp (ảnh hưởng toàn bộ mục 8 và nghĩa vụ pháp lý); kênh báo cáo
  lỗ hổng. Giả định mặc định trong tài liệu này là khách trả thẳng nhà cung
  cấp, nền tảng đối soát và ghi nhận hoa hồng, không giữ tiền hộ.
