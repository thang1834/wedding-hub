# ADR-0008: Hoa Hồng Marketplace Và Coupon

- Trạng thái: Accepted, tỷ lệ cụ thể là quyết định mở
- Ngày: 2026-12-17

## Bối cảnh (Context)

Doanh thu nền tảng gồm thuê bao SaaS, hoa hồng booking, quảng cáo gắn nhãn,
coupon đồng tài trợ và hoa hồng đối tác giới thiệu. Đối thủ quốc tế bán vị trí
hiển thị với giá không công khai làm vendor mất niềm tin; premium listing không
bảo đảm booking. Coupon cưới gắn lịch trống thật (ngày thường, giờ trống, phút
chót) có giá trị nhưng dễ lạm dụng: tự giới thiệu, dùng nhiều tài khoản, đặt rồi
hủy để giữ giá. Hủy/hoàn tiền phải đảo ngược hoa hồng đã ghi nhận, nếu không sổ
sách sai và tranh chấp payout.

## Quyết định (Decision)

- Hoa hồng chỉ **ghi nhận** (recognize) khi booking đạt điều kiện rõ ràng trong
  hợp đồng nền tảng–nhà cung cấp (mặc định thiết kế: dịch vụ đã thực hiện hoặc
  khoản thanh toán tương ứng đã đối soát và qua thời hạn hủy miễn phí); trước
  đó chỉ là hoa hồng dự kiến. Mọi ghi nhận là bút toán ledger (ADR-0005).
- Hủy/hoàn/giảm hạng mục tạo **clawback**: bút toán đảo ngược tương ứng phần
  hoàn, kể cả khi đã payout thì trừ vào kỳ payout sau; không sửa/xóa bút toán
  gốc. Hoa hồng đối tác giới thiệu (PARTNER) cùng nguyên tắc, attribution bằng
  link/mã/QR, chống tự giới thiệu và trùng attribution (tính năng 97).
- Coupon có rule đầy đủ: phạm vi (nền tảng/danh mục/nhà cung cấp/gói), điều kiện
  ngày sự kiện/ngày đặt, giá trị tối thiểu, số lượt tổng/theo người, khách mới
  hay không, và **bên chịu chi phí giảm giá** ghi rõ từng chiến dịch: nhà cung
  cấp chịu, nền tảng chịu, hoặc chia tỷ lệ đồng tài trợ (tính năng 44, 98).
  Giá cặp đôi trả, số tiền nhà cung cấp nhận và hoa hồng tính trên cơ sở nào
  phải hiển thị minh bạch trước khi xác nhận.
- Ưu đãi lịch trống chỉ phát hành gắn tài nguyên/ngày thật còn trống (ADR-0004);
  hết lịch thì coupon không áp dụng được cho ngày đó (tính năng 45).
- Quảng cáo nổi bật gắn nhãn rõ, tách khỏi xếp hạng chất lượng; không bán vị trí
  trá hình trong gợi ý (tính năng 49, 96). Báo cáo lead cho nhà cung cấp đo
  lead → báo giá → booking để thấy ROI thật (tính năng 50).
- Payout theo kỳ đối soát, ngưỡng tối thiểu, chứng từ chi trả; nhà cung cấp xem
  được từng dòng hoa hồng/clawback/coupon của mình (tính năng 68).

## Quyết định mở — cần chủ dự án chốt

- Tỷ lệ hoa hồng theo danh mục, phí lead (nếu có), tỷ lệ chia chi phí coupon
  đồng tài trợ, ngưỡng/kỳ payout và thời điểm ghi nhận chính thức. Hệ thống cấu
  hình được theo danh mục/nhà cung cấp/chiến dịch, không hard-code một tỷ lệ.

## Hệ quả (Consequences)

- Sổ hoa hồng kiểm chứng được, giảm tranh chấp; đổi lại quy tắc ghi nhận/
  clawback phải viết rõ trong điều khoản nhà cung cấp và đối tác.
- Chống lạm dụng coupon/attribution cần tín hiệu gian lận và hàng đợi rà soát
  (tính năng 112); khóa tài khoản oan phải có đường khiếu nại.

## Phương án đã cân nhắc (Alternatives)

- Thu hoa hồng ngay khi đặt cọc, không clawback: dòng tiền sớm nhưng sai khi
  hủy/hoàn, gây tranh chấp payout; bị loại.
- Chỉ bán listing/quảng cáo như directory truyền thống: doanh thu dễ nhưng không
  chứng minh ROI, lặp điểm yếu đối thủ; chỉ là nguồn phụ có gắn nhãn.
- Coupon giảm giá không ghi bên chịu chi phí: gây tranh cãi quyết toán; bị loại.
