# Quyền Riêng Tư Và Tuân Thủ — Wedding Hub

> Thiết kế đích v1.0.0. Tài liệu này là đầu vào thiết kế sản phẩm, **không
> phải tư vấn pháp lý**. Trước khi vận hành thật phải có rà soát pháp lý về
> Nghị định 13/2023/NĐ-CP về bảo vệ dữ liệu cá nhân (PDPD), Luật Giao dịch
> điện tử 2023, hóa đơn/thuế và điều khoản marketplace; xem
> [risk-register.md](../06-operations-customers/risk-register.md).
> Liên quan: [security-rules.md](security-rules.md),
> [rbac-permission-matrix.md](rbac-permission-matrix.md),
> [glossary.md](../01-product/glossary.md).

## 1. Nguyên tắc

1. **Mục đích rõ ràng, thu thập tối thiểu.** Mỗi trường dữ liệu cá nhân phải
   gắn một mục đích vận hành cụ thể (gửi thiệp, xếp bàn, thực hiện booking,
   đối soát). Không thu "để dành".
2. **Đồng ý tách theo mục đích.** Vận hành booking, thông báo giao dịch,
   marketing, dùng ảnh quảng cáo, chia sẻ cho nhà cung cấp, phân tích/AI là
   các đồng ý riêng; im lặng không phải đồng ý; rút đồng ý dễ như khi cho.
3. **Cặp đôi nhập dữ liệu khách không thay khách đồng ý.** Khách mời chỉ
   nhận thông tin cần cho sự kiện; marketing tới khách mời cần cơ sở đồng ý
   riêng của chính khách.
4. **Dữ liệu nhạy cảm mặc định ẩn.** Sổ tiền mừng, ngân sách, dị ứng/sức
   khỏe, tôn giáo, địa chỉ nhà, SĐT khách, ảnh gốc: hiển thị theo vai, ẩn
   với gia đình/khách/nhân sự không liên quan.
5. **Tách dữ liệu giữa các nhà cung cấp.** Nhà cung cấp A không thấy khách,
   giá, lịch chi tiết của nhà cung cấp B; nền tảng chỉ dùng số liệu tổng hợp
   ẩn danh cho phân tích thị trường (#104).

## 2. Loại dữ liệu và mục đích

| Nhóm dữ liệu | Ví dụ | Mục đích | Ai thấy mặc định |
|---|---|---|---|
| Tài khoản | Tên, email, SĐT, mật khẩu băm | Đăng nhập, thông báo giao dịch | Chính chủ; nền tảng metadata |
| Hồ sơ cưới | Tên cặp đôi, ngày/giờ lễ âm-dương, địa điểm, tôn giáo/phong tục nếu khai | Lập kế hoạch, checklist, thiệp | Cặp đôi; gia đình theo phần; vendor theo booking |
| Khách mời | Tên, hộ, quan hệ, phía mời, SĐT, địa chỉ, trẻ em, ăn chay/dị ứng | Thiệp/RSVP, xếp bàn, đón khách, suất ăn | Cặp đôi; gia đình phía mình nếu được cấp; nhà hàng số lượng/suất đặc biệt, không mặc định SĐT |
| Sổ tiền mừng/quà | Người mừng, số tiền, vàng/quà, phía nhà | Ghi nhớ, cảm ơn, đối chiếu phong bì | Chỉ cặp đôi; gia đình khi được cấp riêng |
| Ngân sách/hợp đồng | Dự toán, báo giá, cọc, còn nợ, bên chi trả | Kế hoạch, booking, quyết toán | Cặp đôi; vendor phần booking của mình |
| Thanh toán | Mã đối soát, số tiền, nội dung chuyển khoản, tài khoản nhận | Đối soát, hoàn tiền, payout, hóa đơn | Chủ khoản thu; cặp đôi khoản của mình; nền tảng phần phí/hoa hồng |
| Ảnh/video | Gallery, file gốc/RAW, ảnh khách tải, ảnh portfolio | Chọn ảnh, retouch, giao file, quảng cáo nếu đồng ý | Cặp đôi; studio thực hiện; khách theo token |
| Nhân sự/freelancer | Kỹ năng, lịch bận, ca làm, lương/hoa hồng, tài khoản nhận | Phân công, chấm công, trả lương | Chủ tổ chức; chính nhân sự phần của mình |
| Đối tác giới thiệu | Mã giới thiệu, hoa hồng, thông tin thuế/ngân hàng | Attribution, payout | Chính đối tác; nền tảng |
| Nhật ký kỹ thuật | IP, thiết bị, audit log, analytics | Bảo mật, vận hành, cải tiến | Nền tảng theo vai; chủ dữ liệu xem audit của mình |

Dữ liệu có thể là dữ liệu cá nhân nhạy cảm theo Nghị định 13/2023 (sức khỏe/
dị ứng, vị trí, tài chính) xử lý ở mức bảo vệ cao hơn: mã hóa khi truyền và
khi lưu, quyền hẹp, audit lượt xem/xuất.

## 3. Đồng ý và thông báo riêng tư

- Màn hình đăng ký/tạo hồ sơ cưới/đăng ký nhà cung cấp hiển thị thông báo
  xử lý dữ liệu: loại dữ liệu, mục đích, bên nhận, thời hạn lưu, quyền của
  chủ thể, cách liên hệ. Lưu `ConsentRecord`: người đồng ý, mục đích, phiên
  bản thông báo, thời điểm, kênh.
- Đồng ý riêng, không gộp ô tích sẵn: (a) điều khoản + vận hành dịch vụ;
  (b) thông báo marketing; (c) dùng ảnh/video cho portfolio/quảng cáo;
  (d) chia sẻ thông tin liên lạc cho nhà cung cấp khi gửi RFQ; (e) phân
  tích/AI trên dữ liệu của mình (#99–#100).
- Gửi RFQ (#39): cặp đôi thấy rõ nhà cung cấp nào nhận thông tin gì (ngày,
  địa điểm khu vực, quy mô, ngân sách khoảng) trước khi gửi; SĐT/email chỉ
  chia sẻ khi cặp đôi chọn hoặc khi đã vào hội thoại/booking.
  *Quyết định mở — cần chủ dự án chốt:* ẩn SĐT cặp đôi với vendor cho tới
  khi có báo giá được chấp nhận hay chia sẻ ngay khi RFQ.
- Khách mời mở thiệp lần đầu thấy thông báo ngắn: dữ liệu RSVP dùng để tổ
  chức tiệc, ai nhận (cặp đôi/nhà hàng số lượng), cách yêu cầu sửa/xóa.
  Lời chúc hiển thị công khai trên thiệp chỉ khi cặp đôi duyệt (#21, #30).
- Rút đồng ý: tắt marketing, rút quyền dùng ảnh quảng cáo, thu hồi link
  thiệp/gallery, ngắt chia sẻ với vendor chưa booking. Rút đồng ý không làm
  mất hiệu lực xử lý đã thực hiện hợp pháp trước đó và không xóa chứng từ
  giao dịch phải lưu theo luật.

## 4. Dữ liệu khách mời

- Danh sách khách là dữ liệu của hồ sơ cưới; nhà cung cấp chỉ nhận phần cần
  cho dịch vụ: nhà hàng nhận số bàn/suất ăn đặc biệt/sơ đồ bàn; đội đón
  khách nhận tên + mã check-in; makeup nhận tên người được trang điểm + dị
  ứng mỹ phẩm nếu khai. Không gửi toàn bộ danh sách kèm SĐT mặc định.
- Link RSVP riêng từng hộ (#22), khó đoán, thu hồi được; khách không thấy
  danh sách khách, số tiền mừng, ngân sách, ghi chú gia đình.
- Nhập khách từ Excel (#20): file nguồn xử lý trong phạm vi hồ sơ cưới,
  xóa file tạm sau nhập; cảnh báo khi file chứa cột nhạy cảm không cần thiết.
- Sau cưới, cặp đôi chọn lưu trữ, xuất về hoặc xóa danh sách khách; nhắc
  trước khi xóa vì sổ mừng/cảm ơn khách (#105) còn dùng.
  *Quyết định mở — cần chủ dự án chốt:* thời hạn lưu mặc định dữ liệu khách
  sau ngày cưới (đề xuất 24 tháng rồi hỏi lại chủ hồ sơ).

## 5. Sổ tiền mừng và ngân sách

- Sổ tiền mừng (#24) là dữ liệu riêng tư cao nhất phía cặp đôi: ẩn mặc định
  với `FAMILY_MEMBER`, không hiện trên thiệp/website cưới, không gửi cho
  nhà cung cấp, không dùng cho analytics/AI, không xuất nếu thiếu quyền
  riêng; mọi lượt xem/xuất ghi audit.
- QR mừng cưới trên thiệp (#21) là tùy chọn của cặp đôi; bật QR không đồng
  nghĩa công khai số tiền đã nhận. Hệ thống không hiển thị bảng xếp hạng
  người mừng.
- Ngân sách tách phía nhà trai/nhà gái/cặp đôi/chung (#18); cấp quyền xem
  ngân sách cho gia đình theo phía, không mặc định thấy phía còn lại.

## 6. Ảnh, video và đồng ý sử dụng hình ảnh

- Quyền truy cập gallery, tải file gốc, chia sẻ link là ba quyền riêng
  (#83–#84). Link gallery có hạn, thu hồi được; hết hạn thì ngừng tải,
  không tự xóa file gốc của studio/cặp đôi.
- Dùng ảnh cho portfolio/quảng cáo của studio/nền tảng cần đồng ý riêng của
  cặp đôi, ghi rõ phạm vi (website, mạng xã hội, quảng cáo trả phí), thời
  hạn; một trong hai người rút đồng ý thì gỡ khỏi kênh do nền tảng/studio
  kiểm soát trong thời hạn cam kết. *Quyết định mở — cần chủ dự án chốt:*
  thời hạn gỡ (đề xuất 7 ngày làm việc).
- Ảnh khách mời tải lên (#30): khách tải đồng ý hiển thị trong album cưới
  sau duyệt; cặp đôi gỡ được từng ảnh; khách yêu cầu gỡ ảnh của mình qua
  cặp đôi hoặc kênh hỗ trợ.
- Không nhận diện khuôn mặt, không gắn thẻ tự động, không huấn luyện AI
  trên ảnh khách nếu chưa có đồng ý riêng và đánh giá pháp lý.
- Metadata vị trí EXIF bị loại khỏi ảnh công khai; ảnh gốc giữ nguyên trong
  kho riêng của cặp đôi/studio.

## 7. Chia sẻ với bên thứ ba

| Bên nhận | Dữ liệu chia sẻ | Điều kiện |
|---|---|---|
| Nhà cung cấp nhận RFQ/booking | Nhu cầu, ngày, khu vực, sau đó chi tiết thực hiện | Cặp đôi gửi/chấp nhận; tối thiểu theo giai đoạn |
| Ngân hàng/cổng thanh toán | Số tiền, mã đối soát, thông tin chuyển khoản | Thực hiện/đối soát giao dịch |
| Nhà cung cấp hóa đơn điện tử, chữ ký số | Thông tin xuất hóa đơn/ký | Vendor/cặp đôi chọn dùng |
| Email/SMS/Zalo OA (#10, #103) | Địa chỉ nhận, nội dung thông báo | Thông báo giao dịch; marketing cần đồng ý riêng |
| Object storage, hạ tầng cloud | File, dữ liệu vận hành | Hợp đồng xử lý dữ liệu, khu vực lưu trữ rõ ràng |
| Đối tác bảo hiểm/trăng mật (#110–#111) | Chỉ khi người dùng chọn giới thiệu | Đồng ý riêng từng lần |
| Cơ quan nhà nước | Theo yêu cầu hợp pháp | Rà soát pháp lý trước khi cung cấp |

Không bán dữ liệu cá nhân. Không chia sẻ danh sách khách/sổ mừng cho đối
tác quảng cáo. Danh sách nhà xử lý phụ (sub-processor) công bố và cập nhật
khi thay đổi. *Quyết định mở — cần chủ dự án chốt:* khu vực lưu trữ dữ liệu
(Việt Nam hay nước ngoài) và thủ tục chuyển dữ liệu xuyên biên giới nếu có.

## 8. Quyền của chủ thể dữ liệu

Quy trình tiếp nhận qua ứng dụng và email hỗ trợ, xác minh danh tính tương
xứng mức nhạy cảm, ghi hồ sơ `DataSubjectRequest`, trả lời trong thời hạn
luật định (cần rà soát pháp lý xác nhận mốc cụ thể):

- **Biết/truy cập:** xem dữ liệu của mình, xuất hồ sơ cưới/dữ liệu tổ chức
  ở định dạng dùng được (Excel/JSON + file đính kèm).
- **Chỉnh sửa:** sửa thông tin sai; dữ liệu đã vào hợp đồng/hóa đơn sửa bằng
  phụ lục/chứng từ điều chỉnh, không viết lại lịch sử.
- **Rút đồng ý/hạn chế/phản đối:** theo mục 3; dừng marketing và chia sẻ
  không thiết yếu.
- **Xóa:** xóa tài khoản, hồ sơ cưới, gallery, danh sách khách theo mục 9;
  phần phải lưu theo nghĩa vụ kế toán/hợp đồng/tranh chấp được giữ tách,
  hạn chế truy cập, giải thích rõ cho người yêu cầu.
- Khách mời không có tài khoản yêu cầu sửa/xóa qua link thiệp hoặc kênh hỗ
  trợ; cặp đôi là đầu mối chính với khách của mình, nền tảng hỗ trợ kỹ thuật.
- Nhân viên/freelancer rời tổ chức: xuất chứng từ thu nhập của mình, yêu
  cầu xóa dữ liệu không còn cần; tổ chức giữ hồ sơ lương/hợp đồng theo
  nghĩa vụ lưu trữ.

## 9. Thời hạn lưu trữ

Đề xuất mặc định, *Quyết định mở — cần chủ dự án chốt* từng mốc với tư vấn
pháp lý/kế toán trước production:

| Dữ liệu | Đề xuất lưu | Sau hạn |
|---|---|---|
| Tài khoản đang hoạt động | Trong thời gian sử dụng | Xóa/ẩn danh khi đóng tài khoản |
| Hồ sơ cưới + khách mời | 24 tháng sau ngày cưới, hỏi lại chủ hồ sơ | Xóa hoặc lưu trữ theo chọn |
| Sổ tiền mừng | Theo hồ sơ cưới | Xóa cùng hồ sơ, không giữ bản riêng |
| Hợp đồng, hóa đơn, chứng từ thanh toán | Theo nghĩa vụ kế toán/pháp lý hiện hành | Lưu trữ hạn chế truy cập |
| Gallery/file gốc studio | Theo gói/hợp đồng, nhắc trước khi hết hạn tải | Xóa file gốc sau hạn + thông báo |
| Ảnh portfolio đã đồng ý | Tới khi rút đồng ý | Gỡ và xóa bản quảng cáo |
| Audit log | Đề xuất 24 tháng trực tuyến, lưu trữ dài hơn cho vụ tranh chấp | Xóa theo lịch |
| Log kỹ thuật/analytics | Ngắn hạn, tổng hợp ẩn danh | Xóa dữ liệu thô |
| Bản sao lưu | Vòng quay cố định (xem [deployment](../06-operations-customers/deployment-and-operations.md)) | Dữ liệu đã xóa hết khỏi sao lưu sau vòng quay |

Xóa phải lan tới cache, chỉ mục tìm kiếm, file storage; bản sao lưu hết hạn
theo vòng quay và không khôi phục dữ liệu đã xóa vào production trừ sự cố
toàn hệ thống có ghi nhận.

## 10. Tách dữ liệu nhà cung cấp và nhân viên

- Dữ liệu khách của nhà cung cấp (CRM #73, tồn kho, lương) thuộc tổ chức;
  nền tảng không dùng để chào bán cho nhà cung cấp khác, không lộ cho đối
  thủ cạnh tranh.
- Nhân viên nghỉ việc mất quyền truy cập ngay; không dùng tài khoản cá nhân
  làm kho file khách. Freelancer hết ca thì hết quyền xem chi tiết khách.
- Khi nhà cung cấp rời nền tảng: xuất dữ liệu của tổ chức, sau đó xóa/ẩn
  danh phần nền tảng không còn nghĩa vụ lưu; đánh giá công khai xử lý theo
  điều khoản đã công bố. *Quyết định mở — cần chủ dự án chốt:* giữ đánh giá
  ẩn danh sau khi vendor rời nền tảng hay gỡ toàn bộ.

## 11. Sự cố dữ liệu cá nhân

Phát hiện nghi rò rỉ → cô lập và bảo toàn bằng chứng → đánh giá phạm vi
(tenant, loại dữ liệu, số chủ thể) → thông báo nội bộ và cơ quan/chủ thể
theo nghĩa vụ Nghị định 13/2023 (mốc thời gian cần rà soát pháp lý xác nhận
trước production) → khắc phục, bổ sung kiểm thử, cập nhật
[risk-register.md](../06-operations-customers/risk-register.md). Không che
giấu sự cố với chủ dữ liệu bị ảnh hưởng.

## 12. Checklist trước khi nhập dữ liệu thật

- [ ] Thông báo riêng tư + điều khoản đã rà soát pháp lý, có phiên bản.
- [ ] Đồng ý tách mục đích hoạt động; rút đồng ý kiểm thử được.
- [ ] RBAC + break-glass + audit export chạy thật, không chỉ trên giấy.
- [ ] Quy trình yêu cầu chủ thể dữ liệu có người phụ trách và mốc trả lời.
- [ ] Thời hạn lưu trữ cấu hình được, job xóa/nhắc hạn đã kiểm thử.
- [ ] Danh sách nhà xử lý phụ và khu vực lưu trữ đã công bố.
- [ ] Kênh báo cáo sự cố và mẫu thông báo đã sẵn sàng.
- [ ] Dữ liệu demo (#14) tách hoàn toàn khỏi dữ liệu thật.

## 13. Quyết định mở

- *Quyết định mở — cần chủ dự án chốt:* chia sẻ SĐT cặp đôi ở bước RFQ; thời
  hạn lưu khách mời/gallery/audit; thời hạn gỡ ảnh portfolio; khu vực lưu
  trữ và chuyển dữ liệu xuyên biên giới; xử lý đánh giá khi vendor rời nền
  tảng; vai trò pháp lý của nền tảng (bên kiểm soát/xử lý dữ liệu) cho từng
  luồng cặp đôi–vendor–khách mời. Mọi mốc pháp lý trong tài liệu cần luật sư
  xác nhận trước khi mở dữ liệu thật.
