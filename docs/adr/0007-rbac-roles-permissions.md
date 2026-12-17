# ADR-0007: RBAC Theo Vai Trò Và Phạm Vi Dữ Liệu

- Trạng thái: Accepted
- Ngày: 2026-12-17

## Bối cảnh (Context)

Một tài khoản người dùng có thể đồng thời là cặp đôi, nhân viên studio,
freelancer và đối tác giới thiệu. Dữ liệu nhạy cảm gồm danh sách khách/SĐT, sổ
tiền mừng, ngân sách hai nhà, giá vốn/hoa hồng sale, hợp đồng, ảnh cưới, thông
tin ngân hàng. Người nhà được mời xem khách/việc nhưng không mặc định thấy ngân
sách/sổ mừng. Khách mời chỉ thấy lễ mình được mời qua link riêng, không có tài
khoản. Kiểm tra quyền chỉ theo vai trò là chưa đủ: nhân viên studio A không được
chạm dữ liệu studio B, sale không mặc định thấy mọi khách của chi nhánh khác.

## Quyết định (Decision)

- Vai trò chuẩn: `PLATFORM_ADMIN`, `PLATFORM_SUPPORT`, `VENDOR_OWNER`,
  `VENDOR_MANAGER`, `VENDOR_STAFF`, `FREELANCER`, `COUPLE_OWNER`,
  `FAMILY_MEMBER`, `GUEST`, `PARTNER`. Vai trò gắn theo ngữ cảnh (tổ chức, hồ
  sơ cưới, chương trình đối tác), không phải thuộc tính toàn cục duy nhất của
  tài khoản; một người giữ nhiều vai ở nhiều ngữ cảnh.
- Quyền dạng `resource:action` (ví dụ `booking:confirm`, `ledger:read`,
  `guest_list:export`) ánh xạ từ vai trò; kiểm tra ở backend cho mọi endpoint,
  frontend chỉ ẩn/hiện giao diện. Mọi kiểm tra quyền kèm kiểm tra phạm vi dữ
  liệu: tổ chức (ADR-0002), chi nhánh, hồ sơ cưới, quan hệ phân công, phía gia
  đình. Chống IDOR bằng test tự động xuyên tenant/xuyên hồ sơ.
- Quyền riêng theo phần trong hồ sơ cưới: khách mời, checklist, ngân sách, sổ
  mừng, giấy tờ là các phạm vi tách nhau khi mời bạn đời/gia đình (tính năng 16,
  24). Mặc định tối thiểu quyền: mời xem không kèm tiền.
- `GUEST` không phải tài khoản: truy cập qua token link riêng từng khách/hộ có
  hạn, thu hồi được, chỉ thấy lễ được mời và chức năng RSVP/album được bật.
- `PLATFORM_SUPPORT` xem dữ liệu khách chỉ qua quy trình hỗ trợ có lý do, giới
  hạn thời gian và audit; không có quyền tiền (hoàn/payout) mặc định.
  Hành động quản trị, giá, lịch, thanh toán, xuất dữ liệu đều ghi audit log bất
  biến (tính năng 11).
- Thu hồi quyền khi nhân viên nghỉ: vô hiệu phiên, gỡ khỏi tổ chức, bàn giao hồ
  sơ đang phụ trách (tính năng 90); refresh token xoay vòng và thu hồi theo
  thiết bị (tính năng 5).

## Hệ quả (Consequences)

- Ma trận quyền lớn; cần tài liệu ma trận RBAC và test cho từng vai trò/phạm vi,
  tránh cấp quyền "cho tiện" ở frontend.
- Trải nghiệm chuyển ngữ cảnh (đang là cặp đôi hay đang là studio) phải rõ ràng
  để người dùng không thao tác nhầm vai.
- Quyền tùy biến sâu cho từng nhà cung cấp (custom role) là quyết định mở — cần
  chủ dự án chốt; giai đoạn đầu dùng vai trò chuẩn + phạm vi chi nhánh.

## Phương án đã cân nhắc (Alternatives)

- Chỉ phân quyền theo vai trò toàn cục (admin/vendor/couple): đơn giản nhưng sai
  với người nhiều vai và rò dữ liệu giữa các tổ chức/hồ sơ.
- ACL chi tiết từng bản ghi cho mọi đối tượng: linh hoạt nhưng phức tạp, khó
  kiểm chứng; chỉ dùng cho chia sẻ đặc biệt (shortlist chỉ xem, gallery).
- Tin quyền từ frontend/ẩn nút: không phải bảo mật; bị loại.
