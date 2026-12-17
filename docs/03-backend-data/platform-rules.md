# Quy Tắc Nền Tảng: Đặt Lịch, Giá, Tiền, Hoa Hồng — Wedding Hub

> Phiên bản 1.0.0 · Thiết kế đích. Đây là nơi chốt công thức tính toán dùng
> chung frontend/backend. Mô hình: [data-model](data-model.md); chính sách
> người dùng nhìn thấy:
> [booking-cancellation-refund-policy](../01-product/booking-cancellation-refund-policy.md),
> [pricing-and-packages](../01-product/pricing-and-packages.md); kiểm tra dữ
> liệu: [validation-rules](../02-design-frontend/validation-rules.md); tính
> năng đánh số theo [feature-catalog](../01-product/feature-catalog.md).
>
> Mọi mặc định số trong tài liệu này là đề xuất thiết kế và ghi rõ
> **Quyết định mở — cần chủ dự án chốt**; khi chốt, cập nhật tại đây và cấu
> hình hệ thống, không hard-code rải rác.

## 1. Nguyên tắc tính toán chung

- Tiền số nguyên VND; tỷ lệ basis point; làm tròn nửa lên về số nguyên VND ở
  bước cuối của từng dòng tiền, không làm tròn trung gian dây chuyền. Tổng
  bằng tổng các dòng đã làm tròn.
- Giá tại thời điểm đặt được chụp lại (price snapshot) vào `booking_items`;
  sửa gói/bảng giá/coupon sau đó không đổi đơn đã duyệt/ký.
- Mọi tính toán tiền/lịch chạy phía máy chủ từ dữ liệu gốc; client chỉ hiển
  thị kết quả máy chủ tính (báo giá, tiền hoàn, chênh lệch đổi ngày).
- Chính sách áp dụng cho một booking là bản chụp chính sách tại thời điểm ký
  (hủy/hoàn, hold, hoa hồng); đổi chính sách sau chỉ áp dụng đơn mới, trừ
  thỏa thuận phụ lục.

## 2. Lịch khả dụng và buffer (53, 55)

- Tài nguyên khả dụng khi: trong giờ phục vụ (`availability_rules`), không
  thuộc blackout/nghỉ/bảo trì, và khoảng chiếm dụng gồm buffer không xung
  đột đặt chỗ đang chặn (`held` còn hạn, `confirmed`).
- Khoảng chiếm dụng = `[starts_at − buffer_before, ends_at + buffer_after)`.
  Buffer mặc định theo loại tài nguyên, ghi đè theo địa điểm/khoảng cách khi
  phân công người/xe/decor:
  - Người (makeup/photographer/MC): di chuyển + setup. Đề xuất mặc định
    buffer trước 45 phút, sau 15 phút — **Quyết định mở — cần chủ dự án chốt**.
  - Váy/trang phục: sau trả cần giặt/kiểm tra. Đề xuất mặc định 24 giờ —
    **Quyết định mở — cần chủ dự án chốt**.
  - Xe: vệ sinh/kết hoa/nạp nhiên liệu. Đề xuất mặc định 60 phút —
    **Quyết định mở — cần chủ dự án chốt**.
  - Sảnh/phòng studio: setup/tháo dỡ/dọn chuyển concept theo quy định venue.
    Đề xuất mặc định 30–120 phút theo loại — **Quyết định mở — cần chủ dự
    án chốt**.
- Tài nguyên sức chứa (đội phục vụ, thiết bị số lượng, bàn ghế): tổng
  `quantity` chồng lấn không vượt `capacity`.
- Giới hạn nhân sự: tối đa ca/ngày và giờ nghỉ tối thiểu theo cấu hình tổ
  chức (77); đề xuất mặc định tối đa 2 ca sự kiện/ngày, nghỉ tối thiểu 8 giờ
  giữa hai ca sáng sớm — **Quyết định mở — cần chủ dự án chốt**. Vượt giới
  hạn chặn phân công hoặc cảnh báo cần quản lý duyệt theo cấu hình.
- Tìm kiếm theo ngày (37) chỉ hiển thị "còn lịch" khi nhà cung cấp bật lịch
  khả dụng và còn ít nhất một tài nguyên phù hợp danh mục trong ngày; không
  hứa giữ lịch cho tới khi hold thành công.

## 3. Hold giữ lịch tạm (54, 69)

- Hold khóa tài nguyên như booking đã xác nhận trong thời hạn của nó; hết
  hạn tự giải phóng, thông báo hai bên, kích hoạt danh sách chờ theo thứ tự.
- Đề xuất mặc định: hold chưa cọc **48 giờ**, gia hạn tối đa 1 lần **24 giờ**
  và chỉ khi không có danh sách chờ cho cùng tài nguyên/ngày —
  **Quyết định mở — cần chủ dự án chốt**. Nhà cung cấp cấu hình được trong
  trần nền tảng cho phép.
- Hold gắn báo giá/dự án cưới cụ thể, không giữ miệng vô danh; một cặp đôi
  giới hạn số hold đồng thời cho cùng danh mục/ngày để chống giữ chỗ ảo —
  đề xuất mặc định tối đa 3 — **Quyết định mở — cần chủ dự án chốt**.
- Chuyển hold thành booking xác nhận yêu cầu: báo giá đã duyệt, hợp đồng đã
  ký (hoặc phiếu xác nhận theo chính sách danh mục), và khoản cọc đã đối
  soát khớp. Thiếu điều kiện thì booking ở trạng thái chờ, hold vẫn đếm ngược.
- Danh sách chờ (69): theo tài nguyên/dịch vụ + ngày; khi có chỗ trống thông
  báo theo thứ tự đăng ký, giữ quyền ưu tiên trong cửa sổ ngắn — đề xuất mặc
  định 4 giờ — **Quyết định mở — cần chủ dự án chốt**; quá cửa sổ chuyển
  người tiếp theo.

## 4. Báo giá, giá và chụp giá (36, 40, 58)

- Tổng báo giá = tổng dòng hạng mục − giảm giá + thuế/phí khai rõ. Mỗi dòng:
  số lượng × đơn giá, gồm/không gồm tường minh; phụ phí thường gặp (di
  chuyển, OT, vé địa điểm, VAT, phí phục vụ) là dòng riêng, không giấu trong
  ghi chú.
- Giá theo mùa/ngày/số lượng (`price_rules`) áp dụng tại thời điểm tạo phiên
  bản báo giá và chụp vào dòng; đổi ngày sang mùa khác tính lại chênh lệch
  theo quy tắc tại ngày mới (64).
- Báo giá có hạn hiệu lực; quá hạn không duyệt được (`QUOTE_EXPIRED`), nhà
  cung cấp gửi phiên bản mới. Mọi sửa đổi sau khi gửi tạo phiên bản mới;
  phiên bản đã duyệt bất biến.
- So sánh báo giá (40) chuẩn hóa cùng cấu trúc dòng và tổng gồm thuế/phí;
  khoản chưa gồm hiển thị cảnh báo, không để tổng thấp giả tạo.

## 5. Coupon và khuyến mãi (44, 45, 98)

- Kiểm tra coupon tại hai thời điểm: khi nhập (phản hồi nhanh) và khi tạo
  booking (quyết định cuối, trong transaction giữ lượt dùng). Hết lượt tại
  thời điểm đặt trả `COUPON_EXHAUSTED`, tính lại tổng không giảm.
- Thứ tự áp dụng: giảm theo hạng mục/gói trước, giảm theo đơn sau; không cộng
  dồn hai coupon cùng loại trừ khi chiến dịch cho phép tường minh; trần giảm
  `max_discount_vnd` áp dụng sau phần trăm.
- Giảm giá tính trước thuế hay sau thuế khai trong coupon; mặc định đề xuất
  giảm trên giá chưa thuế, thuế tính trên giá sau giảm —
  **Quyết định mở — cần chủ dự án chốt** cùng tư vấn kế toán.
- Ai chịu chi phí giảm (`cost_bearer`: nền tảng/nhà cung cấp/chia sẻ) quyết
  định giá quyết toán và hoa hồng: phần nền tảng chịu không trừ doanh thu
  nhà cung cấp khi tính hoa hồng nền tảng; phần nhà cung cấp chịu trừ vào
  căn cứ hoa hồng. Tỷ lệ chia đồng tài trợ khai theo chiến dịch (98).
- Ưu đãi lịch trống (45) gắn tài nguyên/ngày thật; hết lịch thì ưu đãi không
  áp dụng được cho ngày đó.
- Hủy/hoàn booking đảo ngược lượt dùng coupon theo chính sách chiến dịch;
  mặc định đề xuất hoàn lượt nếu hủy trước khi thực hiện —
  **Quyết định mở — cần chủ dự án chốt**.

## 6. Lịch thanh toán và phân biệt loại khoản thu (60, 63)

- Lịch thanh toán gồm các mốc: đặt cọc giữ lịch, thanh toán trước/đợt hai,
  quyết toán sau thực hiện, ký quỹ tài sản tách riêng. Tổng các mốc giá dịch
  vụ bằng tổng hợp đồng; ký quỹ không tính vào giá dịch vụ.
- Đề xuất mặc định tỷ lệ cọc giữ lịch **30%** giá trị hợp đồng, cấu hình theo
  nhà cung cấp/danh mục/mốc thời gian tới ngày sự kiện —
  **Quyết định mở — cần chủ dự án chốt**. Váy thuê ký quỹ đề xuất mặc định
  **50–100% giá thuê** hoặc theo giá trị thay thế — **Quyết định mở — cần
  chủ dự án chốt**.
- Mỗi khoản thu một mã đối soát duy nhất không dấu + VietQR đúng số tiền/nội
  dung (61). Người trả sửa số tiền/nội dung thì giao dịch vào hàng đợi đối
  soát, không tự khớp.
- Khớp tự động khi mã đúng và số tiền bằng khoản còn thiếu. Chuyển thiếu:
  ghi nhận một phần, khoản thu `partially_paid`, nhắc phần còn lại. Chuyển
  thừa/gộp nhiều khoản/không mã: hàng đợi thủ công, người có quyền gán kèm
  lý do + audit. **Không xác nhận tiền bằng ảnh chụp màn hình.**
- Quá hạn khoản cọc: nhắc việc (28), sau cửa sổ ân hạn đề xuất mặc định
  **24 giờ** thì hold/booking chờ cọc bị giải phóng theo chính sách —
  **Quyết định mở — cần chủ dự án chốt**.
- Hóa đơn lập theo loại khoản thu và thời điểm quy định hiện hành (66);
  đặt cọc bảo đảm hợp đồng phân biệt với thanh toán trước trong dữ liệu để
  kế toán xử lý đúng. Chi tiết tích hợp hóa đơn:
  [external-integrations](external-integrations.md).

## 7. Đổi ngày, đổi hạng mục (64)

- Yêu cầu đổi tạo `booking_change_requests`; kiểm tra lại toàn bộ tài nguyên
  ngày mới (gồm buffer/sức chứa/giới hạn nhân sự) trước khi nhả ngày cũ.
  Không đủ lịch thì giữ nguyên booking cũ, trả `RESCHEDULE_NOT_AVAILABLE`.
- Chênh lệch giá = giá theo quy tắc tại ngày mới − giá đã chụp; dương thu
  thêm qua khoản thu mới, âm giảm trừ đợt sau hoặc credit, không hoàn tiền
  mặt tự động trừ khi chính sách cho phép.
- Giới hạn số lần đổi và phí đổi theo chính sách chụp tại ký; đề xuất mặc
  định đổi miễn phí 1 lần trước 30 ngày, sau đó phí **10%** giá trị hạng mục
  đổi — **Quyết định mở — cần chủ dự án chốt**.
- Đổi hạng mục một phần combo tính lại gói, coupon, cọc, hoa hồng từng hạng
  mục; phụ lục hợp đồng ghi thay đổi trước khi thực hiện.

## 8. Hủy, hoàn tiền, credit bảo lưu (65)

- Tiền hoàn tính theo bậc thời gian tới ngày sự kiện trên chính sách chụp
  tại ký, trừ chi phí đã phát sinh có chứng từ tách riêng (vải đã cắt, in
  ấn, hoa tươi, nguyên liệu, vé địa điểm, nhân sự đã giữ).
- Đề xuất mặc định bậc hoàn cọc: hủy trước **90 ngày** hoàn 100% cọc; **30–90
  ngày** hoàn 50% cọc; dưới **30 ngày** không hoàn cọc; thanh toán trước vượt
  cọc hoàn phần chưa thực hiện trừ chi phí đã phát sinh —
  **Quyết định mở — cần chủ dự án chốt**. Cấu hình được theo nhà cung cấp/
  danh mục trong khung nền tảng; chính sách hiển thị trước khi ký.
- Bất khả kháng và nhà cung cấp tự hủy là nhánh riêng: hoàn toàn bộ khoản đã
  thu cho phần chưa thực hiện, hỗ trợ tìm đơn vị thay thế, bồi thường theo
  hợp đồng/tranh chấp (71). Không áp bậc mất cọc cho lỗi nhà cung cấp.
- Bảo lưu credit thay hoàn tiền chỉ khi khách chọn; credit có hạn dùng đề
  xuất mặc định **12 tháng**, gắn nhà cung cấp hoặc nền tảng theo thỏa thuận
  — **Quyết định mở — cần chủ dự án chốt**.
- Hoàn tiền về đúng tài khoản người trả hoặc tài khoản khách xác nhận có
  bằng chứng; thời hạn xử lý đề xuất mặc định **7 ngày làm việc** sau duyệt
  — **Quyết định mở — cần chủ dự án chốt**. Mọi hoàn tiền đảo ngược hoa hồng
  và lượt coupon liên quan.

## 9. Phát sinh tại sự kiện và quyết toán (70, 85, 86)

- Phát sinh (bàn thêm, đồ uống, giờ/km vượt, ảnh vượt gói, khuôn mặt makeup
  thêm) ghi tại chỗ với đơn giá theo bảng giá/phụ lục, đại diện khách xác
  nhận (ký/OTP/ảnh biên bản) trước quyết toán.
- Số bàn tính tiền: tối thiểu bằng số bàn bảo đảm sau hạn chốt; bàn dự phòng
  chỉ tính khi sử dụng hoặc theo điều khoản riêng; số thực tế nghiệm thu tại
  tiệc. Đề xuất mặc định số bảo đảm **90–95%** số dự kiến, hạn chốt **T-7
  đến T-10 ngày** — **Quyết định mở — cần chủ dự án chốt**, cấu hình theo
  nhà hàng/hợp đồng.
- Quyết toán = tổng hợp đồng + phát sinh đã xác nhận − đã thu − giảm trừ đã
  duyệt ± hoàn ký quỹ sau kiểm tra. Đóng quyết toán mới phát hành thanh lý
  (72) và ghi nhận đủ điều kiện hoa hồng.

## 10. Hoa hồng nền tảng, đối tác, nhân viên (67, 78, 97)

- Căn cứ hoa hồng: giá trị dịch vụ đã thu thực tế sau giảm giá do nhà cung
  cấp chịu, không gồm ký quỹ tài sản, không gồm khoản hoàn. Thuế/phí có tính
  vào căn cứ hay không khai trong thỏa thuận; đề xuất mặc định không gồm VAT
  — **Quyết định mở — cần chủ dự án chốt**.
- Đề xuất mặc định hoa hồng nền tảng **8%** theo danh mục cấu hình được;
  hoa hồng đối tác giới thiệu theo thỏa thuận từng đối tác; hoa hồng sale/
  upsell nội bộ theo quy tắc tổ chức — **Quyết định mở — cần chủ dự án chốt**.
- Ghi nhận theo vòng đời: `accrued` khi booking xác nhận → `eligible` khi đủ
  điều kiện (thu đủ/hoàn thành/hết hạn hoàn theo thỏa thuận) → `payable` vào
  kỳ đối soát → `paid`. Hủy/hoàn/giảm hạng mục tạo clawback đảo ngược tương
  ứng phần tiền hoàn, kể cả khi đã chi trả (trừ kỳ sau).
- Attribution đối tác: mã/link/QR/sale ghi nguồn, cửa sổ ghi nhận đề xuất
  mặc định **30 ngày**, chống tự giới thiệu và trùng nguồn theo thứ tự chạm
  đầu tiên còn hiệu lực — **Quyết định mở — cần chủ dự án chốt**.
- Lương khoán/hoa hồng nhân viên chỉ tính trên đơn đủ điều kiện tương tự;
  hủy/đổi đảo ngược ở kỳ lương chưa khóa, điều chỉnh kỳ sau nếu đã khóa (78).

## 11. Đối soát và chi trả payout (62, 68)

- Kỳ đối soát đề xuất mặc định **tuần**, ngưỡng chi trả tối thiểu **500.000
  VND**, dưới ngưỡng cộng dồn kỳ sau — **Quyết định mở — cần chủ dự án chốt**.
- Payout chỉ gồm hoa hồng `payable` và khoản nền tảng thu hộ nếu có mô hình
  giữ tiền hộ được chốt riêng; mỗi kỳ có chứng từ, tài khoản nhận chụp tại
  thời điểm chi, trạng thái thành công/thất bại và đường xử lý lại.
- Đối soát ba chiều định kỳ: giao dịch ngân hàng ↔ khoản phải thu ↔ sổ cái;
  chênh lệch vào hàng đợi xử lý, không tự điều chỉnh sổ cái im lặng.

## 12. Đánh giá, xếp hạng, gợi ý (42, 49, 96)

- Chỉ booking hoàn thành của chính khách mới đánh giá được, một đánh giá mỗi
  booking, qua kiểm duyệt; nhà cung cấp phản hồi công khai.
- Điểm xếp hạng dùng đánh giá đã duyệt, tỷ lệ phản hồi RFQ, tỷ lệ hủy phía
  nhà cung cấp, độ đầy đủ hồ sơ; quảng cáo trả phí gắn nhãn và không cộng vào
  điểm chất lượng. Trọng số cụ thể là cấu hình nền tảng, thay đổi có ghi nhật
  ký — **Quyết định mở — cần chủ dự án chốt** trước khi mở quảng cáo (96).
- Gợi ý hiển thị lý do (ngân sách, địa bàn, phong cách, còn lịch); không bán
  vị trí trá hình trong gợi ý.

## 13. Giới hạn thuê bao và chống gian lận (95, 112)

- Giới hạn gói SaaS (chi nhánh, thành viên, sảnh, dung lượng gallery) kiểm
  tra tại thời điểm tạo đối tượng; vượt trả `PLAN_LIMIT_EXCEEDED`, không khóa
  dữ liệu hiện có.
- Tín hiệu gian lận coupon/đánh giá/lead/giới thiệu ghi `fraud_signals`;
  hành động khóa/hủy hoa hồng do người có quyền quyết định kèm bằng chứng,
  không tự động khóa chỉ từ một tín hiệu yếu.

## 14. Bảng quyết định mở tổng hợp

| Chủ đề | Đề xuất mặc định | Mục |
|---|---|---|
| Hold chưa cọc / gia hạn | 48 giờ / +24 giờ một lần | 3 |
| Cửa sổ ưu tiên danh sách chờ | 4 giờ | 3 |
| Cọc giữ lịch | 30% hợp đồng | 6 |
| Ký quỹ váy | 50–100% giá thuê | 6 |
| Ân hạn quá hạn cọc | 24 giờ | 6 |
| Phí đổi ngày | Miễn phí 1 lần trước 30 ngày, sau đó 10% | 7 |
| Bậc hoàn cọc | 100% trước 90 ngày, 50% 30–90 ngày, 0% dưới 30 ngày | 8 |
| Hạn credit bảo lưu | 12 tháng | 8 |
| Thời hạn hoàn tiền | 7 ngày làm việc sau duyệt | 8 |
| Số bàn bảo đảm / hạn chốt | 90–95% dự kiến / T-7 đến T-10 | 9 |
| Hoa hồng nền tảng | 8%, không gồm VAT/ký quỹ | 10 |
| Cửa sổ attribution đối tác | 30 ngày | 10 |
| Kỳ payout / ngưỡng | Tuần / 500.000 VND | 11 |
| Buffer tài nguyên | Theo loại, mục 2 | 2 |
| Giới hạn ca nhân sự | 2 ca/ngày, nghỉ tối thiểu 8 giờ | 2 |

Khi chủ dự án chốt từng dòng, ghi ngày chốt và giá trị cuối tại đây, đồng bộ
[booking-cancellation-refund-policy](../01-product/booking-cancellation-refund-policy.md)
và [pricing-and-packages](../01-product/pricing-and-packages.md), rồi mới
code cấu hình tương ứng. Vận hành đối soát/onboarding xem
[vendor-onboarding](../06-operations-customers/vendor-onboarding.md) và
[support-and-training](../06-operations-customers/support-and-training.md).
