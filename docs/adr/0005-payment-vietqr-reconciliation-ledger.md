# ADR-0005: Thanh Toán VietQR, Đối Soát Tự Động Và Sổ Cái

- Trạng thái: Accepted, trừ quyết định mở về bên giữ tiền (mục dưới)
- Ngày: 2026-12-17

## Bối cảnh (Context)

Thanh toán cưới tại Việt Nam chủ yếu chuyển khoản ngân hàng; xác nhận bằng ảnh
chụp màn hình dễ giả mạo và không đối soát được. Một booking có nhiều mốc tiền:
cọc giữ lịch, thanh toán trước, đợt hai, quyết toán phát sinh, ký quỹ tài sản
(váy/vỏ tráp/thiết bị), hoàn tiền khi hủy/đổi, hoa hồng nền tảng/đối tác, payout
cho nhà cung cấp. Gọi sai tên khoản tiền (đặt cọc / thanh toán trước / ký quỹ)
ảnh hưởng chính sách hủy, thời điểm hóa đơn và kế toán. Tiền mừng của khách mời
là tiền của cặp đôi, tách khỏi doanh thu nhà cung cấp và nền tảng.

## Quyết định (Decision)

- Phân biệt loại khoản thu ngay trong dữ liệu: `deposit` (đặt cọc giao kết),
  `prepayment` (thanh toán trước dịch vụ), `asset_deposit` (ký quỹ tài sản),
  `balance` (quyết toán), `refund`, `commission`, `payout`. Chính sách
  hủy/hoàn/hóa đơn áp theo loại khoản, không theo nhãn hiển thị.
- Mỗi khoản thu có VietQR riêng đúng số tiền và mã đối soát duy nhất ngắn không
  dấu trong nội dung chuyển khoản (tính năng 61). Đối soát tự động khớp mã + số
  tiền từ nguồn sao kê/cổng thanh toán, chống xử lý trùng bằng khóa idempotency;
  giao dịch chưa khớp vào hàng đợi xử lý tay có audit (tính năng 62).
- **Không bao giờ xác nhận thanh toán bằng ảnh chụp màn hình.** Ảnh chụp chỉ là
  bằng chứng hỗ trợ đính kèm; trạng thái "đã trả" chỉ từ đối soát sao kê/cổng
  thanh toán hoặc xác nhận thủ công của người có quyền kèm lý do và audit.
- Mọi biến động tiền ghi vào sổ cái (ledger) bất biến, hai chiều cân đối theo
  tài khoản nội bộ (cặp đôi, nhà cung cấp, nền tảng, đối tác, ký quỹ giữ hộ);
  số dư là kết quả cộng sổ, không sửa trực tiếp. Hoàn tiền/clawback là bút toán
  đảo ngược, không xóa bút toán gốc (liên quan ADR-0008).
- Lịch thanh toán nhiều mốc có hạn trả, nhắc tự động, trạng thái từng đợt
  (tính năng 60); hóa đơn điện tử/chứng từ theo loại khoản và thời điểm quy định
  (tính năng 66), cần rà soát pháp lý/kế toán trước production.
- Tiền mừng/QR mừng chuyển thẳng tài khoản cặp đôi; nền tảng không giữ tiền
  mừng. Sổ tiền mừng là dữ liệu riêng tư của hồ sơ cưới (tính năng 24).

## Quyết định mở — cần chủ dự án chốt

- **Ai giữ tiền cọc/thanh toán của booking**: (a) chuyển thẳng tài khoản nhà
  cung cấp, nền tảng chỉ đối soát và thu hoa hồng riêng; (b) nền tảng/đối tác
  thanh toán được cấp phép giữ hộ (escrow) rồi payout theo mốc; (c) lai theo
  danh mục/giá trị. Lựa chọn này quyết định pháp lý giữ tiền, rủi ro hoàn tiền,
  thuế/hóa đơn và niềm tin marketplace. Cho tới khi chốt, thiết kế ledger hỗ trợ
  cả hai luồng và không mặc định nền tảng giữ tiền khách.

## Hệ quả (Consequences)

- Đối soát tự động giảm tranh chấp "đã chuyển chưa" và là điều kiện để hold
  chuyển thành booking xác nhận (ADR-0004).
- Cần tích hợp nguồn sao kê/cổng thanh toán có webhook/API đáng tin; giao dịch
  sai mã/sai số tiền phải có quy trình xử lý tay và hoàn trả rõ ràng.
- Ledger bất biến làm báo cáo/doanh thu/hoa hồng kiểm chứng được; đổi lại mọi
  sửa sai phải qua bút toán điều chỉnh có người duyệt.

## Phương án đã cân nhắc (Alternatives)

- Xác nhận thủ công bằng ảnh chụp như vận hành Zalo hiện tại: nhanh nhưng giả
  mạo/tranh chấp, không mở rộng được; bị loại làm cơ chế chính.
- Chỉ dùng cổng thanh toán thẻ/ví: phí cao, không khớp thói quen chuyển khoản
  giá trị lớn của tiệc cưới; có thể bổ sung sau cho khoản nhỏ.
- Lưu số dư trực tiếp trên booking không có ledger: đơn giản nhưng không truy
  vết được hoàn/clawback/payout; bị loại.
