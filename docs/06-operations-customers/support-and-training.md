# Hỗ Trợ Và Đào Tạo — Wedding Hub

> Áp dụng toàn catalog, đặc biệt tranh chấp #71, kiểm duyệt #51, đối soát
> #62. Quyền truy cập dữ liệu khi hỗ trợ theo
> [rbac-permission-matrix.md](../04-security-privacy/rbac-permission-matrix.md)
> mục 4.3: không truy cập im lặng.

## 1. Nguyên tắc

- Ưu tiên theo thiệt hại ngày cưới: sự cố sáng ngày cưới, mất lịch ngày đẹp,
  tiền cọc không rõ trạng thái xử lý trước câu hỏi hướng dẫn thông thường.
- Mọi hỗ trợ chạm dữ liệu/tiền/lịch ghi phiếu, lý do, kết quả; không xử lý
  miệng qua kênh cá nhân rồi để hệ thống lệch thực tế.
- Hỗ trợ hướng dẫn chủ dữ liệu tự thao tác; nhân viên nền tảng không sửa
  giá/lịch/thanh toán thay vendor/cặp đôi trừ quyết định phân xử có biên bản.

## 2. Tầng hỗ trợ

| Tầng | Phạm vi | Ví dụ |
|---|---|---|
| Tự phục vụ | Cẩm nang #52, hướng dẫn theo vai, FAQ, trạng thái hệ thống | Cách RSVP, nhập khách, bật lịch |
| Tầng 1 | Tiếp nhận, phân loại, hướng dẫn, kiểm tra trạng thái | Không nhận thông báo, link thiệp hết hạn |
| Tầng 2 | Đối soát chưa khớp, hold/lịch, coupon/hoa hồng, import lỗi | Chuyển khoản sai mã, trùng lịch |
| Tầng 3/kỹ thuật | Sự cố hệ thống, bảo mật, dữ liệu, tích hợp | Webhook hỏng, nghi lộ token |
| Phân xử | Tranh chấp booking #71, kiểm duyệt, gian lận | Vendor hủy sát ngày, đánh giá giả |

Kênh chính thức: trong ứng dụng, email hỗ trợ, điện thoại/Zalo OA khi mở.
*Quyết định mở — cần chủ dự án chốt:* giờ hỗ trợ, kênh khẩn cấp ngày cưới,
SLA công khai theo gói thuê bao #95.

## 3. SLA đề xuất nội bộ

| Mức | Ví dụ | Phản hồi đầu | Mục tiêu xử lý |
|---|---|---|---|
| Khẩn cấp | Sự cố ngày cưới, mất lịch/tiền đang diễn ra, nghi lộ dữ liệu | 30 phút trong giờ trực | Phương án tạm ngay, biên bản sau |
| Cao | Đối soát cọc chưa khớp gần hạn giữ lịch, vendor hủy sát ngày | 2 giờ làm việc | 1 ngày làm việc |
| Trung bình | Import lỗi, coupon/hoa hồng sai, gallery chậm | 1 ngày làm việc | 3 ngày làm việc |
| Thấp | Câu hỏi hướng dẫn, góp ý tính năng | 2 ngày làm việc | Theo đợt phát hành |

SLA là mục tiêu nội bộ v1.0.0, chưa công bố cam kết bồi thường khi chưa chốt.

## 4. Xử lý tranh chấp vận hành (#71)

1. Tiếp nhận hồ sơ: booking, hợp đồng/phụ lục, báo giá phiên bản, lịch sử
   thanh toán/đối soát, tin nhắn trong nền tảng, bằng chứng hai bên nộp.
2. Đóng băng thay đổi liên quan khi cần (không cho sửa lịch sử, payout phần
   tranh chấp tạm giữ theo điều khoản).
3. Hai bên trình bày trong thời hạn; nền tảng đối chiếu dữ kiện hệ thống,
   không dựa ảnh chụp chuyển khoản đơn lẻ.
4. Kết quả: thực hiện tiếp, đổi ngày, hoàn một phần/toàn phần, bồi thường/
   credit, clawback hoa hồng, tìm vendor thay thế khi khả thi.
5. Ghi biên bản quyết định, bút toán tiền tương ứng, thông báo hai bên,
   quyền khiếu nại lại khi có bằng chứng mới.
6. Bài học vận hành đưa vào [risk-register.md](risk-register.md) và test hồi quy.

Nền tảng phân xử trong phạm vi điều khoản đã công bố; tranh chấp vượt thẩm
quyền hướng dẫn cơ quan/tòa án, cung cấp hồ sơ theo yêu cầu hợp pháp.

## 5. Hướng dẫn theo vai

- **Cặp đôi:** tạo hồ sơ nhiều lễ, mời gia đình đúng quyền, nhập khách,
  thiệp/RSVP, ngân sách, RFQ/so sánh báo giá, giữ lịch/cọc, chốt số bàn,
  sổ mừng riêng tư, gallery chọn ảnh.
- **Gia đình:** xem phần được cấp, RSVP hộ khi được nhờ, không thấy ngân
  sách/sổ mừng mặc định và lý do.
- **Khách mời:** mở thiệp, RSVP từng lễ, bản đồ, QR check-in, tải ảnh album,
  yêu cầu sửa/xóa thông tin.
- **Chủ/quản lý nhà cung cấp:** xác minh, storefront/gói giá, lịch tài
  nguyên, lead/báo giá/hold/hợp đồng, đối soát, phân công ekip, tồn kho,
  BEO, báo cáo, import.
- **Nhân sự/freelancer:** lịch ca, xác nhận/từ chối, check-in hiện trường,
  bàn giao file, phiếu lương/hoa hồng của mình.
- **Đối tác:** mã giới thiệu, điều kiện ghi nhận/clawback, payout.

Hướng dẫn viết tiếng Việt, ảnh chụp màn hình cập nhật theo phiên bản, video
ngắn cho luồng khó: lịch tài nguyên, đối soát chưa khớp, sơ đồ bàn, BEO.

## 6. Đào tạo nhà cung cấp

- Buổi khởi động theo [vendor-onboarding.md](vendor-onboarding.md): cấu hình
  lịch/giá/chính sách, chạy thử một booking mẫu từ lead tới quyết toán.
- Đào tạo theo vai: sale (lead/báo giá/hold), điều phối (ekip/run-of-show),
  kế toán (đối soát/hoàn/payout/hóa đơn), studio (gallery/retouch), nhà hàng
  (số bàn bảo đảm/BEO/phát sinh).
- Trước mùa cao điểm: nhắc cập nhật blackout, giới hạn ca nhân sự, buffer
  giặt váy/di chuyển makeup, hạn chốt số bàn.
- Tài liệu đào tạo không chứa dữ liệu khách thật; ví dụ dùng seed demo #14.

## 7. Chất lượng hỗ trợ

- Đo: thời gian phản hồi đầu, thời gian xử lý theo mức, tỉ lệ mở lại, hài
  lòng sau hỗ trợ, tranh chấp theo nguyên nhân.
- Rà soát phiếu break-glass và xác nhận tiền tay hằng tuần; đào tạo lại khi
  phát hiện xử lý ngoài quy trình.
- Câu hỏi lặp lại nhiều → sửa giao diện/hướng dẫn/cẩm nang, không chỉ trả
  lời từng phiếu.
