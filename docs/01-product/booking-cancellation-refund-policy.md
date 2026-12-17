# Chính sách đặt lịch, huỷ và hoàn tiền — Wedding Hub

Khung chính sách cho lõi đặt lịch/thương mại (tính năng #53–#72 trong
[feature-catalog.md](feature-catalog.md)). Yêu cầu hệ thống:
[requirements.md](requirements.md); giá/gói:
[pricing-and-packages.md](pricing-and-packages.md); luồng:
[user-flows.md](user-flows.md).

> **Quan trọng:** mọi con số mặc định trong tài liệu này (thời hạn hold, tỷ
> lệ cọc, bậc hoàn tiền, phí đổi ngày…) đều là **quyết định mở — cần chủ dự
> án chốt**, kèm đề xuất mặc định để thảo luận. Chúng không phải cam kết với
> khách hàng cho tới khi chủ dự án chốt và rà soát pháp lý/kế toán. Nội dung
> pháp lý dưới đây là đầu vào thiết kế, không thay tư vấn luật/kế toán.

## 1. Nguyên tắc khung

1. **Chính sách ghi trong hợp đồng là chính sách được áp dụng.** Bậc hoàn,
   phí đổi ngày, hạn chốt số bàn, điều kiện ký quỹ hiển thị cho cặp đôi
   **trước khi đặt cọc**, chốt vào hợp đồng điện tử (#59) và không thay đổi
   hồi tố khi nền tảng/nhà cung cấp sửa chính sách mặc định sau này.
2. **Nền tảng đặt khung tối thiểu, nhà cung cấp cấu hình trong khung.** Nhà
   cung cấp được chọn tỷ lệ cọc/bậc hoàn theo danh mục dịch vụ của mình
   nhưng không thấp hơn chuẩn bảo vệ khách hàng của nền tảng và không mâu
   thuẫn pháp luật. Mức khung tối thiểu là quyết định mở.
3. **Mọi số tiền hoàn truy vết được.** Hoàn tiền tính từ từng khoản đã thu
   (loại tiền, thời điểm, điều khoản), tách chi phí đã phát sinh có chứng
   từ; hệ thống trình bày bảng tính cho hai bên trước khi thực hiện (#65).
4. **Không giữ lịch miệng, không xác nhận tiền bằng ảnh chụp.** Hold có thời
   hạn; chỉ cọc đối soát từ biến động số dư/sao kê mới khoá lịch chính thức
   (#54, #62).
5. **Ưu tiên đổi ngày/bảo lưu trước khi hoàn tiền mặt** khi hai bên đồng ý,
   vì ngày đẹp và tài nguyên đã giữ là giá trị thật của cả hai phía; nhưng
   khách hàng luôn có quyền chọn hoàn theo bậc nếu không muốn bảo lưu.

## 2. Phân biệt loại tiền

Gọi đúng loại tiền quyết định cách xử lý khi huỷ, thời điểm hoá đơn và kế
toán (#63). Hệ thống bắt buộc chọn loại cho mọi khoản thu:

| Loại tiền | Định danh | Bản chất | Khi huỷ | Hoá đơn |
|---|---|---|---|---|
| Đặt cọc | `Deposit` | Bảo đảm giao kết/thực hiện hợp đồng | Xử lý theo thoả thuận trong hợp đồng và pháp luật dân sự về đặt cọc (bên đặt cọc từ chối thực hiện có thể mất cọc; bên nhận cọc từ chối thực hiện phải trả cọc và khoản tương đương, trừ thoả thuận khác) | Không lập hoá đơn khi nhận cọc bảo đảm; lập khi dịch vụ hoàn thành/thu tiền dịch vụ |
| Thanh toán trước | `Prepayment` | Trả trước một phần giá dịch vụ | Hoàn phần chưa thực hiện trừ chi phí đã phát sinh và phí huỷ theo bậc đã thoả thuận | Lập hoá đơn khi thu tiền trước/trong khi cung cấp dịch vụ |
| Ký quỹ tài sản | `SecurityDeposit` | Bảo đảm thuê váy/vỏ tráp/thiết bị/đạo cụ | Hoàn theo kết quả kiểm tra bàn giao; khấu trừ hư hỏng/mất mát có bằng chứng | Không phải doanh thu dịch vụ; chỉ phần khấu trừ bồi thường mới xử lý chứng từ tương ứng |
| Bảo lưu credit | `credit_balance` | Giá trị đã trả chuyển thành số dư dùng cho ngày/dịch vụ khác | Hết hạn bảo lưu theo điều khoản đã ghi; không tự chuyển thành tiền mặt nếu hợp đồng không quy định | Theo dịch vụ thực tế khi sử dụng credit |

Hệ thống không cho nhập một khoản "cọc" mơ hồ: mỗi khoản phải thu
(`Receivable`) mang loại tiền, mốc thanh toán, hạn, mã đối soát và điều
khoản hoàn tương ứng (#60–#63).

## 3. Giữ lịch tạm (hold)

- Hold khoá tài nguyên (người, sảnh, phòng, váy, xe, thiết bị) trong thời
  hạn ngắn để cặp đôi ký hợp đồng/đặt cọc; hết hạn tự giải phóng và thông
  báo hai bên (#54). Hold hiển thị khác booking đã cọc trên mọi lịch.
- Một cặp đôi không giữ đồng thời quá số hold cho cùng một nhu cầu để tránh
  khoá thị trường ngày đẹp; nhà cung cấp không tự gia hạn hold vô hạn.
- **Quyết định mở — cần chủ dự án chốt:** thời hạn hold mặc định và điều
  kiện gia hạn. *Đề xuất mặc định:* 48 giờ cho dịch vụ thường, 24 giờ khi
  ngày sự kiện trong vòng 30 ngày hoặc ngày đẹp cao điểm; gia hạn tối đa 1
  lần khi hai bên xác nhận trong hệ thống. Có thu phí giữ chỗ hay không cũng
  là quyết định mở; đề xuất không thu phí ở giai đoạn đầu.

## 4. Đặt cọc và lịch thanh toán

Tỷ lệ cọc thực tế thị trường dao động rộng theo danh mục (studio thường
20–50% giá trị hợp đồng; thuê váy ký quỹ 30–100% giá thuê; decor/planner
30–50%; xe khoảng 20%) nên hệ thống **không hard-code một tỷ lệ duy nhất**:
cấu hình theo nhà cung cấp × danh mục trong khung nền tảng.

- **Quyết định mở — cần chủ dự án chốt:** tỷ lệ cọc mặc định theo danh mục
  và số mốc thanh toán. *Đề xuất mặc định:* cọc 30% khi ký để khoá lịch,
  đợt hai 50% trước ngày sự kiện 7–14 ngày (nhà hàng/decor) hoặc khi hoàn
  thành phần chính (studio), quyết toán phần còn lại sau nghiệm thu; ký quỹ
  tài sản tách riêng, đề xuất 50–100% giá thuê tuỳ giá trị thay thế.
- Quá hạn một mốc thanh toán: nhắc tự động, gia hạn theo chính sách; quá hạn
  dài không liên lạc được thì nhà cung cấp có quyền yêu cầu huỷ theo điều
  khoản đã ghi, không tự ý huỷ lịch của khách đã cọc một phần mà không thông
  báo.
- Người trả tiền có thể là bố mẹ/người thân: hệ thống ghi người trả thực tế
  để hoàn tiền đúng người, nhưng quyền quyết định huỷ/đổi thuộc chủ hồ sơ
  cưới và bên ký hợp đồng.

## 5. Huỷ bởi cặp đôi và bậc hoàn tiền

Bậc hoàn tính theo **thời gian còn lại tới ngày sự kiện** tại thời điểm yêu
cầu huỷ được ghi nhận trong hệ thống, áp dụng trên phần tiền đã thu thuộc
loại đặt cọc/thanh toán trước, sau khi trừ chi phí đã phát sinh không hoàn
(mục 7).

**Quyết định mở — cần chủ dự án chốt** bậc hoàn mặc định của nền tảng.
*Đề xuất mặc định để thảo luận* (nhà cung cấp cấu hình trong khung, hiển thị
trước khi cọc):

| Thời điểm huỷ trước ngày sự kiện | Hoàn phần đã thu (sau trừ chi phí phát sinh) | Ghi chú |
|---|---:|---|
| Trên 90 ngày | 100% hoặc bảo lưu 100% credit | Ưu tiên bảo lưu/đổi ngày |
| 61–90 ngày | 80% | |
| 31–60 ngày | 50% | |
| 15–30 ngày | 30% | |
| 8–14 ngày | 10% | |
| Trong 7 ngày / no-show | 0% | Trừ bất khả kháng mục 8 |

Quy trình: gửi yêu cầu huỷ trong booking → hệ thống tính bảng hoàn/credit →
bên còn lại xác nhận → hoàn tiền về đúng tài khoản người trả trong thời hạn
cam kết, đảo ngược hoa hồng (clawback #67), nhả tài nguyên, đóng booking kèm
chứng từ/thanh lý (#65, #72). **Quyết định mở:** thời hạn chuyển khoản hoàn
tiền; *đề xuất* tối đa 7 ngày làm việc kể từ khi hai bên xác nhận bảng tính.

Huỷ một phần (giảm hạng mục trong combo, bớt khuôn mặt makeup, giảm số bàn
dưới mức bảo đảm): tính lại gói, khuyến mãi, cọc và hoa hồng theo hạng mục
còn lại; phần giảm áp dụng bậc hoàn như huỷ tương ứng nếu đã qua hạn chốt
của hạng mục đó.

## 6. Đổi ngày, đổi hạng mục

- Đổi ngày là yêu cầu thay đổi (#64): kiểm tra lại toàn bộ tài nguyên, nhân
  sự đích danh và giá mùa vụ ở ngày mới; chênh lệch giá và phí đổi (nếu có)
  ghi phụ lục, hai bên ký trước khi nhả ngày cũ.
- **Quyết định mở — cần chủ dự án chốt:** số lần đổi miễn phí và phí đổi mặc
  định. *Đề xuất mặc định:* đổi 1 lần miễn phí phí nền tảng nếu báo trước
  trên 60 ngày và ngày mới còn trống (chênh lệch giá mùa vụ vẫn tính); đổi
  sát ngày hoặc lần thứ hai trở đi áp phí theo thoả thuận ghi trong hợp đồng.
- Đổi hạng mục (thực đơn, số bàn, số ảnh retouch, số người makeup): phụ lục
  thay đổi, cập nhật lịch thanh toán; giảm hạng mục sau hạn chốt áp bậc hoàn
  của phần giảm.

## 7. Chi phí đã phát sinh không hoàn

Các khoản đã chi thật cho booking và có chứng từ không nằm trong phần hoàn:
vải đã cắt/may theo số đo, in ấn thiệp/album, hoa tươi đã đặt, nguyên liệu
tiệc đã mua theo số bàn bảo đảm, vé địa điểm, nhân sự/freelancer đã giữ lịch
và không thể huỷ, phí di chuyển khảo sát đã thực hiện. Nhà cung cấp phải khai
khoản phát sinh kèm chứng từ/ảnh bằng chứng; nền tảng kiểm tra khi tranh
chấp. Không khai được chứng từ thì không trừ vào tiền hoàn.

Số bàn nhà hàng: giảm dưới số bàn bảo đảm sau hạn chốt vẫn thanh toán theo
mức bảo đảm đã ký; bàn dự phòng chỉ tính tiền khi sử dụng hoặc theo điều
khoản riêng đã ghi (#85). Hạn chốt số bàn và tỷ lệ bảo đảm là cấu hình theo
nhà hàng; *đề xuất mặc định* chốt trước 7–10 ngày, bảo đảm 90–95% số bàn dự
kiến — **quyết định mở cần chốt theo vận hành thật của nhà hàng thí điểm**.

## 8. Bất khả kháng

Thiên tai, dịch bệnh/hạn chế tụ tập theo cơ quan nhà nước, tang sự của gia
đình trực hệ, địa điểm bị đóng cửa bất khả kháng: ưu tiên đổi ngày/bảo lưu
credit toàn bộ phần đã thu trừ chi phí phát sinh không tránh được; nếu không
thể đổi, hoàn theo thoả thuận riêng có bằng chứng. Điều khoản bất khả kháng
phải ghi sẵn trong mẫu hợp đồng, không ứng biến khi sự cố xảy ra.

## 9. Nhà cung cấp huỷ hoặc không thực hiện

- Nhà cung cấp tự huỷ, đóng cửa, hoặc không cung cấp được nhân sự/tài nguyên
  đã cam kết đích danh: hoàn 100% phần đã thu cho hạng mục không thực hiện,
  bồi thường theo điều khoản hợp đồng/pháp luật đặt cọc, và nền tảng hỗ trợ
  tìm nhà cung cấp thay thế tương đương trong khả năng dữ liệu lịch trống.
- Thay nhân sự đích danh (photographer, makeup artist, MC) vì ốm/sự cố: chỉ
  thay khi khách đồng ý với người thay thế tương đương; khách không đồng ý
  thì áp dụng như nhà cung cấp huỷ hạng mục đó.
- Vi phạm lặp lại ảnh hưởng huy hiệu xác minh, vị trí hiển thị và quyền nhận
  lead; xử lý theo quy trình kiểm duyệt (#43, #51).
- **Quyết định mở — cần chủ dự án chốt:** mức bồi thường mặc định ngoài hoàn
  tiền và cơ chế quỹ bảo đảm/trách nhiệm của nền tảng khi nhà cung cấp mất
  khả năng hoàn tiền. *Đề xuất mặc định giai đoạn đầu:* nền tảng chưa giữ
  tiền khách nên không cam kết bồi thường thay nhà cung cấp; cam kết của nền
  tảng là xác minh, minh bạch lịch sử, hỗ trợ thay thế và loại bỏ nhà cung
  cấp vi phạm. Nếu sau này nền tảng giữ tiền hộ, chính sách này phải viết lại
  kèm mô hình pháp lý tương ứng.

## 10. Ai giữ tiền và trách nhiệm hoàn tiền

**Quyết định mở — cần chủ dự án chốt** (quyết định gốc kéo theo hoá đơn,
thuế, giấy phép và trách nhiệm hoàn tiền). *Đề xuất mặc định giai đoạn đầu:*
khách trả thẳng tài khoản nhà cung cấp qua VietQR riêng từng khoản, nền tảng
đối soát tự động và thu hoa hồng/phí riêng; nhà cung cấp là bên hoàn tiền cho
khách, nền tảng tính bảng hoàn, theo dõi hạn hoàn và clawback hoa hồng.
Phương án nền tảng giữ/chi trả hộ chỉ triển khai khi có mô hình pháp lý/kế
toán và tài khoản riêng phù hợp.

## 11. Tranh chấp

Hai bên không đồng ý bảng tính huỷ/hoàn/phát sinh thì mở tranh chấp (#71):
hồ sơ bằng chứng gồm báo giá, hợp đồng/phụ lục, lịch sử chat chốt thoả
thuận, giao dịch đối soát, biên bản phát sinh/bàn giao. Nền tảng phân xử dựa
trên điều khoản đã ký và bằng chứng, trong hạn xử lý công bố; kết quả thực
hiện bằng hoàn tiền/bồi thường/clawback và ghi vào lịch sử nhà cung cấp.
Chính sách hỗ trợ/tranh chấp vận hành: [support-and-training.md](../06-operations-customers/support-and-training.md).
