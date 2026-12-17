# ADR-0002: Mô Hình Đa Tenant Theo organization_id

- Trạng thái: Accepted
- Ngày: 2026-12-17

## Bối cảnh (Context)

Nhà cung cấp là tổ chức (studio, ảnh viện, nhà hàng, planner) có nhiều chi
nhánh/thương hiệu và nhiều thành viên; một người có thể thuộc nhiều tổ chức.
Cặp đôi và gia đình quản lý một hồ sơ cưới (wedding project) nhiều lễ, không
phải "tenant doanh nghiệp". Booking nối hai phía: hồ sơ cưới của cặp đôi với
tài nguyên của tổ chức nhà cung cấp. Cách ly dữ liệu giữa các nhà cung cấp là
yêu cầu sống còn; rò dữ liệu khách/giá/lịch của studio này sang studio khác là
sự cố nghiêm trọng. Freelancer là cá nhân nhận việc, có thể đứng độc lập hoặc
thuộc ekip của tổ chức.

## Quyết định (Decision)

- Cách ly theo hàng (row-level): mọi bảng nghiệp vụ phía nhà cung cấp mang
  `organization_id`; mọi truy vấn bắt buộc lọc theo tenant lấy từ phiên đăng
  nhập + tổ chức đang chọn, không tin `organization_id` client gửi lên.
- Hồ sơ cưới (`wedding_project`) là thực thể riêng, thuộc về cặp đôi
  (COUPLE_OWNER) và thành viên gia đình được mời; **không** nằm trong tenant
  nhà cung cấp. Booking/lead/báo giá là bản ghi nối hồ sơ cưới với tổ chức nhà
  cung cấp, mỗi phía chỉ thấy phần dữ liệu của mình theo RBAC (ADR-0007).
- Chi nhánh (`branch`) thuộc tổ chức; tài nguyên/nhân sự/tồn kho gắn chi nhánh
  nhưng quyền quản trị theo tổ chức. Chuyển tài nguyên giữa chi nhánh là nghiệp
  vụ có lịch và người chịu trách nhiệm (tính năng 93).
- Freelancer có hồ sơ cá nhân riêng; khi nhận việc cho tổ chức thì qua quan hệ
  phân công (assignment), không mặc định thành thành viên tổ chức.
- Dữ liệu dùng chung toàn nền tảng (taxonomy dịch vụ, địa bàn, mẫu checklist)
  không mang `organization_id`, chỉ PLATFORM_ADMIN sửa.
- Kiểm tra cách ly bằng test tự động: người dùng tenant A không đọc/sửa được dữ
  liệu tenant B qua mọi endpoint (chống IDOR), kể cả khi đoán đúng id.

## Hệ quả (Consequences)

- Một database PostgreSQL dùng chung: vận hành, migration, báo cáo toàn nền
  tảng đơn giản; đổi lại mọi truy vấn phải kỷ luật lọc tenant — dùng lớp truy
  cập dữ liệu bắt buộc nhận ngữ cảnh tenant, cấm truy vấn "trần" trong code
  nghiệp vụ.
- Hồ sơ cưới tách tenant giúp cặp đôi làm việc với nhiều nhà cung cấp mà không
  nhân bản dữ liệu khách/ngân sách; đổi lại quyền truy cập booking phải kiểm
  tra cả hai phía (cặp đôi sở hữu hồ sơ, tổ chức sở hữu tài nguyên).
- Nâng cấp lên schema-per-tenant hoặc database-per-tenant cho khách lớn là
  quyết định mở — cần chủ dự án chốt khi có khách chuỗi yêu cầu; mô hình
  `organization_id` hiện tại giữ đường nâng cấp đó mở.

## Phương án đã cân nhắc (Alternatives)

- Database/schema riêng mỗi nhà cung cấp: cách ly mạnh nhưng migration/báo cáo/
  vận hành nặng, không hợp giai đoạn đầu nhiều nhà cung cấp nhỏ.
- Coi cặp đôi cũng là một tenant tổ chức: đơn giản hóa một mô hình nhưng làm sai
  bản chất (hồ sơ cưới có vòng đời sự kiện, quyền gia đình theo phần, không có
  chi nhánh/nhân viên) và gây nhầm lẫn phân quyền.
- Chỉ lọc tenant ở tầng ứng dụng mà không có `organization_id` trên mọi bảng:
  dễ sót khi join; bị loại.
