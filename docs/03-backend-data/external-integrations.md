# Tích Hợp Bên Ngoài — Wedding Hub

> Phiên bản 1.0.0 · Thiết kế đích. Kiến trúc: [architecture](architecture.md);
> module cổng tích hợp: [module-detail](module-detail.md); quy tắc tiền/lịch:
> [platform-rules](platform-rules.md); tính năng đánh số theo
> [feature-catalog](../01-product/feature-catalog.md). Tài liệu này không
> chứa khóa bí mật, tài khoản hay thông tin đăng nhập thật.

## 1. Quy tắc chung cho mọi tích hợp

- Mọi gọi hệ ngoài qua adapter trong module `integrations`; quy tắc nghiệp
  vụ nằm ở module gọi, adapter chỉ dịch giao thức và lỗi.
- Mỗi tích hợp có: timeout, thử lại backoff cho lỗi tạm thời (không thử lại
  thao tác tiền không idempotent), circuit breaker, log có cấu trúc không lộ
  bí mật/dữ liệu cá nhân, metric thành công/thất bại/độ trễ.
- Webhook vào kiểm chữ ký + dấu thời gian chống phát lại, idempotent theo mã
  sự kiện nhà cung cấp, trả nhanh và xử lý nặng qua hàng đợi.
- Bí mật (khóa API, chứng thư ký số, mật khẩu ngân hàng/dịch vụ) nằm ở kho bí
  mật của môi trường triển khai theo tổ chức/môi trường; không trong mã
  nguồn, tài liệu, log hay API trả về. Xoay khóa theo quy trình ở
  [security-rules](../04-security-privacy/security-rules.md).
- Mỗi tích hợp bắt buộc có **đường dự phòng thủ công** để vận hành không dừng
  khi nhà cung cấp sập: xác nhận tay có lý do + audit, nhập sao kê, gửi email
  thay Zalo, ký scan thay ký số, xuất hóa đơn thủ công lưu số tra cứu.
- Chọn nhà cung cấp cụ thể là quyết định mua sắm/pháp lý riêng; tài liệu này
  chốt giao diện và hành vi, không chốt thương hiệu. Nhà cung cấp được chọn
  ghi vào [research-references](../01-product/research-references.md) và ADR
  tại [adr/README](../adr/README.md) khi ký.

## 2. VietQR và đối soát ngân hàng (61, 62)

- **Tạo QR**: mỗi khoản phải thu sinh VietQR động chứa tài khoản nhận của bên
  thụ hưởng (nhà cung cấp hoặc nền tảng theo `payee_type`), số tiền đúng
  khoản còn thiếu và nội dung mã đối soát duy nhất không dấu. Tạo QR không
  đồng nghĩa đã thu tiền.
- **Nhận biến động**: ưu tiên API/webhook biến động số dư của ngân hàng hoặc
  nhà cung cấp đối soát được ủy quyền; dự phòng nhập sao kê điện tử theo kỳ
  và gán tay trong hàng đợi đối soát.
- **Khớp giao dịch**: mã đối soát đúng + số tiền khớp khoản còn thiếu thì tự
  khớp, ghi sổ cái idempotent theo mã giao dịch ngân hàng. Sai mã/thiếu/
  thừa/gộp nhiều khoản vào hàng đợi thủ công (`PAYMENT_AMOUNT_MISMATCH`,
  `PAYMENT_CODE_NOT_FOUND`). **Không xác nhận tiền bằng ảnh chụp màn hình.**
- **Chống trùng**: ràng buộc duy nhất `(provider, provider_txn_id)`; webhook
  gửi lại trả kết quả cũ.
- **Bảo mật**: kiểm chữ ký webhook, danh sách IP nếu nhà cung cấp hỗ trợ,
  không lưu thông tin đăng nhập ngân hàng cá nhân của nhà cung cấp; tài khoản
  nhận chi trả lưu dạng chụp có che một phần khi hiển thị.
- **Dự phòng**: nhà cung cấp chưa kết nối ngân hàng vẫn dùng QR tĩnh đúng tài
  khoản + mã đối soát trong nội dung, đối soát tay từ sao kê; trạng thái
  booking chỉ xác nhận sau đối soát.

## 3. Thông báo: email, Zalo OA, SMS, push (10, 28, 101, 103)

| Kênh | Dùng cho | Ghi chú |
|---|---|---|
| Trong ứng dụng | Mọi sự kiện nghiệp vụ | Kênh gốc, luôn ghi bản ghi thông báo |
| Email | Xác thực, hợp đồng, hóa đơn, nhắc hạn quan trọng | Mẫu theo sự kiện, liên kết sâu về đúng đối tượng |
| Zalo OA | Nhắc cọc/fitting/chốt số bàn, gửi thiệp/RSVP nhắc | Cần OA và đồng ý theo chính sách nền tảng Zalo; mẫu tin theo quy định nhà cung cấp |
| SMS | OTP, nhắc khẩn khi kênh khác thất bại | Chi phí theo tin, giới hạn tần suất chống spam |
| Push (PWA/mobile) | Lịch ekip, check-in, thay đổi giờ | Chỉ khi người dùng cho phép |

- Đồng ý marketing tách khỏi thông báo vận hành; khách mời nhập từ danh sách
  cặp đôi không mặc định nhận marketing. Xem
  [privacy-and-compliance](../04-security-privacy/privacy-and-compliance.md).
- Thất bại một kênh chuyển kênh dự phòng theo mức quan trọng; không gửi trùng
  cùng sự kiện nhiều kênh cùng lúc trừ sự kiện tiền/lịch quan trọng.
- Mẫu thông báo có phiên bản, biến dữ liệu kiểm tra; không chèn dữ liệu nhạy
  cảm (số tiền mừng, toàn bộ danh sách khách) vào tin nhắn.

## 4. Bản đồ và chỉ đường (21, 22, 37)

- Nhúng bản đồ địa điểm lễ/nhà cung cấp, nút mở ứng dụng chỉ đường, khoảng
  cách di chuyển ước tính phục vụ buffer phân công ekip/xe.
- Địa chỉ nhà hai bên là dữ liệu riêng tư: chỉ hiện cho khách được mời lễ đó
  và ekip được giao; trang công khai chỉ hiện địa bàn/địa chỉ gian hàng nhà
  cung cấp đã công bố.
- Dự phòng khi dịch vụ bản đồ lỗi: hiển thị địa chỉ văn bản + liên kết chỉ
  đường theo tọa độ/địa chỉ đã lưu, không chặn RSVP/booking.

## 5. Ký điện tử và dấu thời gian (59)

- Mức xác thực theo giá trị/rủi ro giao dịch: click xác nhận + OTP email/SĐT
  cho phiếu xác nhận giá trị thấp; chữ ký số có chứng thư của tổ chức cung
  cấp dịch vụ tin cậy cho hợp đồng giá trị cao khi chủ dự án chốt ngưỡng —
  **Quyết định mở — cần chủ dự án chốt**.
- Dù mức nào, hệ thống lưu bản bất biến sau ký, hash nội dung, dấu thời gian,
  IP/thiết bị, nhật ký xem/ký trong `signature_evidence`.
- Dự phòng: ký tay scan/upload cho nhà cung cấp chưa dùng ký số, ghi rõ mức
  độ xác thực thấp hơn; không giả danh mức ký số.
- Phụ lục thay đổi ký theo cùng mức tối thiểu của hợp đồng gốc.

## 6. Hóa đơn điện tử và kế toán (66, 103)

- Kết nối nhà cung cấp hóa đơn điện tử của từng vendor hoặc xuất thủ công và
  lưu số hóa đơn/link tra cứu; nền tảng không tự xuất hóa đơn thay vendor khi
  chưa rõ bên bán/bên thu tiền/trách nhiệm thuế.
- Dữ liệu hóa đơn phân biệt đặt cọc bảo đảm, thanh toán trước, quyết toán,
  ký quỹ, hoàn tiền để lập đúng thời điểm theo quy định hiện hành; hóa đơn
  điều chỉnh/thay thế khi giảm hạng mục/hủy/hoàn.
- Đồng bộ phần mềm kế toán (103) theo chiều xuất chứng từ/đối soát, có khóa
  chống trùng và báo cáo lệch; không ghi ngược vào sổ cái Wedding Hub từ hệ
  kế toán ngoài nếu chưa có quy trình duyệt.
- Cảnh báo khoản đã thu nhưng chưa xuất hóa đơn đúng thời điểm trong báo cáo
  nhà cung cấp.

## 7. Object storage và xử lý media (9, 83, 84)

- Object storage S3-compatible: tải lên/tải xuống qua URL ký có hạn, phân
  vùng khóa theo tổ chức/dự án cưới, biến thể thumbnail/preview cho ảnh,
  lớp lưu trữ lạnh cho file gốc studio theo chính sách lưu giữ.
- Kiểm loại file/kích thước/checksum khi xác nhận tải lên; quét mã độc tài
  liệu; gallery và file giao khách hết hạn tự thu hồi quyền tải.
- Sao lưu và khôi phục theo
  [deployment-and-operations](../06-operations-customers/deployment-and-operations.md);
  mất object storage không được làm mất bản ghi booking/thanh toán.

## 8. Lịch ngoài và API/webhook công khai (102, 103)

- Đồng bộ lịch Google/Apple hai chiều có kiểm soát xung đột: lịch Wedding
  Hub là nguồn sự thật cho đặt chỗ tài nguyên; sự kiện ngoài nhập vào dạng
  blackout/bận, không tự tạo booking.
- API công khai cho nhà cung cấp: khóa API theo tổ chức (chỉ lưu hash), phạm
  vi quyền tối thiểu, giới hạn tần suất, nhật ký gọi; chỉ phơi bày dữ liệu
  của chính tổ chức đó.
- Webhook ra: ký chữ ký, thử lại backoff, hàng đợi chết, trang xem lịch sử
  gửi cho nhà cung cấp; payload không chứa dữ liệu cá nhân thừa.

## 9. AI (99, 100)

- Trợ lý hỏi đáp và AI nhập liệu/gợi ý chạy qua cổng AI có kiểm soát: chỉ
  truy xuất dữ liệu người dùng được phép thấy (kế hoạch, ngân sách, lịch
  trống thật), không bịa giá/lịch; kết quả AI luôn qua người dùng duyệt
  trước khi lưu.
- Không gửi dữ liệu nhạy cảm không cần thiết (sổ mừng, số điện thoại khách
  hàng loạt, thông tin ngân hàng) cho nhà cung cấp AI; ghi nhật ký mục đích
  và đồng ý xử lý theo
  [privacy-and-compliance](../04-security-privacy/privacy-and-compliance.md).
- Dự phòng khi AI lỗi/tắt: mọi luồng chính (kế hoạch, RFQ, booking, RSVP)
  hoạt động đầy đủ không cần AI.

## 10. Đối tác liên kết: bảo hiểm, trăng mật, quà cưới (110, 111)

- Chỉ giới thiệu đối tác đủ điều kiện pháp lý cho bảo hiểm sự cố/hủy cưới;
  Wedding Hub không tự bán bảo hiểm khi chưa có giấy phép.
- Danh mục liên kết (trăng mật, lưu trú khách, quà cưới) tách khỏi lõi vận
  hành ngày cưới; attribution và hoa hồng theo quy tắc đối tác ở
  [platform-rules](platform-rules.md).

## 11. Checklist đưa một tích hợp vào vận hành

- [ ] Adapter có timeout/thử lại/circuit breaker và mã lỗi ánh xạ trong
      [api-error-codes](api-error-codes.md)?
- [ ] Webhook kiểm chữ ký, chống phát lại, idempotent?
- [ ] Bí mật ở kho bí mật môi trường, có quy trình xoay khóa?
- [ ] Đường dự phòng thủ công có người chịu trách nhiệm và audit?
- [ ] Đồng ý xử lý dữ liệu và phạm vi dữ liệu gửi ra ngoài đã rà soát?
- [ ] Kiểm thử giả lập lỗi nhà cung cấp trong
      [test-plan](../05-quality-process/test-plan.md); cảnh báo vận hành trong
      [observability-and-slo](../06-operations-customers/observability-and-slo.md)?
- [ ] Hướng dẫn hỗ trợ cập nhật trong
      [support-and-training](../06-operations-customers/support-and-training.md)
      và nhập dữ liệu liên quan trong
      [data-migration-and-import](../06-operations-customers/data-migration-and-import.md)?
