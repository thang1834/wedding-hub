# Kế Hoạch Kiểm Thử Bảo Mật — Wedding Hub

> Thiết kế đích v1.0.0. Bổ sung cho [test-plan.md](../05-quality-process/test-plan.md)
> và [test-cases.md](../05-quality-process/test-cases.md); quy tắc gốc ở
> [security-rules.md](security-rules.md), quyền ở
> [rbac-permission-matrix.md](rbac-permission-matrix.md).

## 1. Phạm vi và nguyên tắc

- Kiểm thử mọi bề mặt: web/PWA Nuxt, API Rust Axum, token link khách mời,
  webhook thanh toán, upload media, job nền, API công khai (#102, GĐ5),
  ứng dụng Tauri/mobile khi có (#101).
- Ưu tiên rủi ro đặc thù cưới hỏi: trùng lịch tài nguyên, giả mạo thanh
  toán, lộ danh sách khách/sổ mừng, dò token thiệp/gallery, gian lận
  coupon/hoa hồng, xuất dữ liệu trái phép.
- Môi trường kiểm thử dùng dữ liệu giả lập riêng; không kiểm thử xâm nhập
  trên production, không dùng dữ liệu khách thật làm dữ liệu test.
- Lỗi bảo mật mức cao trở lên chặn phát hành (mục 9); không "merge trước sửa
  sau" cho lỗi cách ly tenant, tiền, token.

## 2. Khung tham chiếu

- **OWASP ASVS**: mục tiêu đề xuất Level 2 cho toàn hệ thống, các yêu cầu
  Level 3 chọn lọc cho xác thực quản trị, thanh toán/đối soát, audit và
  quản lý bí mật. *Quyết định mở — cần chủ dự án chốt:* mức ASVS chính thức
  và thời điểm kiểm thử xâm nhập độc lập (đề xuất trước khi mở thanh toán
  thật GĐ3 và định kỳ hằng năm).
- **OWASP API Security Top 10**: tập trung BOLA/IDOR, xác thực hỏng, lộ
  trường dữ liệu thừa, giới hạn tài nguyên, phân quyền chức năng, mass
  assignment, SSRF, cấu hình sai, kiểm kê endpoint, tiêu thụ API không an toàn.
- Mỗi yêu cầu ASVS áp dụng được ánh xạ tới test tự động hoặc checklist thủ
  công; phần không áp dụng ghi lý do, không bỏ trống.

## 3. Cách ly tenant và IDOR/BOLA

Kiểm thử bắt buộc cho mọi endpoint nghiệp vụ (#2, #6):

1. Tạo hai tổ chức nhà cung cấp A/B, hai hồ sơ cưới X/Y, nhân sự/freelancer/
   gia đình ở từng phạm vi; dùng ID của B/Y gọi bằng phiên của A/X cho từng
   thao tác đọc/sửa/xóa/export/tải file → phải 404, không lộ trường nào.
2. Đổi `organization_id`/`wedding_project_id` trong body, query, header,
   payload job nền → máy chủ bỏ qua hoặc từ chối, không đổi phạm vi.
3. Kiểm tra trường thừa: freelancer/gia đình/khách mời nhận response không
   chứa giá vốn, lương người khác, ngân sách, sổ mừng, SĐT khách khác.
4. Mass assignment: gửi thêm trường `role`, `status`, `total_amount`,
   `commission_rate`, `is_verified` khi tạo/sửa → bị bỏ qua, không đổi dữ liệu.
5. Tìm kiếm marketplace và trang công khai không lộ lịch chi tiết, tên
   khách, giá đã chốt, dữ liệu chưa duyệt của nhà cung cấp.
6. Cache/Redis/storage: khóa của tenant A không đọc được bằng ngữ cảnh B;
   URL file ký của A hết hạn/không sửa được sang file B.

## 4. Xác thực, phiên, token link

- Brute force đăng nhập/OTP/đặt lại mật khẩu: khóa lũy tiến, không lộ tài
  khoản tồn tại qua thông báo/thời gian phản hồi.
- Refresh token rotation: dùng lại token cũ → thu hồi họ token; đăng xuất
  thiết bị có hiệu lực ngay; đổi mật khẩu vô hiệu phiên cũ.
- JWT giả mạo: sửa payload, thuật toán `none`, khóa sai, hết hạn, token của
  môi trường khác → từ chối.
- Token thiệp/RSVP/gallery: dò token ngẫu nhiên và token suy từ ID/SĐT/ngày
  cưới → không đoán được, rate limit hoạt động; token thu hồi/hết hạn ngừng
  ngay; token hộ A không RSVP/xem lễ của hộ B; token gallery xem không tải
  được file gốc nếu không cấp quyền tải.
- Token không xuất hiện trong log, analytics, URL chuyển hướng ra ngoài,
  header referrer.
- QR check-in quét lại, QR của lễ khác, QR giả → báo trùng/không hợp lệ,
  không tạo bản ghi đến.

## 5. Logic nghiệp vụ và đua đồng thời

Đây là nhóm lỗi gây thiệt hại thật nhất; test case chi tiết ở
[test-cases.md](../05-quality-process/test-cases.md).

| Tình huống | Kỳ vọng |
|---|---|
| Hai booking cùng giữ một sảnh/váy/photographer cùng giờ | Chỉ một thành công, còn lại lỗi rõ ràng, không trùng lịch |
| Hold hết hạn đúng lúc thanh toán cọc về | Một kết quả duy nhất theo thứ tự giao dịch, không vừa nhả lịch vừa xác nhận |
| Đổi ngày booking nhiều tài nguyên | Kiểm tra toàn bộ tài nguyên mới trước khi nhả ngày cũ; thất bại thì giữ nguyên |
| Coupon dùng đồng thời vượt lượt | Không vượt giới hạn toàn hệ thống/theo khách |
| Tự giới thiệu affiliate, vòng giới thiệu | Không ghi nhận hoa hồng |
| Hủy/hoàn sau khi hoa hồng đã ghi nhận | Clawback đảo ngược, payout không chi phần đã hoàn |
| Giảm số bàn dưới mức bảo đảm | Tính tiền theo mức bảo đảm, không theo số giảm |
| Váy trả về chưa qua giặt/kiểm tra | Không cho thuê tiếp trong buffer vệ sinh |
| Xác nhận phát sinh tại tiệc bởi người không được chỉ định | Từ chối, không vào quyết toán |

Kiểm thử đua bằng yêu cầu song song thật vào API + kiểm tra bất biến trong
PostgreSQL sau test, không chỉ kiểm tra mã HTTP.

## 6. Thanh toán và webhook

- Webhook giả chữ ký, sai dấu thời gian, phát lại (replay), sửa số tiền/mã
  đối soát → từ chối hoặc vào hàng đợi chưa khớp, không xác nhận khoản thu.
- Webhook trùng mã giao dịch gửi nhiều lần, gửi đảo thứ tự, gửi đồng thời
  → cộng tiền đúng một lần (idempotency).
- Chuyển thiếu/thừa/sai nội dung/gộp nhiều khoản/không ghi mã → hàng đợi
  đối soát, booking không tự xác nhận.
- Ảnh chụp chuyển khoản tải lên → chỉ là tài liệu đính kèm, trạng thái tiền
  không đổi.
- Xác nhận tay thiếu quyền/thiếu lý do/tự duyệt của chính mình trên ngưỡng
  → từ chối; xác nhận hợp lệ ghi audit đầy đủ.
- Đổi tài khoản nhận tiền rồi payout ngay → áp dụng thời gian chờ/xác thực
  lại theo [security-rules.md](security-rules.md) mục 8.
- Hoàn tiền vượt số đã thu, hoàn hai lần, hoàn vào tài khoản khác người trả
  không có xác nhận → từ chối.

## 7. Upload, media, nội dung người dùng

- File đổi đuôi (exe→jpg), SVG/HTML chứa script, PDF độc, Excel chứa macro/
  công thức độc khi nhập (#20, #94) → chặn hoặc vô hiệu, không thực thi.
- Ảnh bom giải nén, zip bomb, file vượt giới hạn, upload dở dang → job xử
  lý không sập, không chiếm tài nguyên tenant khác.
- EXIF vị trí bị loại khỏi ảnh công khai; file gốc gallery không có URL
  công khai; link tải hết hạn/thu hồi hoạt động.
- XSS lưu trữ qua lời chúc, mô tả nhà cung cấp, đánh giá, tên khách nhập từ
  Excel → render an toàn trên thiệp, storefront, dashboard, email, PDF xuất.
- SSRF qua URL ảnh/webhook đối tác trỏ địa chỉ nội bộ/metadata → chặn.

## 8. Cấu hình, bí mật, lộ thông tin

- Quét bí mật trong git và artifact build; biến môi trường thiếu → fail-fast
  không in giá trị bí mật.
- Lỗi API không lộ stack trace, SQL, đường dẫn file, tồn tại tài khoản/
  tenant; trang token không phân biệt sai/hết hạn cho người ngoài.
- Header bảo mật, cookie flags, CORS, CSP kiểm tra tự động trên web/PWA và
  trang thiệp/gallery.
- Endpoint kiểm kê: mọi route trong [api-specification.md](../03-backend-data/api-specification.md)
  có quyền khai báo; route không khai báo quyền làm CI đỏ.
- Dependency: quét lỗ hổng Rust/npm trong CI, cập nhật bản vá theo
  [git-and-review-rules.md](../05-quality-process/git-and-review-rules.md).

## 9. Mức độ nghiêm trọng và cổng phát hành

| Mức | Ví dụ | Cổng |
|---|---|---|
| Nghiêm trọng | Chéo tenant, xác nhận tiền giả, trùng lịch gây mất ngày cưới, lộ sổ mừng hàng loạt | Chặn phát hành, sửa + test hồi quy |
| Cao | IDOR một đối tượng, dò được token, leo thang vai, export trái phép | Chặn phát hành tính năng liên quan |
| Trung bình | Rate limit yếu, lộ trường thừa không nhạy cảm, header thiếu | Sửa trong đợt phát hành hoặc có kế hoạch + chủ dự án chấp nhận rủi ro bằng văn bản |
| Thấp | Thông báo lỗi chưa tối ưu, cấu hình cứng nhắc | Ghi backlog, theo dõi |

## 10. Nhịp kiểm thử

- **Mỗi PR:** test quyền/IDOR của endpoint thay đổi, test đua nếu chạm lịch/
  tiền/coupon, quét bí mật + dependency, kiểm tra link tài liệu.
- **Mỗi giai đoạn:** rà soát ASVS phần tính năng mới, kiểm thử token/webhook/
  upload đầy đủ, diễn tập thu hồi phiên/token/khóa.
- **Trước GĐ3 thanh toán thật:** kiểm thử xâm nhập độc lập đề xuất, diễn tập
  đối soát sai lệch và hoàn tiền, rà soát pháp lý thanh toán/hóa đơn.
- **Định kỳ:** rà soát quyền tài khoản nền tảng, export bất thường, khóa API
  không dùng, dependency hết hỗ trợ.

## 11. Ghi nhận và sửa lỗi

Mỗi phát hiện có: mức độ, bước tái hiện trên dữ liệu giả, phạm vi ảnh
hưởng, bằng chứng đã che dữ liệu nhạy cảm, test hồi quy sau sửa, kiểm tra
lại bởi người khác người sửa. Lỗi tái diễn mở lại hồ sơ cũ, không tạo hồ sơ
trùng. Sự cố thật đi theo [security-rules.md](security-rules.md) mục 13 và
[privacy-and-compliance.md](privacy-and-compliance.md) mục 11.

## 12. Quyết định mở

- *Quyết định mở — cần chủ dự án chốt:* mức ASVS chính thức; ngân sách/thời
  điểm pentest độc lập; chương trình thưởng báo cáo lỗ hổng có hay không;
  ngưỡng chấp nhận rủi ro mức trung bình. Mặc định đề xuất: ASVS L2 + chọn
  lọc L3 cho tiền/xác thực quản trị, pentest trước thanh toán thật.
