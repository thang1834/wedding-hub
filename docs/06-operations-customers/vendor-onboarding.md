# Tiếp Nhận Nhà Cung Cấp — Wedding Hub

> Áp dụng #7, #35–#36, #43, #51, #53, #94–#95. Mục tiêu: nhà cung cấp lên
> sàn với hồ sơ đáng tin, lịch khả dụng thật và khả năng vận hành booking,
> không chỉ có trang giới thiệu đẹp.

## 1. Nguyên tắc

- Chưa xác minh thì chưa hiện công khai; chưa bật lịch khả dụng thật thì
  chưa nhận hold/booking qua nền tảng.
- Chất lượng danh mục quan trọng hơn số lượng: ít nhà cung cấp phản hồi tốt
  hơn nhiều hồ sơ bỏ hoang làm cặp đôi mất niềm tin.
- Nhà cung cấp giữ dữ liệu khách/lương/giá vốn của mình; nền tảng không ép
  công khai thông tin vận hành nội bộ.
- Mọi cam kết với vendor (phí, hoa hồng, SLA, xử lý hủy) ghi trong điều
  khoản/phụ lục, không hứa miệng ngoài hệ thống.

## 2. Các bước tiếp nhận

### Bước 1 — Đăng ký tổ chức (#7)
Tạo tổ chức, chi nhánh, chủ tổ chức, thông tin liên lạc, khu vực phục vụ,
danh mục dịch vụ theo taxonomy (#8). Một người có thể thuộc nhiều tổ chức;
freelancer đăng ký hồ sơ cá nhân (#48) theo luồng rút gọn.

### Bước 2 — Xác minh (#43)
Kiểm tra theo loại hình, *Quyết định mở — cần chủ dự án chốt:* giấy tờ bắt
buộc từng loại hình với rà soát pháp lý:

- Pháp nhân/hộ kinh doanh/cá nhân: giấy đăng ký, mã số thuế nếu có, người
  đại diện khớp tài khoản chủ.
- Địa chỉ cơ sở thật, kênh liên lạc, khu vực phục vụ.
- Portfolio thuộc quyền sử dụng của vendor; ảnh không sao chép đối thủ,
  không dùng ảnh khách chưa đồng ý quảng cáo.
- Tài khoản nhận tiền khớp tổ chức/chủ; thay đổi sau này theo quy tắc xác
  thực lại ở [security-rules](../04-security-privacy/security-rules.md).
- Cam kết điều khoản hủy/đổi, thời gian phản hồi, xử lý sự cố ngày cưới.

Kết quả: đạt → huy hiệu xác minh; chưa đạt → danh sách bổ sung cụ thể; vi
phạm → từ chối/thu hồi huy hiệu có lịch sử (#51).

### Bước 3 — Dựng storefront và gói dịch vụ (#35–#36)
- Giới thiệu, portfolio, khu vực, giờ làm, điều khoản hủy tóm tắt.
- Gói dịch vụ: giá từ, gồm/không gồm, phụ phí thường gặp, VAT/phí đã gồm
  hay chưa, điều kiện ngày đẹp/mùa vụ, hạn báo giá.
- Kiểm duyệt nội dung/ảnh trước công khai; giá "liên hệ" chỉ khi dịch vụ
  thật sự cần khảo sát, kèm lý do.

### Bước 4 — Bật lịch khả dụng (#53)
- Khai báo tài nguyên: nhân sự đích danh, sảnh/phòng, váy theo chiếc, xe,
  thiết bị, đội thi công; ca làm, ngày nghỉ, blackout, buffer chuẩn bị/di
  chuyển/vệ sinh.
- Nhập lịch đã có ngoài hệ thống để tránh trùng ngay từ đầu; lịch miệng
  chưa nhập là rủi ro vendor chịu trách nhiệm khai báo.
- Chỉ khi lịch qua kiểm tra mẫu (tạo hold thử trên dữ liệu kiểm thử) mới bật
  nhận yêu cầu giữ lịch/booking thật.

### Bước 5 — Cấu hình thương mại
Chính sách hold, cọc/thanh toán trước/ký quỹ, bậc hủy/hoàn, đổi ngày, coupon
(#44), mẫu báo giá/hợp đồng (#92), thông tin hóa đơn. Mặc định theo khung
nền tảng ở [booking-cancellation-refund-policy](../01-product/booking-cancellation-refund-policy.md);
vendor chỉnh trong giới hạn cho phép.

### Bước 6 — Nhập dữ liệu và đào tạo
Nhập khách/dịch vụ/nhân sự/tồn kho từ Excel (#94) theo
[data-migration-and-import.md](data-migration-and-import.md). Đào tạo sale/
điều phối/kế toán theo vai ở [support-and-training.md](support-and-training.md):
lead → báo giá → hold → hợp đồng → đối soát → phân công ekip → quyết toán.

### Bước 7 — Vận hành thử và đánh giá
Giai đoạn đầu theo dõi: tỉ lệ phản hồi RFQ, báo giá đúng cấu trúc, hold hết
hạn không xử lý, đối soát chưa khớp, đánh giá sau booking. Vendor phản hồi
kém/lịch cũ bị hạ hiển thị hoặc tạm ẩn theo chính sách công bố, có thông
báo và cơ hội khắc phục.

## 3. Thanh chất lượng danh mục

| Hạng mục | Thanh tối thiểu |
|---|---|
| Hồ sơ | Địa chỉ/khu vực rõ, ảnh thật có quyền dùng, mô tả không sao chép |
| Giá | Giá từ + gồm/không gồm + phụ phí thường gặp + VAT/phí |
| Lịch | Tài nguyên chính đã khai, blackout cập nhật, phản hồi hold đúng hạn |
| Điều khoản | Hủy/đổi/cọc hiển thị tóm tắt khớp hợp đồng mẫu |
| Phản hồi | Mục tiêu đề xuất trả lời RFQ trong 1 ngày làm việc |
| Đánh giá | Chỉ từ booking thật (#42), vendor phản hồi văn minh, không mua đánh giá |

*Quyết định mở — cần chủ dự án chốt:* ngưỡng hạ hiển thị/tạm ẩn và quy trình
khiếu nại của vendor.

## 4. Freelancer và đối tác

- Freelancer (#48): xác minh danh tính, kỹ năng/portfolio, khu vực, lịch cá
  nhân, tài khoản nhận tiền; nhận việc trực tiếp và/hoặc qua studio phân công.
- Đối tác giới thiệu (#97): thỏa thuận attribution, điều kiện ghi nhận hoa
  hồng, clawback, lịch payout, thông tin thuế; chống tự giới thiệu.

## 5. Rời nền tảng / tạm dừng

Vendor tạm dừng nhận booking mới vẫn phải xử lý booking đã xác nhận hoặc thỏa
thuận chuyển giao/hoàn tiền qua tranh chấp #71. Xuất dữ liệu tổ chức theo
[privacy](../04-security-privacy/privacy-and-compliance.md); storefront ẩn,
đánh giá xử lý theo điều khoản đã công bố.
