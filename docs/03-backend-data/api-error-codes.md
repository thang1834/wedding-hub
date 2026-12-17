# Danh Mục Mã Lỗi API — Wedding Hub

> Phiên bản 1.0.0 · Thiết kế đích. Quy ước envelope:
> [api-specification](api-specification.md); kiểm tra dữ liệu:
> [validation-rules](../02-design-frontend/validation-rules.md); quy tắc
> nghiệp vụ: [platform-rules](platform-rules.md).

## 1. Định dạng và nguyên tắc

Mọi lỗi trả envelope `{data: null, meta: {requestId}, error: {code, message,
details}}`:

- `code`: SCREAMING_SNAKE_CASE ổn định, là hợp đồng với client; không đổi ý
  nghĩa mã đã phát hành, mã mới thêm vào danh mục này trước khi dùng.
- `message`: câu tiếng Việt hiển thị được cho người dùng, không chứa chi tiết
  kỹ thuật, tên bảng/cột, stack trace hay dữ liệu của tenant khác.
- `details`: tùy chọn; với lỗi kiểm tra dữ liệu là danh sách
  `{field, code, message}` theo trường; với xung đột lịch là danh sách tài
  nguyên/khoảng gây trùng (chỉ dữ liệu người gọi được phép thấy).
- HTTP status phản ánh loại lỗi; client xử lý theo `code`, không theo
  `message`. Lỗi không lường trước trả `INTERNAL_ERROR` kèm `requestId` để
  hỗ trợ tra log.
- Không lộ tồn tại dữ liệu ngoài phạm vi: truy cập đối tượng của tenant/dự án
  khác trả `404 NOT_FOUND` (hoặc `403 FORBIDDEN` khi người dùng biết đối
  tượng thuộc phạm vi mình nhưng thiếu quyền hành động).

## 2. Xác thực và phiên

| Mã lỗi | HTTP | Khi nào | Client xử lý |
|---|---|---|---|
| `UNAUTHENTICATED` | 401 | Thiếu/hết hạn access token | Thử refresh một lần, thất bại thì về đăng nhập |
| `INVALID_CREDENTIALS` | 401 | Sai email/SĐT hoặc mật khẩu | Báo chung chung, không lộ tài khoản có tồn tại |
| `EMAIL_NOT_VERIFIED` | 403 | Chưa xác thực email khi hành động yêu cầu | Hướng dẫn xác thực lại |
| `PHONE_NOT_VERIFIED` | 403 | Chưa xác thực SĐT khi hành động yêu cầu | Gửi OTP xác thực |
| `OTP_INVALID` | 422 | Mã OTP sai | Cho nhập lại, đếm số lần còn lại |
| `OTP_EXPIRED` | 422 | Mã OTP hết hạn | Gửi mã mới |
| `OTP_TOO_MANY_ATTEMPTS` | 429 | Vượt số lần thử/gửi OTP | Chờ theo `Retry-After` |
| `REFRESH_TOKEN_REUSED` | 401 | Refresh token cũ bị dùng lại (nghi lộ) | Thu hồi mọi phiên, bắt đăng nhập lại |
| `SESSION_REVOKED` | 401 | Phiên bị thu hồi từ xa | Về đăng nhập, thông báo rõ |
| `ACCOUNT_LOCKED` | 403 | Tài khoản/tổ chức bị khóa | Hiển thị lý do chung + kênh hỗ trợ |
| `SCOPED_TOKEN_INVALID` | 401 | Link thiệp/gallery sai hoặc đã thu hồi | Trang thông báo link không còn hiệu lực |
| `SCOPED_TOKEN_EXPIRED` | 410 | Link thiệp/gallery hết hạn | Hướng dẫn liên hệ cặp đôi/nhà cung cấp |

## 3. Phân quyền và phạm vi dữ liệu

| Mã lỗi | HTTP | Khi nào | Client xử lý |
|---|---|---|---|
| `FORBIDDEN` | 403 | Vai trò không có quyền hành động | Ẩn/disable hành động, giải thích quyền cần |
| `NOT_FOUND` | 404 | Không tồn tại hoặc ngoài phạm vi tenant/dự án | Trang không tìm thấy, không suy đoán |
| `NOT_A_MEMBER` | 403 | Không thuộc tổ chức/dự án trong ngữ cảnh | Yêu cầu chuyển ngữ cảnh hoặc được mời |
| `FAMILY_PERMISSION_DENIED` | 403 | Người nhà chưa được cấp quyền phần này (ngân sách/sổ mừng) | Giải thích + liên hệ cặp đôi |
| `PLAN_LIMIT_EXCEEDED` | 403 | Vượt giới hạn gói thuê bao SaaS (95) | Hiển thị giới hạn và đường nâng gói |
| `VENDOR_NOT_VERIFIED` | 403 | Nhà cung cấp chưa xác minh mà đòi hiện công khai/nhận booking | Hướng dẫn hoàn tất xác minh (43) |

## 4. Kiểm tra dữ liệu

| Mã lỗi | HTTP | Khi nào | Client xử lý |
|---|---|---|---|
| `VALIDATION_FAILED` | 422 | Một hoặc nhiều trường sai; chi tiết trong `details` | Gắn lỗi theo trường, giữ dữ liệu đã nhập |
| `EMAIL_INVALID` / `EMAIL_TAKEN` | 422/409 | Email sai định dạng / đã đăng ký | Lỗi tại trường email |
| `PHONE_INVALID` / `PHONE_TAKEN` | 422/409 | SĐT Việt Nam sai / đã đăng ký | Lỗi tại trường SĐT |
| `PASSWORD_WEAK` | 422 | Mật khẩu không đạt chính sách | Hiển thị yêu cầu mật khẩu |
| `AMOUNT_INVALID` | 422 | Tiền không phải số nguyên VND hợp lệ | Lỗi tại trường tiền |
| `PERCENT_INVALID` | 422 | Phần trăm/tỷ lệ ngoài khoảng | Lỗi tại trường tỷ lệ |
| `SCHEDULE_TOTAL_MISMATCH` | 422 | Tổng mốc thanh toán không bằng tổng hợp đồng | Chỉ rõ chênh lệch |
| `DATE_INVALID` / `LUNAR_DATE_INVALID` | 422 | Ngày dương/âm không hợp lệ | Yêu cầu chọn lại, hiện cả hai lịch |
| `TIME_RANGE_INVALID` | 422 | Khoảng giờ sai hoặc đặt vào quá khứ | Lỗi tại khoảng giờ |
| `GUEST_COUNT_INVALID` | 422 | Số khách/đi kèm/trẻ em vượt giới hạn | Chỉ rõ giới hạn được mời |
| `TABLE_CAPACITY_EXCEEDED` | 422 | Xếp khách vượt sức chứa bàn | Đánh dấu bàn quá tải |
| `TABLE_COUNT_INVALID` | 422 | Số bàn bốn loại không nhất quán/dưới tối thiểu sảnh | Chỉ rõ điều khoản số bàn |
| `IMPORT_INVALID` | 422 | File nhập sai mẫu/dòng lỗi | Báo cáo lỗi theo dòng, nhập phần đúng |
| `FILE_TYPE_NOT_ALLOWED` / `FILE_TOO_LARGE` | 422 | File sai loại/vượt dung lượng | Nêu loại/dung lượng cho phép |
| `MEASUREMENT_INVALID` | 422 | Số đo fitting ngoài khoảng hợp lý | Lỗi tại trường số đo |

## 5. Lịch, hold và booking

| Mã lỗi | HTTP | Khi nào | Client xử lý |
|---|---|---|---|
| `RESOURCE_CONFLICT` | 409 | Tài nguyên độc quyền trùng khoảng gồm buffer (55) | Hiện tài nguyên/khoảng/buffer gây trùng, gợi ý giờ khác |
| `CAPACITY_EXCEEDED` | 409 | Tài nguyên sức chứa vượt công suất | Hiện sức chứa còn lại |
| `HOLD_EXPIRED` | 410 | Hold hết hạn trước khi xác nhận/gia hạn (54) | Kiểm tra lại lịch, tạo hold mới nếu còn |
| `HOLD_NOT_EXTENDABLE` | 409 | Đã gia hạn tối đa hoặc có danh sách chờ | Giải thích chính sách hold |
| `RESOURCE_UNAVAILABLE` | 409 | Tài nguyên bảo trì/nghỉ/blackout | Hiện lý do chung và khoảng không khả dụng |
| `BOOKING_STATE_INVALID` | 409 | Chuyển trạng thái booking không hợp lệ (57) | Tải lại trạng thái hiện tại |
| `RESCHEDULE_NOT_AVAILABLE` | 409 | Ngày mới không đủ tài nguyên khi đổi ngày (64) | Liệt kê hạng mục không còn lịch, giữ ngày cũ |
| `CANCEL_NOT_ALLOWED` | 409 | Ngoài cửa sổ hủy hoặc đã thực hiện một phần | Hiện chính sách và kênh hỗ trợ/tranh chấp |
| `WAITLIST_ALREADY_JOINED` | 409 | Đã có trong danh sách chờ cùng nhu cầu | Hiện vị trí chờ hiện tại |
| `ASSIGNMENT_CONFLICT` | 409 | Nhân sự trùng lịch gồm buffer di chuyển | Hiện ca trùng, gợi ý người khác |
| `SHIFT_LIMIT_EXCEEDED` | 409 | Vượt giới hạn ca/giờ nghỉ tối thiểu (77) | Cảnh báo quá tải, cần quản lý duyệt nếu cấu hình cho phép |
| `NAMED_STAFF_REPLACEMENT_NEEDS_CONSENT` | 409 | Thay người đích danh chưa có xác nhận của khách | Xin xác nhận khách trước khi thay |

## 6. Báo giá, hợp đồng, coupon, đánh giá

| Mã lỗi | HTTP | Khi nào | Client xử lý |
|---|---|---|---|
| `QUOTE_EXPIRED` | 410 | Báo giá quá hạn duyệt (58) | Yêu cầu nhà cung cấp gửi bản mới |
| `QUOTE_ALREADY_APPROVED` | 409 | Duyệt lại báo giá đã chốt phiên bản | Hiện phiên bản đã duyệt |
| `VERSION_CONFLICT` | 409 | Sửa đối tượng đã bị người khác cập nhật | Tải bản mới, so sánh, nhập lại |
| `CONTRACT_ALREADY_SIGNED` | 409 | Ký lại hợp đồng/phụ lục đã ký | Hiện bằng chứng ký hiện tại |
| `SIGNATURE_INVALID` | 422 | Xác thực ký sai người/sai mã/hết hạn | Ký lại đúng bên |
| `COUPON_INVALID` | 422 | Mã không tồn tại/sai định dạng | Lỗi tại trường mã |
| `COUPON_EXPIRED` | 422 | Mã ngoài thời gian hiệu lực | Gợi ý bỏ mã hoặc mã khác |
| `COUPON_EXHAUSTED` | 409 | Hết lượt dùng toàn hệ thống/theo khách | Thông báo hết lượt, tính lại tổng |
| `COUPON_NOT_APPLICABLE` | 422 | Không thuộc phạm vi nhà cung cấp/danh mục/ngày/giá trị tối thiểu | Nêu điều kiện chưa đạt |
| `REVIEW_NOT_ELIGIBLE` | 403 | Chưa có booking hoàn thành của chính khách (42) | Giải thích điều kiện đánh giá |
| `RFQ_DUPLICATED` | 409 | Gửi RFQ trùng nội dung trong cửa sổ ngắn (39) | Hiện RFQ đã gửi |
| `LEAD_ALREADY_CLAIMED` | 409 | Lead đã có sale phụ trách trong tổ chức | Hiện người phụ trách hiện tại |

## 7. Thanh toán, đối soát, hoàn tiền, hóa đơn, hoa hồng

| Mã lỗi | HTTP | Khi nào | Client xử lý |
|---|---|---|---|
| `PAYMENT_AMOUNT_MISMATCH` | 422 | Tiền về không khớp số tiền khoản thu (thiếu/thừa) | Vào hàng đợi đối soát, không xác nhận booking |
| `PAYMENT_CODE_NOT_FOUND` | 422 | Nội dung chuyển khoản không có mã đối soát hợp lệ | Hàng đợi đối soát thủ công |
| `PAYMENT_ALREADY_MATCHED` | 409 | Giao dịch đã khớp khoản khác/chống trùng webhook | Bỏ qua lần xử lý trùng, hiện kết quả cũ |
| `RECEIVABLE_ALREADY_PAID` | 409 | Khoản thu đã đủ tiền | Hiện biên nhận, không thu thêm |
| `RECEIVABLE_NOT_DUE` | 409 | Thu trước hạn khi chính sách không cho phép | Hiện hạn thu |
| `MANUAL_CONFIRM_REASON_REQUIRED` | 422 | Xác nhận thu tay thiếu lý do/bằng chứng | Bắt buộc nhập lý do, ghi audit |
| `REFUND_EXCEEDS_PAID` | 422 | Hoàn vượt số đã thu thực tế | Chỉ rõ số tối đa hoàn được |
| `REFUND_NOT_ALLOWED` | 409 | Ngoài chính sách hoàn hoặc đang tranh chấp | Hiện chính sách, mở tranh chấp nếu cần |
| `CREDIT_EXPIRED` | 422 | Credit bảo lưu hết hạn dùng (65) | Hiện hạn credit |
| `INVOICE_INFO_INVALID` | 422 | Thông tin xuất hóa đơn thiếu/sai (66) | Lỗi theo trường hóa đơn |
| `INVOICE_ALREADY_ISSUED` | 409 | Khoản thu đã có hóa đơn | Dùng điều chỉnh/thay thế |
| `COMMISSION_NOT_ELIGIBLE` | 409 | Hoa hồng chưa đủ điều kiện ghi nhận/chi trả (67) | Hiện điều kiện còn thiếu |
| `PAYOUT_BELOW_THRESHOLD` | 422 | Chi trả dưới ngưỡng tối thiểu (68) | Cộng dồn kỳ sau |
| `PAYOUT_ACCOUNT_INVALID` | 422 | Tài khoản nhận chi trả thiếu/sai | Cập nhật thông tin ngân hàng |

Nguyên tắc cứng: không mã lỗi nào được "xử lý" bằng cách xác nhận tiền từ ảnh
chụp màn hình. Giao dịch sai mã/sai tiền luôn vào hàng đợi đối soát
(`PAYMENT_AMOUNT_MISMATCH`, `PAYMENT_CODE_NOT_FOUND`) cho người có quyền gán
tay kèm lý do và audit.

## 8. Vận hành nhà cung cấp

| Mã lỗi | HTTP | Khi nào | Client xử lý |
|---|---|---|---|
| `ASSET_SERIAL_TAKEN` | 409 | Serial váy/thiết bị trùng trong tổ chức (79) | Hiện tài sản đang mang serial |
| `ASSET_UNAVAILABLE` | 409 | Váy/thiết bị đang giặt/sửa/cho thuê | Hiện trạng thái và ngày sẵn sàng dự kiến |
| `HANDOVER_INVALID` | 422 | Bàn giao thiếu ảnh tình trạng/checklist (80) | Bổ sung bằng chứng bàn giao |
| `DEDUCTION_EXCEEDS_DEPOSIT` | 422 | Khấu trừ vượt ký quỹ tài sản | Chỉ rõ ký quỹ và từng dòng khấu trừ |
| `SELECTION_EXCEEDS_PACKAGE` | 422 | Chọn ảnh vượt gói chưa xác nhận phí thêm (83) | Hiện phí ảnh vượt gói để khách chốt |
| `GALLERY_EXPIRED` | 410 | Link gallery/hạn tải file hết hạn (83, 84) | Liên hệ studio gia hạn |
| `RETOUCH_ROUND_EXCEEDED` | 409 | Vượt số vòng retouch trong gói | Báo phí vòng thêm |
| `TABLE_COUNTS_LOCKED` | 409 | Đã qua hạn chốt số bàn bảo đảm (85) | Đi qua yêu cầu thay đổi có duyệt |
| `PAYROLL_PERIOD_LOCKED` | 409 | Sửa kỳ lương đã khóa (78) | Điều chỉnh ở kỳ sau |
| `RESOURCE_TRANSFER_CONFLICT` | 409 | Chuyển tài nguyên giữa chi nhánh trùng lịch (93) | Chọn thời điểm/chi nhánh khác |

## 9. Hệ thống, giới hạn và tích hợp ngoài

| Mã lỗi | HTTP | Khi nào | Client xử lý |
|---|---|---|---|
| `RATE_LIMITED` | 429 | Vượt giới hạn tần suất | Chờ `Retry-After`, không thử dồn dập |
| `IDEMPOTENCY_KEY_REQUIRED` | 400 | Thiếu khóa chống trùng cho thao tác tiền/lịch | Client tự bổ sung khóa và gửi lại |
| `IDEMPOTENCY_KEY_CONFLICT` | 409 | Cùng khóa nhưng nội dung yêu cầu khác | Không gửi lại; kiểm tra kết quả gốc |
| `WEBHOOK_SIGNATURE_INVALID` | 401 | Chữ ký webhook ngân hàng/tích hợp sai | Từ chối, ghi log cảnh báo |
| `INTEGRATION_UNAVAILABLE` | 502 | Hệ ngoài (ngân hàng/Zalo/ký số/hóa đơn/AI) lỗi/timeout | Thử lại sau hoặc đường thủ công dự phòng |
| `INTEGRATION_NOT_CONFIGURED` | 409 | Tổ chức chưa kết nối tích hợp | Hướng dẫn kết nối trong cài đặt |
| `EXPORT_TOO_LARGE` | 422 | Xuất dữ liệu vượt giới hạn đồng bộ | Chuyển job nền, thông báo khi xong |
| `SERVICE_UNAVAILABLE` | 503 | Bảo trì/quá tải tạm thời | Thử lại sau, giữ dữ liệu biểu mẫu |
| `INTERNAL_ERROR` | 500 | Lỗi không lường trước | Hiện `requestId`, kênh hỗ trợ |

## 10. Ánh xạ lỗi CSDL và lỗi miền

- Exclusion constraint đặt chỗ vi phạm → `RESOURCE_CONFLICT` (409), không lộ
  tên constraint.
- Vi phạm duy nhất → mã `*_TAKEN`/`*_ALREADY_*` tương ứng hoặc
  `VERSION_CONFLICT` khi là xung đột phiên bản.
- Vi phạm khóa ngoại do đối tượng đã xóa/ngoài phạm vi → `NOT_FOUND` hoặc
  `VALIDATION_FAILED` theo trường tham chiếu.
- Timeout khóa/transaction tranh chấp cao → thử lại nội bộ giới hạn, sau đó
  `SERVICE_UNAVAILABLE` hoặc `RESOURCE_CONFLICT` nếu bản chất là tranh tài
  nguyên.
- Lỗi hệ ngoài luôn bọc thành `INTEGRATION_UNAVAILABLE` kèm mã nhà cung cấp
  trong log, không trả nguyên văn lỗi của nhà cung cấp cho người dùng.

## 11. Checklist thêm mã lỗi mới

1. Đăng ký mã, HTTP status, điều kiện phát sinh và cách client xử lý trong
   tài liệu này cùng thay đổi code.
2. Kiểm tra mã không trùng ý nghĩa mã cũ; ưu tiên tái dùng mã hiện có kèm
   `details` thay vì sinh mã mới cho từng trường.
3. Bổ sung ca kiểm thử trong [test-cases](../05-quality-process/test-cases.md)
   và thông điệp tiếng Việt trong frontend.
4. Mã lỗi liên quan tiền/lịch/quyền phải kèm ghi audit hoặc log có cấu trúc để
   truy vết tranh chấp (xem
   [security-rules](../04-security-privacy/security-rules.md)).
