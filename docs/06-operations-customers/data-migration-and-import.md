# Di Trú Và Nhập Dữ Liệu — Wedding Hub

> Áp dụng nhập khách #20, nhập dữ liệu nhà cung cấp #94, AI nhập khách #100.
> Nguyên tắc xuyên suốt: xem trước, báo lỗi từng dòng, không ghi đè im lặng,
> quay lui được theo đợt nhập.

## 1. Phạm vi nhập

| Loại | Nguồn thường gặp | Đích |
|---|---|---|
| Khách mời theo hộ | Excel/CSV, dán danh sách, danh bạ | Hồ sơ cưới, phía mời, lễ được mời |
| Khách hàng/lead nhà cung cấp | Excel, phần mềm cũ, sổ sale | CRM #73 |
| Dịch vụ/gói/bảng giá | Excel, báo giá cũ | Storefront #35–#36 |
| Nhân sự/freelancer | Excel nhân sự | Hồ sơ nhân sự, kỹ năng, lịch bận #75 |
| Tồn kho váy/thiết bị/tráp | Excel kho | Từng chiếc serial, size, vị trí #79, #81 |
| Lịch đã đặt ngoài hệ thống | Sổ lịch, Excel | Tài nguyên/booking lịch sử để chống trùng |
| Sổ tiền mừng cũ | Excel riêng tư | Chỉ chủ hồ sơ cưới nhập, quyền riêng |

Không nhập mật khẩu, số thẻ, dữ liệu ngân hàng đầy đủ của khách từ file;
tài khoản nhận tiền cấu hình riêng có xác thực lại.

## 2. Quy trình một đợt nhập

1. **Tải file** Excel/CSV trong phạm vi tổ chức/hồ sơ cưới; kiểm tra loại
   file, dung lượng, quét mã độc; file tạm xóa sau đợt nhập.
2. **Ánh xạ cột:** hệ thống gợi ý theo tiêu đề, người nhập xác nhận từng
   cột đích, cột không dùng bị bỏ qua rõ ràng. Mẫu file chuẩn tải về được
   cho từng loại nhập.
3. **Xem trước:** số dòng đọc được, dòng lỗi, dòng trùng, dòng sẽ tạo mới/
   cập nhật; hiển thị mẫu dữ liệu đã chuẩn hóa (SĐT, ngày âm/dương, tiền).
4. **Chọn cách xử lý trùng:** bỏ qua, cập nhật trường trống, hoặc cập nhật
   có chọn lọc từng nhóm; mặc định bỏ qua dòng trùng, không ghi đè.
5. **Xác nhận nhập:** chạy job nền theo đợt, tiến độ rõ, một đợt có mã nhập
   để truy vết và quay lui.
6. **Báo cáo sau nhập:** tạo mới/cập nhật/bỏ qua/lỗi từng dòng tải về được;
   đối chiếu tổng số và kiểm tra mẫu trên giao diện.

## 3. Chuẩn hóa và kiểm tra

- Tên: giữ dấu tiếng Việt, cắt khoảng trắng thừa, không tự sửa tên riêng.
- SĐT: chuẩn hóa mã quốc gia, báo dòng sai định dạng; SĐT là khóa gợi ý
  trùng, không tự gộp hai người chỉ vì trùng SĐT hộ gia đình.
- Ngày/giờ: nhận định dạng ngày Việt Nam rõ ràng, cảnh báo ngày mơ hồ
  (03/04), ngày âm ghi riêng không tự suy diễn thành ngày dương.
- Tiền: số nguyên đồng, cảnh báo ô chứa công thức/chữ; không thực thi công
  thức Excel, vô hiệu ký tự mở đầu công thức khi xuất lại.
- Danh mục/phía mời/lễ: khớp taxonomy/giá trị cho phép, giá trị lạ vào danh
  sách chờ ánh xạ, không tự tạo danh mục công khai.
- Serial váy/thiết bị: duy nhất trong tổ chức; trùng serial chặn dòng đó.
- Lịch đã đặt: kiểm tra trùng tài nguyên + buffer như booking thật; dòng
  trùng lịch báo lỗi, không ép nhập gây trùng lịch.

## 4. Chống trùng

- Khách mời: gợi ý trùng theo SĐT, tên + phía mời + quan hệ; một hộ nhiều
  người không bị gộp thành một khách.
- Lead/khách hàng vendor: trùng SĐT + ngày cưới dự kiến cảnh báo tranh chấp
  nguồn sale, giữ lịch sử chăm sóc cũ.
- Nhân sự: trùng email/SĐT trong tổ chức chặn tạo tài khoản đôi; một người
  thuộc nhiều tổ chức vẫn hợp lệ.
- Nhập lại cùng file: nhận diện đợt/dòng đã nhập, không nhân đôi dữ liệu.

## 5. AI nhập dữ liệu (#100)

AI đọc ảnh/danh sách/báo giá chỉ tạo bản nháp ánh xạ; người dùng duyệt từng
nhóm trước khi lưu. AI không tự gửi thiệp, không tự chốt giá/lịch, không
ghi đè dữ liệu hiện có. Dữ liệu gửi AI theo đồng ý ở
[privacy](../04-security-privacy/privacy-and-compliance.md).

## 6. Quay lui đợt nhập

- Mỗi đợt nhập lưu danh sách bản ghi tạo mới và giá trị trước của bản ghi
  cập nhật trong thời hạn đề xuất 30 ngày.
- Quay lui xóa bản ghi tạo mới chưa phát sinh booking/thanh toán/RSVP; bản
  ghi đã phát sinh nghiệp vụ thật thì không xóa cứng, chỉ đánh dấu và xử lý
  thủ công có audit.
- Quay lui cần quyền tương đương quyền nhập + lý do; kết quả quay lui báo
  cáo như một đợt nhập ngược.

## 7. Di trú từ hệ thống cũ của nhà cung cấp

1. Khảo sát dữ liệu cũ: khách, lịch tương lai, cọc đang giữ, tồn kho, nhân sự.
2. Nhập thử vào staging/demo của tổ chức, đối chiếu số booking tương lai,
   tổng cọc, lịch tài nguyên ngày cao điểm.
3. Chạy song song ngắn hạn: lịch mới nhập cả hai nơi hoặc chốt ngày cắt
   chuyển, tránh hai nguồn sự thật kéo dài.
4. Ngày cắt chuyển: khóa nhập lịch cũ, nhập phần chênh lệch, kiểm tra trùng
   lịch toàn bộ ngày tương lai, đào tạo nhân sự theo
   [support-and-training.md](support-and-training.md).
5. Sau cắt chuyển: theo dõi đối soát/lead/hold tuần đầu, hỗ trợ tăng cường.

*Quyết định mở — cần chủ dự án chốt:* có dịch vụ di trú trả phí/hỗ trợ tận
nơi cho nhà hàng/studio lớn không, và giới hạn số dòng mỗi đợt nhập theo gói.

## 8. Bảo mật khi nhập

Quyền nhập theo [rbac](../04-security-privacy/rbac-permission-matrix.md);
file nhập chứa SĐT/sổ mừng là dữ liệu nhạy cảm: truyền/lưu mã hóa, link tải
báo cáo lỗi hết hạn, audit người nhập/xuất/quay lui. Không gửi file khách
thật qua kênh cá nhân để "nhờ nhập hộ" ngoài hệ thống.
