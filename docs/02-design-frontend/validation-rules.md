# Quy Tắc Kiểm Tra Dữ Liệu Dùng Chung FE/BE — Wedding Hub

> Phiên bản 1.0.0 · Một nguồn sự thật cho kiểm tra dữ liệu ở frontend (Nuxt)
> và backend (Rust). Frontend kiểm tra để phản hồi nhanh; backend luôn kiểm
> tra lại và là nơi quyết định. Màn hình: [frontend-requirements](frontend-requirements.md);
> trình bày lỗi: [ui-design-rules](ui-design-rules.md); mã lỗi:
> [api-error-codes](../03-backend-data/api-error-codes.md); quy tắc tính toán
> nghiệp vụ: [platform-rules](../03-backend-data/platform-rules.md).

## 1. Nguyên tắc chung

1. **Cùng một quy tắc, hai nơi thực thi.** Mỗi quy tắc trong tài liệu này có
   mã ổn định; schema kiểm tra ở frontend và validator ở backend sinh từ cùng
   định nghĩa hoặc được kiểm thử chéo bằng bộ ca dùng chung. Lệch quy tắc
   FE/BE là lỗi phải sửa, không phải "máy chủ chặt hơn".
2. **Lỗi trả về theo trường.** API trả mã lỗi `VALIDATION_FAILED` kèm danh
   sách `{field, code, message}`; `code` là mã máy ổn định (ví dụ
   `PHONE_INVALID`), `message` là câu tiếng Việt hiển thị được ngay.
3. **Chuẩn hóa trước khi kiểm tra.** Cắt khoảng trắng đầu/cuối, chuẩn hóa số
   điện thoại về dạng lưu trữ, bỏ dấu phân cách nghìn ở tiền, chuẩn hóa mã
   coupon/referral về chữ hoa không dấu. Dữ liệu lưu là dữ liệu đã chuẩn hóa.
4. **Không tin client về tiền, lịch, quyền.** Giá, giảm giá, hoa hồng, xung
   đột lịch, số tiền hoàn luôn tính lại phía máy chủ từ dữ liệu gốc; client
   chỉ gửi ý định (chọn gói, chọn mã, chọn khoảng giờ).
5. **Giới hạn độ dài và ký tự** áp dụng mọi trường văn bản để chống lạm dụng;
   nội dung giàu (mô tả nhà cung cấp, lời chúc) lọc HTML, không cho script.
6. **Thời gian**: client gửi ISO 8601 kèm múi giờ; máy chủ lưu `timestamptz`
   UTC, hiển thị Asia/Saigon. Ngày thuần (ngày cưới, ngày lễ) gửi dạng
   `YYYY-MM-DD` kèm thông tin âm lịch do máy chủ quy đổi, client không tự
   quy đổi để lưu.

## 2. Bảng quy tắc theo loại dữ liệu

### 2.1. Tài khoản và liên hệ

| Trường | Quy tắc | Mã lỗi trường |
|---|---|---|
| Email | Định dạng email hợp lệ, tối đa 254 ký tự, duy nhất không phân biệt hoa/thường | `EMAIL_INVALID`, `EMAIL_TAKEN` |
| Số điện thoại Việt Nam | Sau chuẩn hóa: `0` + 9 chữ số, đầu số di động hợp lệ (03/05/07/08/09); chấp nhận nhập `+84…` rồi chuẩn hóa về `0…`; số bàn lưu riêng nếu cần | `PHONE_INVALID`, `PHONE_TAKEN` |
| Mật khẩu | Tối thiểu 8 ký tự, có chữ và số; không chứa email/số điện thoại của chính tài khoản; kiểm tra danh sách mật khẩu lộ phổ biến phía máy chủ | `PASSWORD_WEAK` |
| Họ tên | 2–100 ký tự, cho phép dấu tiếng Việt, không chỉ gồm số/ký tự đặc biệt | `NAME_INVALID` |
| OTP | 6 chữ số, hết hạn theo cấu hình, giới hạn số lần thử và tần suất gửi | `OTP_INVALID`, `OTP_EXPIRED`, `OTP_TOO_MANY_ATTEMPTS` |

### 2.2. Tiền, giá và tỷ lệ

| Trường | Quy tắc | Mã lỗi trường |
|---|---|---|
| Số tiền VND | Số nguyên `>= 0` (hoặc `> 0` với khoản thu), tối đa theo giới hạn nghiệp vụ từng trường; không thập phân, không âm, không ký hiệu tiền tệ trong giá trị gửi | `AMOUNT_INVALID` |
| Đơn giá/gói | Số nguyên VND; giá "từ" `<=` giá gói thấp nhất đang bán nếu hiển thị công khai | `PRICE_INVALID` |
| Phần trăm giảm/cọc/hoa hồng | Số nguyên basis point nội bộ (0–10000); giao diện nhập % tối đa 2 chữ số thập phân rồi quy đổi; tổng các mốc thanh toán phải bằng 100% hoặc tổng tiền hợp đồng | `PERCENT_INVALID`, `SCHEDULE_TOTAL_MISMATCH` |
| Số lượng hạng mục | Số nguyên `>= 1` (bàn, khuôn mặt makeup, ảnh retouch, km/giờ phát sinh cho phép số thập phân 1 chữ số ở trường đo lường riêng) | `QUANTITY_INVALID` |
| Ngân sách dự kiến | Số nguyên VND `> 0`; khoảng ngân sách RFQ: min `<=` max | `BUDGET_INVALID` |

Làm tròn: mọi phép tính tiền làm tròn về số nguyên VND theo quy tắc ở
[platform-rules](../03-backend-data/platform-rules.md) (làm tròn nửa lên ở
bước cuối của từng dòng, không làm tròn trung gian dây chuyền).

### 2.3. Ngày, giờ và lịch

| Trường | Quy tắc | Mã lỗi trường |
|---|---|---|
| Ngày cưới/lễ | Ngày hợp lệ; cho phép ngày quá khứ chỉ khi nhập dữ liệu lịch sử có cờ rõ ràng; ngày dự kiến và ngày chính thức tách trường | `DATE_INVALID` |
| Ngày âm | Do máy chủ quy đổi từ ngày dương; người dùng chọn theo âm lịch thì máy chủ quy đổi ngược và trả cả hai để xác nhận; tháng nhuận âm lịch xử lý tường minh | `LUNAR_DATE_INVALID` |
| Khoảng giờ đặt chỗ | `startAt < endAt`; không đặt vào quá khứ (trừ ghi nhận phát sinh/lịch sử có quyền); thời lượng tối thiểu/tối đa theo loại tài nguyên | `TIME_RANGE_INVALID` |
| Buffer | Số phút nguyên `>= 0`, theo loại tài nguyên (di chuyển, setup, vệ sinh, giặt ủi); tổng khoảng chiếm dụng gồm buffer dùng để kiểm tra xung đột | `BUFFER_INVALID` |
| Hold | Thời hạn theo chính sách; gia hạn chỉ khi hold còn hiệu lực và không vi phạm danh sách chờ | `HOLD_EXPIRED` (mã lỗi API) |
| Hạn báo giá/chốt số bàn/chọn ảnh | Phải sau thời điểm tạo; nhắc việc sinh từ hạn thật | `DEADLINE_INVALID` |
| Ca làm/giới hạn nhân sự | Không vượt giới hạn ca/ngày và giờ nghỉ tối thiểu đã cấu hình; vượt thì cảnh báo hoặc chặn theo cấu hình tổ chức | `SHIFT_LIMIT_EXCEEDED` |

### 2.4. Khách mời, RSVP và bàn tiệc

| Trường | Quy tắc | Mã lỗi trường |
|---|---|---|
| Hộ khách | Tên hộ/người đại diện bắt buộc; phía mời thuộc {nhà trai, nhà gái, chung}; quan hệ chọn từ danh mục hoặc nhập tự do có giới hạn | `GUEST_INVALID` |
| Số người dự kiến/đi kèm/trẻ em | Số nguyên `>= 0`; tổng hộ không vượt giới hạn cấu hình của dự án; RSVP đi kèm không vượt số được mời cộng biên độ cặp đôi cho phép | `GUEST_COUNT_INVALID` |
| RSVP theo lễ | Chỉ trả lời lễ được mời; sửa được trước hạn chốt; sau hạn chốt cần cặp đôi/nhà hàng xác nhận thay đổi | `RSVP_CLOSED` |
| Ăn chay/dị ứng | Chọn từ danh mục + ghi chú tự do tối đa 200 ký tự; dữ liệu sức khỏe hiển thị theo quyền | `DIETARY_INVALID` |
| Xếp bàn | Số khách xếp vào bàn không vượt sức chứa bàn; một hộ không xếp hai bàn trong cùng kịch bản trừ khi tách hộ tường minh | `TABLE_CAPACITY_EXCEEDED` |
| Số bàn nhà hàng | Dự kiến/bảo đảm/dự phòng/thực tế là số nguyên `>= 0`; bảo đảm `<=` dự kiến + dự phòng theo điều khoản; giảm dưới tối thiểu sảnh bị chặn/cảnh báo theo hợp đồng | `TABLE_COUNT_INVALID` |
| Nhập khách Excel/CSV | Giới hạn số dòng/file, ánh xạ cột bắt buộc, báo trùng theo tên + số điện thoại trước khi lưu; dòng lỗi không chặn dòng đúng nếu người dùng chọn nhập phần đúng | `IMPORT_INVALID` |

### 2.5. Marketplace, RFQ, báo giá và coupon

| Trường | Quy tắc | Mã lỗi trường |
|---|---|---|
| Hồ sơ nhà cung cấp | Tên, danh mục, địa bàn, khu vực phục vụ bắt buộc trước khi hiện công khai; ảnh portfolio đúng loại file/kích thước | `VENDOR_PROFILE_INVALID` |
| Gói dịch vụ | Ít nhất một hạng mục; hạng mục gồm/không gồm ghi rõ; điều kiện ngày/mùa hợp lệ; giá từ khớp hạng mục | `PACKAGE_INVALID` |
| RFQ | Ngày sự kiện, địa điểm/địa bàn, quy mô, ngân sách, nhu cầu bắt buộc; chống gửi trùng cùng nội dung trong cửa sổ ngắn; giới hạn số nhà cung cấp nhận một RFQ | `RFQ_INVALID`, `RFQ_DUPLICATED` |
| Báo giá | Hạn báo giá trong tương lai; tổng bằng tổng hạng mục trừ giảm cộng thuế/phí; phiên bản mới không sửa bản đã duyệt | `QUOTE_INVALID`, `QUOTE_EXPIRED` |
| Mã coupon | Chữ hoa không dấu, 4–32 ký tự; thời gian hiệu lực, phạm vi, trần giảm, lượt dùng hợp lệ; kiểm tra lại tại thời điểm đặt, không chỉ khi nhập | `COUPON_INVALID`, `COUPON_EXPIRED`, `COUPON_EXHAUSTED`, `COUPON_NOT_APPLICABLE` |
| Đánh giá | Chỉ booking hoàn thành của chính khách; điểm 1–5; nội dung giới hạn độ dài, qua kiểm duyệt | `REVIEW_NOT_ELIGIBLE` |

### 2.6. Booking, hợp đồng và thanh toán

| Trường | Quy tắc | Mã lỗi trường |
|---|---|---|
| Tạo booking/hold | Tài nguyên thuộc đúng tổ chức/danh mục; khoảng giờ còn khả dụng gồm buffer và sức chứa; số lượng không vượt công suất | `RESOURCE_CONFLICT`, `CAPACITY_EXCEEDED` |
| Đổi ngày/hạng mục | Kiểm tra lại toàn bộ tài nguyên ngày mới trước khi nhả ngày cũ; chênh lệch giá tính phía máy chủ | `RESCHEDULE_NOT_AVAILABLE` |
| Hủy/hoàn | Lý do bắt buộc theo chính sách; số tiền hoàn tính phía máy chủ theo bậc thời gian và chi phí đã phát sinh | `CANCEL_NOT_ALLOWED` |
| Khoản thanh toán | Số tiền khớp khoản phải thu và mã đối soát; chuyển thiếu/thừa/gộp vào hàng đợi đối soát, không tự xác nhận | `PAYMENT_AMOUNT_MISMATCH`, `PAYMENT_CODE_NOT_FOUND` |
| Thông tin xuất hóa đơn | Tên, mã số thuế/CCCD theo trường hợp, địa chỉ, email hợp lệ; giá gồm/chưa gồm VAT khai rõ | `INVOICE_INFO_INVALID` |
| Ký hợp đồng | Người ký đúng bên, xác thực OTP/chữ ký theo mức yêu cầu; bản đã ký bất biến | `SIGNATURE_INVALID` |
| Phát sinh tại sự kiện | Hạng mục, số lượng, đơn giá theo bảng giá/phụ lục; đại diện xác nhận tại chỗ | `EXTRA_INVALID` |

### 2.7. Vận hành nhà cung cấp

| Trường | Quy tắc | Mã lỗi trường |
|---|---|---|
| Chiếc váy/thiết bị | Serial duy nhất trong tổ chức; size/màu/tình trạng/vị trí bắt buộc; chuyển chi nhánh ghi người chịu trách nhiệm | `ASSET_INVALID`, `ASSET_SERIAL_TAKEN` |
| Fitting/số đo | Số đo dương trong khoảng hợp lý theo đơn vị cm; giày cao gót, yêu cầu sửa ghi rõ | `MEASUREMENT_INVALID` |
| Bàn giao/ký quỹ | Ảnh tình trạng bắt buộc khi giao và trả; khấu trừ ký quỹ có dòng chi tiết + bằng chứng, không vượt ký quỹ | `HANDOVER_INVALID`, `DEDUCTION_EXCEEDS_DEPOSIT` |
| Gallery/chọn ảnh | Số ảnh chọn theo gói; vượt gói hiển thị phí trước chốt; bình luận giới hạn độ dài | `SELECTION_EXCEEDS_PACKAGE` |
| Phân công ekip | Nhân sự thuộc tổ chức hoặc freelancer được mời; không trùng lịch gồm buffer di chuyển; đích danh không tự thay người | `ASSIGNMENT_CONFLICT` |
| Lương/hoa hồng đầu vào | Quy tắc khoán/hoa hồng có hiệu lực theo thời gian; không sửa kỳ lương đã chốt, sửa bằng bút toán điều chỉnh | `PAYROLL_PERIOD_LOCKED` |
| Nhập dữ liệu nhà cung cấp | Ánh xạ cột, xem trước lỗi, không ghi đè im lặng bản ghi trùng | `IMPORT_INVALID` |

### 2.8. File và media

| Trường | Quy tắc | Mã lỗi trường |
|---|---|---|
| Ảnh portfolio/thiệp | JPEG/PNG/WebP, giới hạn dung lượng và kích thước tối thiểu theo vị trí hiển thị; máy chủ tạo biến thể thumbnail/preview | `FILE_TYPE_NOT_ALLOWED`, `FILE_TOO_LARGE` |
| File gallery giao khách | Định dạng theo gói; tải qua URL ký có hạn; checksum khi ingest thẻ nhớ studio | `FILE_INVALID` |
| Tài liệu hợp đồng/hóa đơn | PDF/ảnh scan; giới hạn dung lượng; quét mã độc phía máy chủ trước khi cho tải | `FILE_INVALID` |
| Excel/CSV nhập liệu | Đúng mẫu cột tối thiểu, giới hạn dòng, không chứa công thức thực thi khi xuất lại | `IMPORT_INVALID` |

## 3. Đồng bộ FE/BE khi thay đổi quy tắc

- Thêm/sửa quy tắc phải cập nhật tài liệu này, schema frontend, validator
  backend và bộ ca kiểm thử dùng chung trong cùng một thay đổi; ghi rõ quy
  tắc ảnh hưởng tính năng số mấy trong
  [feature-catalog](../01-product/feature-catalog.md).
- Mã lỗi trường mới phải đăng ký ở [api-error-codes](../03-backend-data/api-error-codes.md)
  trước khi dùng; không tái sử dụng mã cũ cho ý nghĩa khác.
- Quy tắc phụ thuộc cấu hình tổ chức (giới hạn ca, biên độ RSVP, thời hạn
  hold) lấy từ API cấu hình, frontend không hard-code; mặc định đề xuất và
  quyết định mở ở [platform-rules](../03-backend-data/platform-rules.md).
- Kiểm thử: ca biên cho từng bảng trên nằm trong
  [test-cases](../05-quality-process/test-cases.md); kiểm thử hợp đồng API
  đảm bảo FE/BE cùng kết quả trên bộ dữ liệu dùng chung.
