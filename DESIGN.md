# Định hướng thiết kế Wedding Hub

Tài liệu này tóm tắt định hướng thiết kế (design direction) của Wedding Hub
và trỏ tới đặc tả chi tiết trong `docs/02-design-frontend/`. Khi có mâu
thuẫn, đặc tả chi tiết trong `docs/02` là nguồn chuẩn; file này chỉ giữ
hướng tổng thể để người mới vào dự án nắm nhanh.

> Trạng thái: tài liệu khởi tạo 17/12/2026, chưa có mã nguồn giao diện.
> Mọi mô tả là thiết kế đích cho web responsive/PWA (Nuxt 4 + Nuxt UI v4),
> mobile Tauri ở giai đoạn sau dùng chung design system.

## Đặc tả chi tiết

| Tài liệu | Nội dung |
|---|---|
| [design-principles.md](docs/02-design-frontend/design-principles.md) | Nguyên tắc thiết kế toàn hệ thống: sản phẩm, UI/UX, backend, dữ liệu, bảo mật, vận hành |
| [frontend-requirements.md](docs/02-design-frontend/frontend-requirements.md) | Yêu cầu frontend chi tiết tới từng màn hình/component theo vai trò |
| [ui-design-rules.md](docs/02-design-frontend/ui-design-rules.md) | Quy tắc UI: bố cục, bảng dữ liệu, biểu mẫu, trạng thái, accessibility, design token |
| [validation-rules.md](docs/02-design-frontend/validation-rules.md) | Quy tắc validation dùng chung frontend/backend theo loại dữ liệu |

Luồng người dùng mà giao diện phải phục vụ:
[user-flows.md](docs/01-product/user-flows.md). Thuật ngữ hiển thị tiếng
Việt và định danh tiếng Anh tương ứng: [glossary.md](docs/01-product/glossary.md).

## Một sản phẩm, ba bề mặt cảm xúc khác nhau

Wedding Hub phục vụ ba nhóm người dùng có tâm thế rất khác nhau trên cùng
một hệ thống; thiết kế phải tách rõ ba bề mặt này thay vì dùng một phong
cách cho tất cả:

1. **Bề mặt cảm xúc (cặp đôi, gia đình, khách mời).** Thiệp online, website
   cưới, trang nhà cung cấp công khai, album ảnh. Ưu tiên hình ảnh lớn, chữ
   đọc tốt trên điện thoại, tải nhanh khi mở từ Zalo/Messenger, không bắt
   đăng nhập đối với khách mời. Đây là bề mặt tạo niềm tin và lan truyền:
   khách mời mở thiệp là lần đầu chạm vào thương hiệu.
2. **Bề mặt kế hoạch (cặp đôi quản lý đám cưới).** Dashboard tiến độ,
   checklist, ngân sách, khách mời, sơ đồ bàn. Ưu tiên rõ ràng: một màn hình
   biết ngay còn thiếu gì, hạn nào sắp tới, đã trả bao nhiêu còn nợ bao
   nhiêu. Số tiền, ngày tháng, trạng thái phải đọc không nhầm; cảnh báo vượt
   ngân sách/trùng lịch phải nổi bật hơn trang trí.
3. **Bề mặt vận hành (nhà cung cấp, nhân sự, quản trị nền tảng).** CRM,
   lịch tài nguyên, tồn kho, BEO, đối soát. Ưu tiên mật độ thông tin và tốc
   độ thao tác: bảng dữ liệu lọc/sắp xếp tốt, lịch nhìn theo ngày/tuần,
   trạng thái phân biệt bằng màu + nhãn chữ (không chỉ màu), thao tác hàng
   loạt, dùng được trên điện thoại hiện trường khi mạng yếu.

Ba bề mặt dùng chung design token, component nền (Nuxt UI v4) và quy ước
trạng thái, nhưng khác nhau về mật độ, cỡ chữ và mức độ trang trí.

## Nguyên tắc thị giác

- **Ảnh cưới là nhân vật chính, giao diện lùi lại.** Portfolio, thiệp và
  gallery dùng ảnh thật khổ lớn; chrome giao diện trung tính, không tranh
  chấp với ảnh. Không dùng ảnh stock giả lập nhà cung cấp thật.
- **Màu theo ngữ nghĩa trạng thái, nhất quán toàn hệ thống.** Còn lịch / đã
  giữ / đã cọc / đã xác nhận / đã huỷ / quá hạn phải có một bộ màu + nhãn
  duy nhất dùng ở mọi lịch, bảng và thẻ booking. Màu thương hiệu không được
  trùng màu trạng thái nguy hiểm/thành công.
- **Tiếng Việt là ngôn ngữ hiển thị mặc định**, viết đầy đủ dấu, câu ngắn,
  tránh thuật ngữ kỹ thuật với cặp đôi/khách mời ("giữ lịch tạm" thay vì
  "hold" trên bề mặt cảm xúc; thuật ngữ vận hành được phép ở bề mặt B2B kèm
  giải thích lần đầu). Song ngữ Việt/Anh cho thiệp/website cưới ở giai đoạn
  tăng trưởng (tính năng #107).
- **Số liệu tiền bạc và ngày tháng không bao giờ mơ hồ.** Tiền hiển thị định
  dạng Việt Nam kèm đơn vị; ngày hiển thị cả dương lịch và âm lịch ở ngữ
  cảnh lễ cưới; hạn chót hiển thị kèm "còn X ngày" khi gần hạn.
- **Riêng tư nhìn thấy được.** Phần nào gia đình/khách mời không thấy (ngân
  sách, sổ mừng) phải có dấu hiệu thị giác rõ ràng cho chủ sở hữu, để cặp
  đôi yên tâm chia sẻ link thiệp và mời người nhà cùng quản lý.

## Nguyên tắc tương tác

- **Mobile-first cho cặp đôi và khách mời** (đa số mở từ điện thoại qua
  Zalo), desktop-first cho vận hành nhà hàng/studio nhưng vẫn dùng được trên
  điện thoại hiện trường. Web là PWA: cài được, dùng được phần cốt lõi khi
  mạng yếu (check-in khách, danh sách bàn, liên hệ khẩn cấp).
- **Không bắt đăng ký sớm.** Cho tạo kế hoạch nháp và xem nhà cung cấp không
  cần tài khoản; chỉ yêu cầu tài khoản khi gửi RFQ, giữ lịch, đặt cọc.
  Khách mời không bao giờ phải tạo tài khoản để RSVP.
- **Mọi hành động tiền/lịch đều có xác nhận hai bước và biên nhận.** Giữ
  lịch, đặt cọc, huỷ, đổi ngày, xác nhận phát sinh tại tiệc: màn hình tóm
  tắt hệ quả (số tiền, bậc hoàn, hạn) trước khi thực hiện, và kết quả lưu
  thành chứng từ xem lại được.
- **Trạng thái rỗng và trạng thái chờ là một phần của thiết kế.** Chưa có
  báo giá, đang chờ đối soát chuyển khoản, hold sắp hết hạn, nhà cung cấp
  chưa phản hồi — mỗi trạng thái có hướng dẫn bước tiếp theo, không để màn
  hình trống.
- **Chống thao tác nhầm ở việc không đảo ngược được.** Huỷ booking, xoá
  khách, thu hồi link thiệp, khấu trừ ký quỹ: xác nhận rõ hệ quả, ghi audit,
  ưu tiên "huỷ/ẩn" hơn xoá cứng.

## Accessibility và hiệu năng cảm nhận

- Tương phản đạt WCAG AA cho chữ và trạng thái; không truyền đạt thông tin
  chỉ bằng màu (luôn kèm nhãn/icon).
- Vùng chạm tối thiểu cho thao tác trên điện thoại; biểu mẫu dài chia bước
  (tạo RFQ, nhập khách, cấu hình gói dịch vụ) có lưu nháp.
- Trang công khai và thiệp render phía máy chủ (SSR), ảnh có biến thể kích
  thước và tải lười; mục tiêu mở thiệp nhanh trên mạng di động phổ thông —
  ngân sách hiệu năng cụ thể ở
  [nonfunctional-requirements.md](docs/05-quality-process/nonfunctional-requirements.md).

## Việc chưa chốt

- **Quyết định mở — cần chủ dự án chốt:** bộ nhận diện thương hiệu (logo,
  màu chủ đạo, font chữ hiển thị cho thiệp) và thư viện mẫu thiệp/website
  cưới ban đầu. Đề xuất mặc định: bắt đầu bằng một bộ token trung tính,
  ấm, ít trang trí cho bề mặt vận hành/kế hoạch và để mẫu thiệp mang cá tính
  riêng; chốt nhận diện trước khi code GĐ1 để tránh làm lại trang công khai.
