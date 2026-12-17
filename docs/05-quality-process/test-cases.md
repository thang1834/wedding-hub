# Bộ Test Case Cốt Lõi — Wedding Hub

> Case đánh số `TC-xxx` ổn định, không đánh số lại; case mới thêm số tiếp
> theo. Mỗi case gắn tính năng catalog, tiền điều kiện, bước chính và kết
> quả kỳ vọng. Kế hoạch tổng thể: [test-plan.md](test-plan.md); bảo mật:
> [security-testing-plan.md](../04-security-privacy/security-testing-plan.md).
> Trạng thái: thiết kế đích v1.0.0, chưa chạy vì chưa có code.

## Lịch và giữ chỗ (#53–#57, #64, #69)

### TC-001 · Đua trùng lịch một tài nguyên (#55)
- Tiền điều kiện: một sảnh trống ngày đẹp D, hai cặp đôi cùng báo giá.
- Bước: gửi đồng thời hai yêu cầu xác nhận booking giữ sảnh D cùng khung giờ.
- Kỳ vọng: đúng một thành công; yêu cầu còn lại nhận lỗi hết lịch rõ ràng;
  PostgreSQL không có hai `resource_reservation` chồng nhau; bên thua được
  gợi ý danh sách chờ (#69).

### TC-002 · Buffer chuẩn bị/di chuyển/vệ sinh (#55, #80, #87)
- Tiền điều kiện: makeup artist xong ca 07:00 tại nhà gái, ca tiếp theo
  07:30 cách 45 phút di chuyển.
- Bước: phân công ca thứ hai.
- Kỳ vọng: hệ thống từ chối hoặc cảnh báo cứng vì buffer di chuyển không đủ;
  không chỉ so giờ bắt đầu/kết thúc.

### TC-003 · Hold hết hạn tự giải phóng (#54)
- Tiền điều kiện: hold sảnh 24 giờ chưa cọc, đồng hồ giả lập tới hạn.
- Bước: chạy job hết hạn, sau đó cặp đôi khác giữ cùng lịch.
- Kỳ vọng: hold chuyển `expired`, tài nguyên trống, thông báo cho bên giữ
  cũ; giữ mới thành công; audit ghi cả hai sự kiện.

### TC-004 · Hold hết hạn đua với tiền cọc về (#54, #62)
- Tiền điều kiện: hold sắp hết hạn, webhook cọc đúng mã/số tiền đến cùng lúc
  job hết hạn chạy.
- Bước: chạy song song nhiều lần với thứ tự ngẫu nhiên.
- Kỳ vọng: mỗi lần một kết quả duy nhất: hoặc booking xác nhận và hold
  không bị nhả, hoặc hold hết hạn và tiền vào hàng đợi hoàn/đối soát; không
  trạng thái vừa mất lịch vừa coi như đã cọc giữ lịch.

### TC-005 · Gia hạn hold theo chính sách (#54)
- Tiền điều kiện: chính sách cho gia hạn một lần khi có lý do.
- Bước: gia hạn lần một, gia hạn lần hai, gia hạn bởi sale không có quyền.
- Kỳ vọng: lần một thành công có audit; lần hai và người thiếu quyền bị từ chối.

### TC-006 · Đổi ngày kiểm tra toàn bộ tài nguyên (#64)
- Tiền điều kiện: booking combo studio + váy + makeup ngày D1, ngày D2 váy
  đã có khách khác.
- Bước: yêu cầu đổi sang D2.
- Kỳ vọng: báo rõ váy không trống và chênh lệch giá mùa vụ; ngày D1 vẫn giữ
  nguyên cho tới khi phụ lục đổi ngày được duyệt; không nhả D1 trước.

### TC-007 · Danh sách chờ khi có chỗ trống (#69)
- Tiền điều kiện: hai cặp đôi chờ sảnh ngày D theo thứ tự đăng ký.
- Bước: booking hiện tại hủy, chỗ trống mở.
- Kỳ vọng: người chờ đầu tiên được thông báo và có cửa sổ giữ ưu tiên; hết
  cửa sổ mới tới người thứ hai; không thông báo hàng loạt gây tranh giành.

## Báo giá, hợp đồng, phát sinh (#58–#59, #70, #72)

### TC-008 · Báo giá đã duyệt không sửa trực tiếp (#58)
- Bước: duyệt báo giá v1, sau đó sửa số bàn/đơn giá.
- Kỳ vọng: hệ thống tạo v2, v1 giữ nguyên để đối chiếu; tổng tiền, điều
  khoản gồm/không gồm VAT/phí hiển thị rõ ở cả hai bản.

### TC-009 · Hợp đồng bất biến sau ký (#59)
- Bước: hai bên ký, thử sửa nội dung/gia hạn bằng API và giao diện.
- Kỳ vọng: bản đã ký không đổi, hash khớp; thay đổi đi qua phụ lục ký mới;
  nhật ký xem/ký/OTP đầy đủ.

### TC-010 · Phát sinh tại tiệc cần đại diện xác nhận (#70)
- Tiền điều kiện: tiệc đang diễn ra, phát sinh 3 bàn + đồ uống.
- Bước: nhân viên nhà hàng ghi phát sinh; khách mời thường thử xác nhận;
  đại diện được chỉ định xác nhận.
- Kỳ vọng: khách thường bị từ chối; đại diện xác nhận thành công; phát sinh
  vào quyết toán kèm thời điểm/người xác nhận.

## Thanh toán và đối soát (#60–#63, #66)

### TC-011 · VietQR đúng khoản thu (#61)
- Bước: tạo hai khoản thu cùng booking, quét QR từng khoản.
- Kỳ vọng: mỗi QR đúng số tiền và mã đối soát riêng, không dấu, không chứa
  SĐT/tên khách; hai mã khác nhau.

### TC-012 · Đối soát khớp mã + số tiền (#62)
- Bước: webhook giao dịch đúng mã, đúng số tiền.
- Kỳ vọng: khoản thu chuyển đã đủ, booking cập nhật trạng thái thanh toán,
  biên nhận phát hành, thông báo hai phía.

### TC-013 · Chuyển thiếu/thừa/sai nội dung (#62)
- Bước: gửi ba giao dịch thiếu tiền, thừa tiền, sai mã.
- Kỳ vọng: cả ba vào hàng đợi chưa khớp với gợi ý; booking không tự xác
  nhận; người có quyền đối soát chốt từng giao dịch kèm lý do.

### TC-014 · Webhook trùng và đảo thứ tự (#62)
- Bước: gửi cùng webhook ba lần đồng thời, rồi gửi webhook cũ sau webhook mới.
- Kỳ vọng: tiền cộng đúng một lần; các lần sau ghi nhận trùng, không đổi
  trạng thái, không phát biên nhận trùng.

### TC-015 · Webhook giả mạo (#62)
- Bước: gửi webhook sai chữ ký, sửa số tiền, phát lại giao dịch cũ với mã mới.
- Kỳ vọng: từ chối hoặc hàng đợi nghi ngờ; không khoản thu nào đổi trạng thái.

### TC-016 · Ảnh chụp chuyển khoản không xác nhận tiền (#62)
- Bước: cặp đôi tải ảnh chụp chuyển khoản, sale xem ảnh.
- Kỳ vọng: ảnh chỉ là đính kèm; trạng thái tiền không đổi cho tới đối soát
  ngân hàng hoặc xác nhận tay có quyền + lý do + audit.

### TC-017 · Phân biệt cọc/thanh toán trước/ký quỹ (#63, #66)
- Tiền điều kiện: booking váy có đặt cọc, thanh toán trước một phần, ký quỹ
  tài sản riêng.
- Bước: thu đủ ba khoản, xuất chứng từ/hóa đơn theo cấu hình.
- Kỳ vọng: ba khoản nằm ba sổ riêng; thời điểm hóa đơn theo loại khoản;
  ký quỹ không tính doanh thu dịch vụ.

### TC-018 · Gộp chuyển khoản nhiều khoản (#62)
- Bước: khách chuyển một lần tổng của hai khoản, ghi một mã.
- Kỳ vọng: vào hàng đợi gợi ý tách khoản; chỉ khi người đối soát duyệt mới
  phân bổ, tổng phân bổ bằng số tiền nhận.

## Hủy, hoàn tiền, hoa hồng (#44, #65, #67–#68, #78, #97)

### TC-019 · Hoàn tiền theo bậc thời gian (#65)
- Tiền điều kiện: chính sách hoàn 100%/50%/0% theo mốc ngày tới sự kiện,
  chi phí đã phát sinh tách riêng.
- Bước: hủy ở từng bậc bằng đồng hồ giả lập, gồm đúng ngày biên.
- Kỳ vọng: tiền hoàn đúng bậc, chi phí phát sinh có dòng chi tiết, thời hạn
  chuyển hoàn và chứng từ rõ ràng; ngày biên không lệch múi giờ.

### TC-020 · Bảo lưu credit thay hoàn tiền (#65)
- Bước: hủy chọn bảo lưu, dùng credit cho booking mới, dùng quá số dư, dùng
  sau hạn credit.
- Kỳ vọng: credit trừ đúng, không âm, hết hạn không dùng được và có nhắc trước.

### TC-021 · Clawback hoa hồng nền tảng/đối tác (#67)
- Tiền điều kiện: booking qua đối tác giới thiệu, hoa hồng đã ghi nhận.
- Bước: hủy và hoàn tiền một phần/toàn phần.
- Kỳ vọng: hoa hồng đảo ngược tương ứng, payout kỳ sau không chi phần đã
  hoàn; sổ hoa hồng giữ cả bút toán gốc và đảo.

### TC-022 · Coupon lạm dụng (#44)
- Bước: dùng mã vượt lượt toàn hệ thống, dùng lại cùng tài khoản, thử mã
  hàng loạt, áp mã ngoài phạm vi nhà cung cấp/ngày sự kiện, cộng dồn hai mã
  không cho cộng dồn.
- Kỳ vọng: mọi trường hợp bị chặn đúng lý do; lượt dùng không vượt giới hạn
  khi gửi đồng thời; ai chịu chi phí giảm giá ghi đúng bên.

### TC-023 · Tự giới thiệu và vòng affiliate (#97)
- Bước: đối tác tự đặt dịch vụ bằng mã của mình; A giới thiệu B, B giới
  thiệu ngược A cho cùng booking.
- Kỳ vọng: không ghi nhận hoa hồng tự giới thiệu/vòng; attribution giữ
  nguồn hợp lệ đầu tiên theo chính sách.

### TC-024 · Hoa hồng nhân viên đảo ngược khi hủy (#78)
- Tiền điều kiện: sale hưởng hoa hồng booking đã cọc, kỳ lương chưa chốt.
- Bước: khách hủy hoàn tiền; chốt kỳ lương.
- Kỳ vọng: hoa hồng sale đảo ngược trước chốt; phiếu lương không gồm khoản
  đã hủy; nếu đã trả lương thì ghi khấu trừ kỳ sau có giải trình.

### TC-025 · Payout ngưỡng và tài khoản nhận (#68)
- Bước: payout dưới ngưỡng, đổi tài khoản nhận rồi payout ngay, payout hai
  lần cùng kỳ.
- Kỳ vọng: dưới ngưỡng chuyển kỳ sau; tài khoản mới áp dụng thời gian chờ/
  xác thực lại; không chi trùng.

## Cặp đôi, gia đình, khách mời (#15–#34)

### TC-026 · Gia đình không thấy ngân sách/sổ mừng mặc định (#16, #24)
- Tiền điều kiện: mẹ cô dâu được mời xem khách + checklist.
- Bước: mở mọi màn hình/API/export liên quan ngân sách, sổ mừng.
- Kỳ vọng: không thấy số tiền ở giao diện, API, export, thông báo; cấp
  quyền sổ mừng riêng thì mới thấy, thu hồi thì mất ngay, audit ghi cả hai.

### TC-027 · RSVP token theo hộ và theo lễ (#22)
- Tiền điều kiện: hộ A mời lễ gia tiên + tiệc nhà gái, không mời tiệc nhà trai.
- Bước: mở link, RSVP từng lễ, thử sửa ID hộ/lễ trong yêu cầu.
- Kỳ vọng: chỉ thấy và trả lời lễ được mời; sửa ID bị từ chối; danh sách
  khách cập nhật đúng số người đi kèm/trẻ em/ăn chay.

### TC-028 · Dò và thu hồi token thiệp (#22)
- Bước: thử token ngẫu nhiên hàng loạt; thu hồi link đã gửi nhầm; mở link cũ.
- Kỳ vọng: rate limit/chậm dần, không đoán được token hợp lệ; link thu hồi
  ngừng ngay, link mới hoạt động, link hộ khác không ảnh hưởng.

### TC-029 · Nhập khách Excel trùng và lỗi dòng (#20)
- Tiền điều kiện: file có trùng tên/SĐT, thiếu cột, SĐT sai định dạng, công
  thức Excel trong ô tên.
- Bước: nhập, xem trước, xác nhận.
- Kỳ vọng: báo trùng/lỗi từng dòng trước khi lưu, không ghi đè im lặng;
  công thức không thực thi/hiển thị an toàn; nhập lại cùng file không nhân đôi.

### TC-030 · Sơ đồ bàn vượt sức chứa (#23)
- Bước: xếp khách vượt sức chứa bàn, xếp hộ bị tách, xuất gửi nhà hàng.
- Kỳ vọng: cảnh báo vượt sức chứa và hộ bị tách; bản xuất ghi thời điểm/
  người xuất, số bàn dự kiến/bảo đảm/dự phòng tách rõ.

### TC-031 · Check-in QR trùng và mạng yếu (#29)
- Bước: quét QR khách hai lần, quét khi ngoại tuyến rồi đồng bộ, quét QR lễ khác.
- Kỳ vọng: lần hai báo đã đến; đồng bộ không nhân đôi; QR sai lễ bị từ chối.

### TC-032 · Album khách chờ duyệt (#30)
- Bước: khách tải ảnh qua QR, khách khác mở album, cặp đôi duyệt/gỡ ảnh.
- Kỳ vọng: ảnh chưa duyệt không công khai; duyệt mới hiện; gỡ thì biến mất
  khỏi album và link trực tiếp.

## Marketplace và đánh giá (#35–#52)

### TC-033 · RFQ chống spam/trùng lead (#39)
- Bước: gửi RFQ giống hệt nhiều lần, gửi vượt giới hạn ngày, gửi thiếu ngày/
  địa điểm/quy mô.
- Kỳ vọng: trùng bị gộp/cảnh báo, vượt giới hạn bị chặn có hướng dẫn, thiếu
  trường báo lỗi rõ; nhà cung cấp không nhận lead rác.

### TC-034 · So sánh báo giá cùng cấu trúc (#40)
- Tiền điều kiện: hai báo giá khác cách ghi VAT/phí/phụ phí.
- Bước: mở so sánh.
- Kỳ vọng: tổng chi phí quy về cùng cơ sở, khoản chưa gồm nổi bật, hạn báo
  giá và điều khoản hủy cạnh nhau; không xếp hạng chỉ theo giá thấp nhất
  gây hiểu nhầm.

### TC-035 · Đánh giá chỉ sau booking thật (#42)
- Bước: tài khoản chưa booking thử đánh giá; khách booking hoàn thành đánh
  giá; nhà cung cấp phản hồi; đánh giá chứa nội dung vi phạm.
- Kỳ vọng: chưa booking bị từ chối; đánh giá thật qua kiểm duyệt; phản hồi
  hiển thị kèm; nội dung vi phạm bị ẩn có lịch sử xử lý.

### TC-036 · Nhà cung cấp chưa xác minh không công khai (#43, #51)
- Bước: tạo storefront chưa duyệt, tìm kiếm công khai, duyệt rồi thu hồi
  huy hiệu.
- Kỳ vọng: chưa duyệt không hiện công khai; duyệt mới hiện; thu hồi huy hiệu
  cập nhật ngay, booking cũ vẫn truy cập được cho hai bên.

## Cách ly tenant và quyền (#2, #6, #7, #75–#76)

### TC-037 · Chéo tenant nhà cung cấp (#2)
- Tiền điều kiện: studio A và B có booking, khách, tồn kho riêng.
- Bước: dùng phiên A đọc/sửa/export/tải file đối tượng của B bằng ID thật.
- Kỳ vọng: 404 mọi trường hợp, không lộ trường nào, audit ghi nỗ lực bất thường.

### TC-038 · Chéo hồ sơ cưới (#16)
- Bước: cặp đôi X truy cập khách/ngân sách/sổ mừng/hợp đồng của hồ sơ Y.
- Kỳ vọng: từ chối như không tồn tại; token thiệp Y không dùng cho X.

### TC-039 · Freelancer chỉ thấy ca được giao (#76)
- Tiền điều kiện: freelancer có ca studio A, đồng thời ca studio B.
- Bước: mở lịch/chi tiết khách ở hai ngữ cảnh; sau ca 7 ngày mở lại.
- Kỳ vọng: mỗi ngữ cảnh chỉ thấy ca của studio đó, không giá vốn/lương
  người khác; hết thời hạn thì chi tiết khách bị ẩn, chứng từ thu nhập còn xem.

### TC-040 · Nhân viên nghỉ việc thu hồi quyền (#90)
- Bước: thu hồi membership nhân viên còn booking tương lai và quyền gallery.
- Kỳ vọng: phiên/token hết hiệu lực ngay; hệ thống cảnh báo việc chưa bàn
  giao; người nhận bàn giao thấy đủ hồ sơ.

### TC-041 · Hỗ trợ nền tảng không xem im lặng (#71)
- Bước: `PLATFORM_SUPPORT` mở chi tiết sổ mừng/gallery không có phiếu;
  mở qua break-glass có lý do và hạn.
- Kỳ vọng: không phiếu bị từ chối; break-glass xem được trong hạn, mọi lượt
  xem ghi audit và chủ dữ liệu thấy nhật ký.

## Vận hành nhà cung cấp (#73–#94)

### TC-042 · Váy buffer giặt ủi (#79–#80)
- Tiền điều kiện: váy V trả chiều ngày D, giặt/kiểm tra cần 2 ngày.
- Bước: đặt thuê V ngày D+1 và D+3; ghi hư hỏng khi trả kèm ảnh.
- Kỳ vọng: D+1 bị chặn vì buffer; D+3 đặt được; khấu trừ ký quỹ có dòng chi
  tiết + ảnh bằng chứng, phần còn lại hoàn đúng.

### TC-043 · Gallery hết hạn và chọn ảnh (#83–#84)
- Tiền điều kiện: gallery chọn ảnh hạn 30 ngày, quyền xem/chọn/tải tách riêng.
- Bước: chọn ảnh, bình luận retouch, tải file gốc bằng token chỉ xem, mở
  sau hết hạn, gia hạn bởi studio.
- Kỳ vọng: chọn/bình luận lưu đúng ảnh; token xem không tải gốc; hết hạn
  ngừng truy cập nhưng không xóa file; gia hạn khôi phục quyền.

### TC-044 · Số bàn bảo đảm nhà hàng (#85–#86)
- Tiền điều kiện: dự kiến 50 bàn, bảo đảm 45, dự phòng 3, hạn chốt T-7.
- Bước: chốt 42 bàn trước hạn; tiệc thực tế dùng 47 bàn; quyết toán.
- Kỳ vọng: tính tiền tối thiểu 45 bàn bảo đảm + 2 bàn dự phòng đã dùng theo
  điều khoản; BEO, sơ đồ sảnh, phát sinh khớp quyết toán.

### TC-045 · Phân công ekip thay thế sát ngày (#76–#77)
- Tiền điều kiện: photographer chính báo ốm trước ngày cưới, người thay thế
  đang có ca khác chồng buffer di chuyển.
- Bước: mời thay thế, cặp đôi xác nhận thay đổi nhân sự đích danh.
- Kỳ vọng: cảnh báo trùng buffer; thay thế chỉ chốt khi lịch khả thi và cặp
  đôi xác nhận nếu hợp đồng cam kết đích danh; thông báo mọi bên.

### TC-046 · Nhập dữ liệu nhà cung cấp Excel (#94)
- Tiền điều kiện: file khách/tồn kho có dòng trùng serial váy, thiếu giá,
  cột lạ.
- Bước: nhập vào tổ chức, xem trước lỗi, xác nhận một phần hợp lệ.
- Kỳ vọng: không ghi đè im lặng, lỗi từng dòng rõ, serial trùng bị chặn,
  nhập lại không nhân đôi; dữ liệu tổ chức khác không ảnh hưởng.

### TC-047 · CRM tranh chấp nguồn lead (#73)
- Bước: hai sale cùng nhận lead trùng SĐT/ngày cưới; chuyển lead; chốt booking.
- Kỳ vọng: hệ thống cảnh báo trùng nguồn, lịch sử chăm sóc giữ nguyên khi
  chuyển, hoa hồng tính cho sale theo quy tắc đã cấu hình.

## Nền tảng và tăng trưởng (#95–#112)

### TC-048 · Giới hạn gói thuê bao (#95)
- Bước: tổ chức chạm giới hạn chi nhánh/nhân sự của gói, tạo thêm.
- Kỳ vọng: chặn đúng giới hạn, dữ liệu cũ vẫn xem/sửa được, nâng gói thì
  tạo tiếp được; không mất dữ liệu khi hạ gói.

### TC-049 · API khóa và webhook đối tác (#102)
- Bước: gọi API bằng khóa thu hồi, khóa tổ chức khác, webhook sai chữ ký,
  vượt rate limit gói.
- Kỳ vọng: từ chối đúng mã lỗi, không lộ dữ liệu chéo tổ chức, 429 kèm
  `Retry-After`.

### TC-050 · AI không bịa giá/lịch (#99–#100)
- Bước: hỏi trợ lý AI giá/lịch trống không có dữ liệu; nhập khách bằng AI
  từ ảnh mờ.
- Kỳ vọng: AI nói rõ chưa có dữ liệu, trích nguồn kế hoạch thật khi trả lời;
  kết quả nhập chờ người dùng duyệt mới lưu, không tự ghi đè danh sách khách.

## Ghi nhận kết quả

Mỗi lần chạy bộ case ghi: phiên bản/commit, môi trường, người chạy, kết quả
từng case, lỗi liên kết issue. Case thất bại chặn cổng giai đoạn tương ứng
theo [test-plan.md](test-plan.md) mục 7; sửa xong chạy lại case lỗi + case
hồi quy liên quan, không chỉ chạy case vừa sửa.
