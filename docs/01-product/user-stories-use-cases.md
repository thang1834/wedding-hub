# User Stories & Use Cases — Wedding Hub

Story theo vai trò kèm use case chi tiết cho các luồng trọng yếu. Yêu cầu
chuẩn: [requirements.md](requirements.md); luồng tổng thể:
[user-flows.md](user-flows.md); số tính năng # theo
[feature-catalog.md](feature-catalog.md). Tiêu chí chấp nhận ở đây là đầu vào
cho test case trong [test-cases.md](../05-quality-process/test-cases.md).

Định dạng story: *Là <vai trò>, tôi muốn <việc> để <giá trị>.*

## 1. Cặp đôi (`COUPLE_OWNER`)

| # | Story | Tính năng |
|---|---|---|
| US-C01 | Là cặp đôi, tôi muốn tạo một hồ sơ cưới gồm nhiều lễ (dạm ngõ, ăn hỏi, gia tiên, rước dâu, tiệc hai nhà) để không phải quản lý mỗi lễ một file riêng | 15 |
| US-C02 | Là cặp đôi, tôi muốn mời bố mẹ hai bên cùng sửa danh sách khách nhưng không lộ ngân sách và sổ mừng để gia đình cộng tác mà vẫn riêng tư | 16, 24 |
| US-C03 | Là cặp đôi, tôi muốn checklist tự tính hạn ngược từ ngày cưới theo phong tục vùng miền để biết việc nào phải xong trước | 17 |
| US-C04 | Là cặp đôi, tôi muốn ngân sách tách nhà trai/nhà gái/cặp đôi và nối với cọc thật để biết đã trả bao nhiêu, còn nợ ai | 18, 33 |
| US-C05 | Là cặp đôi, tôi muốn nhập khách từ Excel, phát hiện trùng và gán khách theo hộ/lễ để không mời trùng hay thiếu | 19, 20 |
| US-C06 | Là cặp đôi, tôi muốn gửi link thiệp riêng từng hộ qua Zalo và nhận RSVP theo từng lễ để chốt số bàn bằng số liệu thật | 21, 22 |
| US-C07 | Là cặp đôi, tôi muốn xếp sơ đồ bàn theo kịch bản dự kiến/bảo đảm/dự phòng để thương lượng số bàn với nhà hàng có căn cứ | 23 |
| US-C08 | Là cặp đôi, tôi muốn tìm nhà cung cấp còn lịch đúng ngày cưới, trong ngân sách và khu vực để không mất thời gian hỏi nơi đã kín lịch | 35–37 |
| US-C09 | Là cặp đôi, tôi muốn gửi một RFQ cho nhiều nhà cung cấp và so sánh báo giá cùng cấu trúc để thấy rõ khoản chưa gồm VAT/phụ phí | 39, 40 |
| US-C10 | Là cặp đôi, tôi muốn giữ lịch có thời hạn, ký hợp đồng điện tử và đặt cọc VietQR được đối soát tự động để chắc chắn ngày cưới đã khoá | 54, 59–62 |
| US-C11 | Là cặp đôi, tôi muốn biết trước bậc hoàn tiền/đổi ngày ngay trong hợp đồng để quyết định khi kế hoạch thay đổi | 64, 65 |
| US-C12 | Là cặp đôi, tôi muốn kịch bản ngày cưới theo phút và QR check-in khách để ngày cưới chạy đúng giờ kể cả khi mạng yếu | 25, 29 |
| US-C13 | Là cặp đôi, tôi muốn chọn ảnh, góp ý retouch và duyệt album trong một gallery để không lạc mất phiên bản qua chat | 83, 84 |
| US-C14 | Là cặp đôi, tôi muốn đánh giá nhà cung cấp sau booking thật và đọc đánh giá của khách thật trước khi đặt để giảm rủi ro chọn sai | 42 |

## 2. Gia đình và khách mời (`FAMILY_MEMBER`, `GUEST`)

| # | Story | Tính năng |
|---|---|---|
| US-F01 | Là mẹ cô dâu, tôi muốn bổ sung khách phía nhà mình và xem lịch trình lễ liên quan mà không cần học dùng phần mềm phức tạp | 16, 19 |
| US-F02 | Là người nhà được giao việc, tôi muốn nhận nhắc hạn việc của mình (đặt tráp, thuê rạp) để không quên | 17, 28 |
| US-G01 | Là khách mời, tôi muốn mở thiệp từ Zalo, thấy đúng lễ mình được mời kèm bản đồ và RSVP một chạm mà không tạo tài khoản | 21, 22 |
| US-G02 | Là khách mời, tôi muốn khai số người đi kèm và nhu cầu ăn chay/dị ứng để chủ nhà chuẩn bị đúng | 22 |
| US-G03 | Là khách mời, tôi muốn gửi lời chúc, mừng cưới qua QR và tải ảnh chụp tại tiệc vào album chung | 21, 30 |

## 3. Nhà cung cấp (`VENDOR_OWNER`, `VENDOR_MANAGER`, `VENDOR_STAFF`)

| # | Story | Tính năng |
|---|---|---|
| US-V01 | Là chủ studio, tôi muốn hồ sơ công khai có portfolio, giá từ và huy hiệu xác minh để khách tin và gửi RFQ | 35, 36, 43 |
| US-V02 | Là sale, tôi muốn RFQ vào thẳng CRM kèm ngày cưới/ngân sách/nguồn để tư vấn đúng và không tranh chấp nguồn khách | 39, 73 |
| US-V03 | Là quản lý, tôi muốn lịch tài nguyên chống trùng cho nhân sự/sảnh/váy/xe kèm buffer để không nhận hai đám cùng giờ | 53–55 |
| US-V04 | Là chủ nhà hàng, tôi muốn hold sảnh có thời hạn tự nhả và chỉ khoá khi cọc đối soát để không bị giữ miệng ngày đẹp | 54, 62 |
| US-V05 | Là sale, tôi muốn báo giá/hợp đồng có phiên bản và phụ lục để thay đổi số bàn/hạng mục không thành tranh chấp miệng | 58, 59 |
| US-V06 | Là kế toán nhà cung cấp, tôi muốn VietQR riêng từng khoản và hàng đợi giao dịch chưa khớp để đối soát không dựa ảnh chụp màn hình | 61, 62 |
| US-V07 | Là quản lý ekip, tôi muốn phân công mời–xác nhận–thay thế và cảnh báo quá tải mùa cưới để ngày đẹp không vỡ lịch nhân sự | 75–77 |
| US-V08 | Là chủ tiệm váy, tôi muốn quản lý từng chiếc váy theo serial, fitting, giao/trả, giặt và ký quỹ để biết váy nào sẵn sàng cho khách tiếp | 79, 80 |
| US-V09 | Là photographer, tôi muốn gallery chọn ảnh, retouch nhiều vòng và giao file có hạn để khép vòng sau chụp trong một hồ sơ | 82–84 |
| US-V10 | Là quản lý nhà hàng, tôi muốn BEO dùng chung cho sale/bếp/phục vụ/decor và xác nhận phát sinh tại tiệc để quyết toán không cãi số bàn/đồ uống | 85, 86 |
| US-V11 | Là chủ doanh nghiệp, tôi muốn lương khoán/hoa hồng tính theo booking đủ điều kiện và đảo ngược khi huỷ để cuối tháng không tính tay | 78 |
| US-V12 | Là nhà cung cấp, tôi muốn báo cáo lead → báo giá → booking và doanh thu/công nợ để biết kênh nào đáng đầu tư | 50, 91 |
| US-V13 | Là nhân viên hiện trường, tôi muốn xem ca/việc được giao và chấm công trên điện thoại để không phụ thuộc nhóm chat | 74, 77, 90 |

## 4. Freelancer, đối tác, nền tảng

| # | Story | Tính năng |
|---|---|---|
| US-L01 | Là makeup freelancer, tôi muốn hồ sơ/lịch/đánh giá riêng và nhận phân công từ nhiều studio mà không trùng lịch | 48, 76 |
| US-P01 | Là đối tác giới thiệu, tôi muốn link/mã/QR ghi attribution và xem hoa hồng/kỳ chi trả minh bạch | 97, 68 |
| US-A01 | Là quản trị nền tảng, tôi muốn xác minh nhà cung cấp và kiểm duyệt nội dung/đánh giá để giữ niềm tin marketplace | 43, 51 |
| US-A02 | Là hỗ trợ nền tảng, tôi muốn hồ sơ tranh chấp đủ bằng chứng (báo giá, hợp đồng, chat, đối soát) để phân xử trong hạn | 71 |
| US-A03 | Là quản trị nền tảng, tôi muốn tín hiệu gian lận coupon/đánh giá/lead và báo cáo điều hành để vận hành tăng trưởng an toàn | 112 |

## 5. Use case chi tiết

### UC-01: Gửi RFQ và nhận báo giá so sánh được (#39, #40)

- **Tác nhân:** `COUPLE_OWNER`; nhà cung cấp nhận RFQ.
- **Điều kiện trước:** hồ sơ cưới có ít nhất một lễ với ngày/địa điểm; cặp
  đôi đã xác thực liên hệ.
- **Luồng chính:** chọn danh mục → điền nhu cầu chuẩn hoá (ngày/giờ, địa
  điểm, quy mô, ngân sách, yêu cầu riêng) → chọn một/nhiều nhà cung cấp →
  gửi → nhà cung cấp nhận lead vào CRM, kiểm tra lịch, gửi báo giá có hạn →
  cặp đôi so sánh cùng cấu trúc, nhắn tin làm rõ.
- **Luồng phụ:** nhà cung cấp hết lịch → trả lời hết lịch kèm gợi ý ngày/giờ
  thay thế; báo giá hết hạn → cặp đôi yêu cầu xác nhận lại giá; RFQ trùng
  nội dung gửi lặp → hệ thống cảnh báo/chặn spam.
- **Chấp nhận:** số điện thoại cặp đôi chỉ lộ cho nhà cung cấp khi cặp đôi
  đồng ý hoặc đã chọn báo giá; mọi báo giá hiển thị rõ gồm/chưa gồm
  VAT/phụ phí và hạn hiệu lực.

### UC-02: Hold → hợp đồng → đặt cọc đối soát (#54, #59–#63)

- **Tác nhân:** `COUPLE_OWNER`, `VENDOR_MANAGER`.
- **Điều kiện trước:** báo giá còn hạn được cặp đôi chọn; tài nguyên còn
  trống gồm buffer.
- **Luồng chính:** hệ thống tạo hold có thời hạn và khoá tài nguyên tạm →
  sinh hợp đồng từ báo giá đã chọn → hai bên ký/xác thực → sinh khoản phải
  thu cọc với VietQR + mã đối soát → tiền về khớp mã + số tiền → booking xác
  nhận chính thức, lịch thanh toán các mốc còn lại được tạo.
- **Luồng phụ:** hold hết hạn chưa cọc → tự nhả tài nguyên, thông báo hai
  bên, báo giá quay lại trạng thái chờ; chuyển thiếu/thừa/sai mã → vào hàng
  đợi chưa khớp, booking giữ trạng thái chờ đối soát trong thời hạn xử lý;
  hai cặp đôi cùng giữ một tài nguyên → chỉ một hold thành công.
- **Chấp nhận:** không trạng thái nào chuyển sang "đã cọc/đã xác nhận" chỉ
  từ ảnh chụp màn hình hay thao tác tay không audit; khoản thu ghi đúng loại
  đặt cọc/thanh toán trước/ký quỹ.

### UC-03: Đổi ngày cưới cho một booking (#64)

- **Tác nhân:** `COUPLE_OWNER` yêu cầu; `VENDOR_MANAGER` duyệt.
- **Luồng chính:** chọn ngày mới → hệ thống kiểm tra toàn bộ tài nguyên,
  nhân sự đích danh và giá mùa vụ ở ngày mới → báo chênh lệch và phí đổi nếu
  có → hai bên ký phụ lục → ngày cũ được nhả, ngày mới khoá, lịch thanh toán
  cập nhật.
- **Luồng phụ:** ngày mới thiếu một tài nguyên → báo rõ hạng mục nào không
  còn, gợi ý thay thế/danh sách chờ, ngày cũ vẫn giữ nguyên cho tới khi cặp
  đôi quyết định.
- **Chấp nhận:** không bao giờ nhả ngày cũ trước khi ngày mới khả thi và phụ
  lục được xác nhận.

### UC-04: Huỷ booking và hoàn tiền theo bậc (#65, #67)

- **Tác nhân:** bên huỷ (cặp đôi hoặc nhà cung cấp), nền tảng khi tranh chấp.
- **Luồng chính:** gửi yêu cầu huỷ → hệ thống tính bậc hoàn theo thời gian
  tới ngày sự kiện, tách chi phí đã phát sinh có chứng từ, đề xuất hoàn tiền
  hoặc bảo lưu credit → bên còn lại xác nhận → thực hiện hoàn, đảo ngược hoa
  hồng (clawback), nhả tài nguyên, đóng booking kèm chứng từ.
- **Luồng phụ:** nhà cung cấp tự huỷ → áp nghĩa vụ hoàn/bồi thường/tìm thay
  thế theo chính sách; hai bên không đồng ý số tiền → mở tranh chấp UC-08;
  bất khả kháng → áp điều khoản riêng kèm bằng chứng.
- **Chấp nhận:** số tiền hoàn truy vết được tới điều khoản hợp đồng và từng
  khoản đã thu; hoa hồng đã ghi nhận bị đảo ngược tương ứng.

### UC-05: RSVP theo lễ và chốt số bàn (#19, #22, #23, #85)

- **Tác nhân:** `GUEST`, `COUPLE_OWNER`, nhà hàng.
- **Luồng chính:** khách mở link riêng → thấy lễ được mời → RSVP số người/
  nhu cầu → danh sách khách và kịch bản số bàn cập nhật → cặp đôi xếp bàn →
  tới hạn chốt, gửi số bàn bảo đảm/dự phòng cho nhà hàng qua booking → nhà
  hàng xác nhận trong BEO.
- **Luồng phụ:** khách sửa RSVP sau hạn chốt → ghi nhận thay đổi, cảnh báo
  ảnh hưởng số bàn bảo đảm; khách không phản hồi → cặp đôi nhắc qua kênh đã
  gửi thiệp, ghi RSVP hộ có ghi tên người ghi.
- **Chấp nhận:** khách chỉ thấy lễ của mình; số bàn bảo đảm là cam kết tài
  chính hiển thị rõ trước khi cặp đôi xác nhận.

### UC-06: Phân công ekip và thay thế nhân sự (#75–#77)

- **Tác nhân:** `VENDOR_MANAGER`, `VENDOR_STAFF`/`FREELANCER`.
- **Luồng chính:** từ booking, chọn nhân sự theo kỹ năng/khu vực/lịch trống
  → gửi mời → nhân sự xác nhận → lịch cá nhân bị khoá kèm buffer di chuyển →
  nhắc việc trước ca → chấm công hiện trường.
- **Luồng phụ:** nhân sự từ chối/ốm → gợi ý thay thế cùng kỹ năng còn trống;
  nhân sự đích danh trong hợp đồng → thay người cần khách đồng ý; vượt giới
  hạn ca/giờ nghỉ → cảnh báo quá tải, quản lý phải xác nhận ngoại lệ có lý do.
- **Chấp nhận:** một người không thể xác nhận hai việc trùng giờ kể cả ở hai
  nhà cung cấp khác nhau trong nền tảng.

### UC-07: Thuê váy trọn vòng (#79, #80)

- **Tác nhân:** `COUPLE_OWNER`, `VENDOR_STAFF`.
- **Luồng chính:** chọn mẫu → hệ thống chỉ hiện chiếc còn trống đúng size/
  ngày gồm thời gian giặt → hẹn fitting, ghi số đo/sửa size → ký quỹ tài sản
  tách riêng tiền thuê → giao váy có ảnh tình trạng → trả váy kiểm tra →
  hoàn ký quỹ hoặc khấu trừ có bằng chứng → váy vào giặt/kiểm tra rồi mới
  sẵn sàng cho khách tiếp.
- **Luồng phụ:** váy hỏng/bẩn/mất phụ kiện → biên bản + dòng khấu trừ, khách
  xác nhận hoặc tranh chấp; trả trễ → phí theo chính sách đã ghi.
- **Chấp nhận:** cùng một chiếc váy không thể giữ cho hai khách chồng lịch
  kể cả tính thời gian giặt/sửa.

### UC-08: Tranh chấp booking (#71)

- **Tác nhân:** `COUPLE_OWNER`, nhà cung cấp, `PLATFORM_SUPPORT`.
- **Luồng chính:** một bên mở khiếu nại từ booking → hệ thống đóng gói bằng
  chứng (báo giá, hợp đồng/phụ lục, chat, đối soát, biên bản phát sinh) →
  bên còn lại phản hồi trong hạn → nền tảng phân xử theo điều khoản đã ký →
  thực hiện hoàn/bồi thường/clawback và ghi kết quả.
- **Chấp nhận:** mọi bước có hạn xử lý và thông báo; quyết định truy vết
  được tới điều khoản/bằng chứng cụ thể, không sửa trực tiếp dữ liệu giao
  dịch gốc.

### UC-09: Xác minh và đưa nhà cung cấp lên marketplace (#43, #51, #94)

- **Tác nhân:** `VENDOR_OWNER`, `PLATFORM_ADMIN`.
- **Luồng chính:** đăng ký tổ chức → khai pháp nhân/địa chỉ/chi nhánh → tải
  portfolio, tạo gói/giá từ, khai lịch tài nguyên → nhập dữ liệu Excel sẵn có
  → nền tảng kiểm duyệt → hồ sơ hiện công khai kèm huy hiệu xác minh → nhận
  RFQ đầu tiên.
- **Luồng phụ:** hồ sơ thiếu/sai → trả lại kèm lý do cụ thể; vi phạm sau khi
  lên sóng → ẩn hồ sơ/thu hồi huy hiệu theo mức độ, có lịch sử xử lý.
- **Chấp nhận:** nhà cung cấp chưa xác minh không hiện trong tìm kiếm công
  khai và không nhận RFQ; quy trình chi tiết ở
  [vendor-onboarding.md](../06-operations-customers/vendor-onboarding.md).
