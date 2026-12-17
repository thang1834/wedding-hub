# Quy Tắc Thiết Kế UI — Wedding Hub

> Phiên bản 1.0.0 · Áp dụng cho Nuxt 4 + Nuxt UI v4 (tính năng 12). Yêu cầu
> màn hình: [frontend-requirements](frontend-requirements.md); nguyên tắc:
> [design-principles](design-principles.md); kiểm tra dữ liệu:
> [validation-rules](validation-rules.md).

## 1. Nguyên tắc chung

- Một hệ thiết kế cho ba bề mặt (công khai SEO, dashboard, khách mời
  mobile-first); khác nhau về mật độ và bố cục, không khác ngôn ngữ thị giác.
- Tiếng Việt là ngôn ngữ giao diện mặc định; thuật ngữ cưới dùng đúng miền
  (dạm ngõ, ăn hỏi, gia tiên, rước dâu, tráp, BEO) theo
  [glossary](../01-product/glossary.md). Song ngữ Việt/Anh cho thiệp/khách
  mời trước (107).
- Mọi trạng thái nghiệp vụ có nhãn chữ tiếng Việt + màu nhất quán; không
  truyền đạt thông tin chỉ bằng màu.
- Không dùng emoji làm biểu tượng giao diện; dùng biểu tượng của thư viện
  thành phần, kèm nhãn chữ cho hành động quan trọng.

## 2. Bố cục và điều hướng

- Dashboard: thanh bên trái theo ngữ cảnh, thanh trên chứa chuyển ngữ cảnh
  (dự án cưới/tổ chức/quản trị), tìm kiếm, thông báo, tài khoản. Nội dung tối
  đa khoảng 1280px, lề đều; màn hình bảng rộng (lịch tài nguyên, sơ đồ bàn,
  BEO) được phép toàn chiều rộng.
- Di động: thanh điều hướng dưới tối đa 5 mục theo vai; bảng chuyển thành thẻ
  hoặc cuộn ngang có cột đầu cố định; hành động chính cố định cuối màn hình
  khi là luồng một nhiệm vụ (RSVP, xác nhận phân công, check-in).
- Breadcrumb cho mọi màn hình chi tiết; tiêu đề trang kèm mã đối tượng và
  badge trạng thái (ví dụ mã booking, trạng thái hold/cọc).
- Tab theo khía cạnh cho đối tượng phức tạp: booking (tổng quan, lịch/tài
  nguyên, hợp đồng, thanh toán, sản xuất, lịch sử), nhà cung cấp (hồ sơ, gói,
  lịch, đánh giá), buổi chụp (shot list, gallery, retouch, giao hàng).

## 3. Bảng dữ liệu

- **Mặc định 20 dòng/trang**, cho chọn 20/50/100; phân trang phía máy chủ kèm
  tổng số bản ghi. Đây là mặc định của Wedding Hub cho mọi bảng quản trị
  (khách mời, lead, booking, tồn kho, đối soát, audit).
- Cột: sắp xếp được ở cột có ý nghĩa (ngày, tiền, trạng thái, hạn); bộ lọc
  đặt trên bảng, hiển thị chip lọc đang áp dụng và nút xóa lọc; tìm kiếm theo
  tên/mã/số điện thoại có debounce.
- Chọn nhiều dòng chỉ khi có hành động hàng loạt an toàn (gửi thiệp, xuất
  danh sách, phân công); hành động hàng loạt nguy hiểm phải liệt kê số bản
  ghi bị ảnh hưởng trước khi xác nhận.
- Cột tiền căn phải, định dạng VND; cột ngày/giờ định dạng Việt Nam; cột
  trạng thái dùng badge; hàng quá hạn/sắp hết hạn hold có dấu hiệu thị giác
  kèm chữ.
- Bảng lớn xuất Excel/PDF chạy job nền và thông báo khi xong (32, 91); xuất
  dữ liệu nhạy cảm ghi audit (11).

## 4. Biểu mẫu

- Nhãn trường luôn hiển thị (không chỉ placeholder); trường bắt buộc đánh dấu;
  gợi ý định dạng đặt dưới trường (số điện thoại, tiền VND, ngày âm/dương).
- Lỗi hiển thị tại trường + tóm tắt đầu biểu mẫu khi gửi; giữ nguyên dữ liệu
  đã nhập khi lỗi máy chủ; không xóa trắng biểu mẫu sau lỗi.
- Trường tiền nhập số nguyên VND, tự phân cách nghìn khi gõ, không nhận phần
  thập phân; trường phần trăm/tỷ lệ hiển thị rõ đơn vị và trần.
- Chọn ngày lễ hiển thị đồng thời ngày dương và ngày âm quy đổi; cảnh báo khi
  ngày chọn là ngày dự kiến chưa chốt (15, 31).
- Biểu mẫu dài (hồ sơ nhà cung cấp, gói dịch vụ, BEO, cấu hình bộ tráp) chia
  bước hoặc mục gấp/mở, lưu nháp tự động phía client và khôi phục khi tải lại.
- Hành động gửi có trạng thái đang xử lý và khóa chống gửi trùng; khóa này
  chỉ là hỗ trợ giao diện, máy chủ vẫn dùng idempotency key (xem
  [backend-rules](../03-backend-data/backend-rules.md)).
- Quy tắc kiểm tra từng loại dữ liệu: [validation-rules](validation-rules.md).

## 5. Hành động và xác nhận

- Mỗi màn hình tối đa một hành động chính nổi bật; hành động phụ dạng viền/
  chữ; hành động nguy hiểm màu đỏ và tách khỏi nhóm hành động thường.
- Xác nhận bắt buộc cho: hủy booking, hoàn tiền, đổi ngày, xóa khách/hộ,
  thu hồi link thiệp/gallery, xác nhận thu tiền tay, khấu trừ ký quỹ, khóa
  tài khoản nhà cung cấp. Hộp xác nhận nêu đối tượng, hậu quả, số tiền/ngày
  liên quan tính từ máy chủ, và yêu cầu nhập lý do khi chính sách đòi hỏi
  (65, 71, 80).
- Sau hành động thành công: thông báo ngắn (toast) + cập nhật trạng thái tại
  chỗ; hành động tiền/lịch hiển thị biên nhận/mã giao dịch và đường xem lịch
  sử.
- Không dùng hộp thoại cho luồng dài nhiều bước (soạn báo giá, xếp bàn, nhập
  khách từ Excel); dùng trang riêng hoặc ngăn kéo rộng.

## 6. Trạng thái màn hình

Mọi màn hình dữ liệu phải thiết kế đủ bốn trạng thái:

| Trạng thái | Yêu cầu |
|---|---|
| Đang tải | Skeleton đúng hình dạng nội dung; không nhảy bố cục; giữ tiêu đề/bộ lọc |
| Rỗng | Giải thích vì sao rỗng + hành động tạo/nhập đầu tiên; phân biệt "chưa có dữ liệu" với "lọc không ra kết quả" |
| Lỗi | Thông điệp tiếng Việt dễ hiểu, mã lỗi để hỗ trợ tra cứu, nút thử lại; không lộ chi tiết kỹ thuật |
| Không có quyền | Giải thích phạm vi quyền, gợi ý liên hệ người cấp; không hiển thị dữ liệu một phần gây hiểu nhầm |

Trạng thái đặc thù miền cưới:

- Hold: đếm ngược thời gian còn lại, chuyển cảnh báo khi sắp hết hạn, trạng
  thái hết hạn rõ ràng kèm hành động giữ lại nếu còn lịch (54).
- Thanh toán: chờ thanh toán/đã nhận một phần/đã đủ/thừa/sai nội dung/quá hạn
  hiển thị riêng; QR VietQR kèm số tiền, nội dung mã đối soát và nút sao chép
  (60–62). Không có nút "tôi đã chuyển khoản" tự xác nhận tiền; chỉ có "gửi
  thông tin để đối soát" nếu cần.
- Số bàn: bốn con số dự kiến/bảo đảm/dự phòng/thực tế luôn tách cột, không
  gộp (85).
- Gallery: tiến độ chọn ảnh, số ảnh đã chọn/vượt gói, trạng thái retouch từng
  vòng, hạn tải file (83, 84).
- Mất mạng hiện trường: banner trạng thái kết nối, danh sách thao tác chờ
  đồng bộ (check-in khách/ekip) (29, 77).

## 7. Thành phần nghiệp vụ đặc thù

### 7.1. Lịch khả dụng và đặt chỗ tài nguyên

- Chế độ xem ngày/tuần/tháng; mỗi tài nguyên một hàng (người, sảnh, phòng,
  váy, xe, thiết bị) khi xem theo tài nguyên, hoặc mỗi ngày một cột khi xem
  tổng quan (53, 74).
- Phân biệt thị giác: hold (viền đứt + đếm ngược), đã xác nhận (đặc), lịch
  nội bộ/nghỉ/blackout (xám gạch), danh sách chờ (nhãn chờ). Buffer
  chuẩn bị/di chuyển/vệ sinh hiển thị như đoạn mờ nối hai đầu khoảng đặt,
  ghi rõ loại buffer khi rê chuột/chạm (55).
- Kéo thả đổi giờ chỉ là đề xuất; máy chủ kiểm tra xung đột và trả kết quả
  trước khi lưu chính thức; xung đột hiển thị tài nguyên nào, khoảng nào,
  buffer nào gây trùng (mã lỗi `RESOURCE_CONFLICT`, xem
  [api-error-codes](../03-backend-data/api-error-codes.md)).
- Ngày đẹp/ngày âm hiển thị trên đầu cột lịch; cảnh báo quá tải khi nhân sự
  vượt giới hạn ca hoặc thiếu giờ nghỉ tối thiểu (77).

### 7.2. Sơ đồ bàn tiệc và sơ đồ sảnh

- Kéo thả khách/hộ vào bàn, sức chứa mỗi bàn hiển thị dạng đã xếp/tối đa,
  cảnh báo quá tải và khách chưa xếp; nhóm không nên ngồi cùng và khách VIP
  có dấu hiệu riêng (23).
- Kịch bản số bàn (dự kiến/bảo đảm/dự phòng) chuyển đổi được để so sánh;
  xuất PDF gửi nhà hàng có thời điểm xuất (23, 32, 85).
- Sơ đồ sảnh cho BEO: vị trí sân khấu, bàn, lối đi, khu decor; bản in rõ ở
  khổ A3/A4 cho đội vận hành (86).

### 7.3. Gallery và proofing ảnh

- Lưới ảnh tải lười theo thumbnail, xem lớn theo preview, không tải file gốc
  khi chỉ duyệt (9, 83).
- Chọn ảnh in album/retouch bằng chạm/click, ghi chú từng ảnh, bộ lọc
  đã chọn/chưa chọn/có góp ý; thanh tiến độ số ảnh theo gói và phí ảnh vượt
  gói hiển thị trước khi chốt (83, 84).
- So sánh trước/sau retouch bằng thanh trượt; mỗi vòng retouch có phiên bản
  và nút duyệt/yêu cầu sửa kèm ghi chú; duyệt cuối ghi thời gian/người duyệt.
- Link gallery riêng có hạn, thu hồi được; tải file giao hàng hiển thị hạn
  tải và số lượt còn lại nếu giới hạn (83, 84).

### 7.4. Thiệp online và trang khách mời

- Mobile-first tuyệt đối: chữ lớn, nút RSVP/gọi/chỉ đường một chạm, ảnh nén
  theo thiết bị, hoạt động tốt trên mạng yếu và trình duyệt trong Zalo/
  Messenger (21, 22).
- Đếm ngược, lịch trình từng lễ được mời, bản đồ nhúng + nút mở ứng dụng chỉ
  đường, lời chúc và QR mừng cưới chỉ hiện khi cặp đôi bật.
- RSVP theo từng lễ: mỗi lễ một khối xác nhận riêng (đi/không, đi kèm, trẻ
  em, ăn chay/dị ứng); gửi xong hiển thị tóm tắt và cho sửa trước hạn chốt.

### 7.5. Báo giá, hợp đồng, thanh toán

- Báo giá trình bày theo hạng mục gồm/không gồm, số lượng, đơn giá, thuế/phí,
  khuyến mãi, tổng; so sánh nhiều báo giá cùng cấu trúc cột (40, 58).
- Hợp đồng hiển thị bản bất biến sau ký kèm hash/dấu thời gian/trạng thái ký
  từng bên; phụ lục liệt kê thay đổi so với bản gốc (59).
- Lịch thanh toán dạng dòng thời gian các mốc cọc/thanh toán trước/đợt
  hai/quyết toán, mỗi mốc có QR riêng và trạng thái đối soát (60–63).

### 7.6. CRM, tồn kho, BEO

- CRM lead dạng pipeline cột trạng thái kéo thả trên desktop, danh sách lọc
  trên di động; thẻ lead hiển thị ngày cưới, ngân sách, nguồn, hạn phản hồi
  (73).
- Tồn kho váy dạng lưới ảnh theo chiếc với size/màu/tình trạng/vị trí; chi
  tiết chiếc váy có lịch thuê–fitting–giặt–sửa và ảnh tình trạng bàn giao
  (79, 80).
- BEO là tài liệu vận hành một trang in được: thông tin tiệc, số bàn bốn loại,
  thực đơn, timeline, sơ đồ sảnh, đầu mối, phát sinh ký xác nhận tại chỗ
  (86, 70).

## 8. Màu sắc, chữ và mật độ

- Bảng màu thương hiệu dùng token của design system; màu trạng thái cố định:
  thành công/đã xác nhận, cảnh báo/sắp hạn, nguy hiểm/quá hạn/hủy, thông tin/
  đang chờ, trung tính/nháp. Không đổi ý nghĩa màu giữa các module.
- Chữ: phông hỗ trợ đầy đủ dấu tiếng Việt; cỡ chữ thân bài tối thiểu 14px
  dashboard, 16px trang khách mời; số tiền/số liệu dùng chữ số tabular để
  thẳng cột.
- Mật độ: dashboard nhà cung cấp/quản trị dùng mật độ gọn cho bảng/lịch;
  dashboard cặp đôi và trang khách mời dùng mật độ thoáng. Cho phép người
  dùng đổi mật độ bảng và ghi nhớ lựa chọn.
- Chế độ tối tùy chọn cho dashboard; trang thiệp theo mẫu giao diện cặp đôi
  chọn, vẫn phải đạt tương phản tối thiểu.

## 9. Định dạng dữ liệu Việt Nam

| Loại | Định dạng hiển thị |
|---|---|
| Tiền VND | `12.500.000 ₫`, số nguyên, không thập phân |
| Ngày dương | `17/12/2026`; kèm ngày âm khi liên quan lễ: `17/12/2026 (28/10 âm lịch)` |
| Giờ | `09:30`, múi giờ Asia/Saigon; khoảng giờ `09:30–11:00` |
| Số điện thoại | Nhóm số dễ đọc, giữ nguyên số 0 đầu |
| Phần trăm/tỷ lệ | `30%`, hoa hồng hiển thị kèm số tiền tương ứng |
| Số lượng khách/bàn | Số nguyên; trẻ em/đi kèm tách riêng, không gộp vào tổng người lớn |

## 10. Responsive và nền tảng

- Điểm ngắt chuẩn của thư viện thành phần; kiểm thử ở 360px (khách mời),
  768px (tablet hiện trường), 1280px+ (dashboard).
- PWA: cài được, thông báo đẩy khi người dùng cho phép, trang khách mời và
  check-in hoạt động hạn chế khi mất mạng với hàng đợi đồng bộ (12, 29, 101).
- Ứng dụng di động tương lai (Tauri/mobile, 101) tái dùng token thiết kế và
  quy tắc này; không tạo ngôn ngữ giao diện thứ hai.

## 11. Khả năng tiếp cận (accessibility)

- Đạt WCAG 2.2 AA cho luồng chính: tương phản, điều hướng bàn phím, focus
  nhìn thấy, nhãn cho trình đọc màn hình, vùng chạm tối thiểu 44px trên di
  động.
- Kéo thả (xếp bàn, lịch, pipeline) luôn có phương án thay thế bằng nút/menu
  (chọn bàn từ danh sách, đổi trạng thái bằng menu) cho bàn phím và cảm ứng.
- Ảnh portfolio/gallery có văn bản thay thế; video giới thiệu có phụ đề khi
  nhà cung cấp cung cấp.
- Không khóa phóng to trang khách mời; biểu mẫu RSVP dùng được với trình đọc
  màn hình.

## 12. Hiệu năng giao diện

- Trang công khai: SSR + cache, ảnh biến thể theo kích thước hiển thị, trì
  hoãn thành phần dưới màn hình đầu.
- Dashboard: chia gói theo route, tải lười sơ đồ bàn/gallery/trình sửa thiệp;
  danh sách phân trang máy chủ 20 dòng mặc định; lịch chỉ tải khoảng ngày
  đang xem.
- Mọi thao tác chờ máy chủ quá khoảng 300ms phải có phản hồi thị giác; thao
  tác dài (nhập Excel, xuất file, tải gallery) hiển thị tiến độ job nền.

## 13. Quy trình duyệt thiết kế

- Màn hình mới phải đối chiếu tính năng trong
  [feature-catalog](../01-product/feature-catalog.md), luồng trong
  [user-flows](../01-product/user-flows.md) và quyền trong
  [rbac-permission-matrix](../04-security-privacy/rbac-permission-matrix.md)
  trước khi code.
- Kiểm thử giao diện và accessibility theo
  [test-plan](../05-quality-process/test-plan.md); quy ước thành phần và đặt
  tên theo [conventions](../05-quality-process/conventions.md).
