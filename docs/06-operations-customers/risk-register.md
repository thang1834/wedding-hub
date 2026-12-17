# Sổ Rủi Ro — Wedding Hub

> Rà soát mỗi giai đoạn và trước mùa cao điểm. Liên quan:
> [competitor-analysis.md](../01-product/competitor-analysis.md),
> [coding-readiness-checklist.md](../05-quality-process/coding-readiness-checklist.md),
> [support-and-training.md](support-and-training.md).

## 1. Cách dùng sổ

Mỗi rủi ro có: khả năng/tác động (Thấp/Trung bình/Cao), chủ sở hữu vai trò,
biện pháp giảm thiểu, tín hiệu cảnh báo sớm, phương án khi xảy ra. Rủi ro
thành sự cố thật thì mở biên bản, cập nhật biện pháp và test hồi quy; không
xóa rủi ro khỏi sổ, chỉ đổi trạng thái.

## 2. Sổ rủi ro

| # | Rủi ro | K/N | Tác động | Chủ sở hữu | Giảm thiểu | Tín hiệu sớm |
|---|---|---|---|---|---|---|
| R-01 | Con gà quả trứng marketplace: ít vendor thì cặp đôi không đến, ít cặp đôi thì vendor không ở | Cao | Cao | Sản phẩm/vận hành | Mở theo địa bàn + danh mục hẹp, SaaS vận hành vendor có giá trị độc lập, concierge thủ công giai đoạn đầu | RFQ không có báo giá, vendor không cập nhật lịch |
| R-02 | Lịch khả dụng cũ/sai: vendor giữ lịch ngoài hệ thống, quên blackout | Cao | Cao | Vận hành vendor | Bắt buộc bật lịch trước booking, nhắc cập nhật, hạ hiển thị lịch cũ, nhập lịch cũ khi onboarding | Hold bị từ chối vì "đã có khách ngoài" |
| R-03 | Trùng lịch tài nguyên ngày đẹp do lỗi/đua đồng thời | Thấp | Nghiêm trọng | Kỹ thuật | Giao dịch nguyên tử + buffer, test đua TC-001, audit reservation | Xung đột bị chặn tăng, khiếu nại trùng lịch |
| R-04 | Phạm vi 112 tính năng quá rộng, làm dở mọi thứ | Cao | Cao | Chủ dự án/sản phẩm | Cổng giai đoạn GĐ0–GĐ5, P0 vòng giao dịch khép kín trước tăng trưởng | Giai đoạn trễ, tính năng nửa vời không nghiệm thu |
| R-05 | Thanh toán/đối soát sai: tiền về không khớp, xác nhận nhầm, webhook giả | Trung bình | Nghiêm trọng | Kỹ thuật/kế toán | VietQR theo khoản, idempotency, hàng đợi chưa khớp, không xác nhận bằng ảnh chụp | Hàng đợi chưa khớp tuổi cao |
| R-06 | Pháp lý tiền/hóa đơn/hợp đồng: giữ tiền hộ, cọc vs thanh toán trước, hóa đơn sai thời điểm | Trung bình | Cao | Chủ dự án/pháp lý-kế toán | Mặc định trả thẳng vendor, rà soát pháp lý trước GĐ3, phân loại khoản thu | Câu hỏi kế toán vendor không trả lời thống nhất |
| R-07 | Rò rỉ dữ liệu khách/sổ mừng/ảnh | Thấp | Nghiêm trọng | Kỹ thuật/bảo mật | RBAC, token phạm vi hẹp, audit export, break-glass, pentest | Export bất thường, dò token |
| R-08 | Gian lận coupon/affiliate/đánh giá/lead | Cao | Trung bình | Vận hành nền tảng | Giới hạn lượt, chống tự giới thiệu, đánh giá sau booking, clawback, tín hiệu gian lận #112 | Mã dùng bất thường, đánh giá một chiều |
| R-09 | Vendor hủy/sự cố sát ngày cưới | Trung bình | Cao | Vận hành/tranh chấp | Xác minh, điều khoản thay thế/bồi thường, mạng lưới vendor dự phòng, tranh chấp #71 | Vendor phản hồi chậm, đánh giá xấu gần đây |
| R-10 | Mùa vụ/ngày đẹp quá tải hệ thống và nhân sự vendor | Cao | Cao | Kỹ thuật/vận hành | Kiểm thử tải, giới hạn ca, danh sách chờ, trực cao điểm, không phát hành lớn cuối tuần | Độ trễ tăng, ekip quá tải, hold hết hạn hàng loạt |
| R-11 | Cặp đôi dùng một lần rồi rời, chi phí thu hút cao | Cao | Trung bình | Tăng trưởng | Giá trị lập kế hoạch miễn phí, giới thiệu khách cũ #97/#105, đối tác vendor | Kích hoạt thấp, RFQ ít so với hồ sơ tạo |
| R-12 | Vendor ngại công khai giá/lịch, sợ bị so sánh và mất khách quen | Cao | Trung bình | Vận hành vendor | Giá từ + gồm/không gồm, lịch mức còn/hết, CRM/SaaS bù giá trị, đào tạo | Storefront thiếu giá, lịch không bật |
| R-13 | Nhân sự/freelancer nhận việc ngoài hệ thống, hoa hồng tranh chấp | Cao | Trung bình | Vendor/vận hành | Lịch + hoa hồng chỉ tính khi vào hệ thống, lịch sử nguồn lead | Booking ngoài hệ thống phát hiện khi trùng lịch |
| R-14 | Mất/hỏng file ảnh gốc studio | Thấp | Nghiêm trọng | Vendor/kỹ thuật | Ingest checksum, hai bản sao, hạn gallery rõ, sao lưu diễn tập | Upload/ingest lỗi, storage cảnh báo |
| R-15 | Đối thủ lớn sao chép tính năng/giảm giá | Trung bình | Trung bình | Chủ dự án | Khác biệt ở lõi giao dịch + vận hành vendor Việt Nam, tốc độ học từ thí điểm | Đối thủ ra booking/đối soát tương tự |
| R-16 | Phụ thuộc kênh Zalo/email/bản đồ/ngân hàng thay đổi chính sách/API | Trung bình | Trung bình | Kỹ thuật | Đa kênh thông báo, double tích hợp, suy giảm có kiểm soát | Tỉ lệ gửi thất bại, webhook chậm |
| R-17 | AI bịa giá/lịch hoặc nhập sai dữ liệu khách (#99–#100) | Trung bình | Cao | Sản phẩm/kỹ thuật | AI chỉ dựa dữ liệu thật, người duyệt trước khi lưu, ghi nguồn | Khiếu nại gợi ý sai |
| R-18 | Chi phí media/băng thông gallery vượt doanh thu gói | Trung bình | Trung bình | Kỹ thuật/kinh doanh | Biến thể ảnh, hạn lưu trữ, giới hạn gói #95, theo dõi theo tenant | Dung lượng tăng nhanh hơn booking |

## 3. Quyết định phạm vi giảm rủi ro

- Vòng giao dịch khép kín trước: kế hoạch cặp đôi + marketplace tối thiểu +
  lịch/hợp đồng/thanh toán đúng, rồi mới vận hành vendor sâu và tăng trưởng.
- Không giữ tiền hộ, không bảo hiểm tự bán, không tư vấn pháp lý đăng ký kết
  hôn ngoài checklist cho tới khi có đối tác/chuyên gia đủ điều kiện.
- Mở theo cụm địa bàn/danh mục có vendor thí điểm thật thay vì phủ toàn quốc
  mỏng. *Quyết định mở — cần chủ dự án chốt:* cụm mở đầu và tiêu chí mở rộng.

## 4. Rà soát sổ

Hằng quý và sau mỗi sự cố: cập nhật khả năng/tác động theo số liệu thật
(phễu [analytics-events.md](analytics-events.md), tranh chấp, đối soát chưa
khớp, lịch cũ), đóng rủi ro đã hết căn cứ, thêm rủi ro mới từ giai đoạn sắp
mở. Rủi ro mức nghiêm trọng không có biện pháp thì chặn cổng giai đoạn
tương ứng ở [coding-readiness-checklist.md](../05-quality-process/coding-readiness-checklist.md).
