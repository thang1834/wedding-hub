# Nguyên Tắc Thiết Kế Toàn Hệ Thống — Wedding Hub

> Phiên bản tài liệu: 1.0.0 · Trạng thái: thiết kế đích, chưa triển khai.
> Phạm vi: nguyên tắc xuyên suốt sản phẩm, giao diện, backend, dữ liệu, bảo mật
> và vận hành. Tính năng cụ thể xem
> [catalog tính năng](../01-product/feature-catalog.md); yêu cầu nghiệp vụ xem
> [requirements](../01-product/requirements.md) và [BRD](../01-product/brd.md);
> thuật ngữ xem [glossary](../01-product/glossary.md).

## 1. Wedding Hub là gì, và không là gì

Wedding Hub là nền tảng cưới hỏi toàn diện cho thị trường Việt Nam, đa tenant,
gồm bốn phía dùng chung một lõi giao dịch:

1. **Cặp đôi và gia đình** lập kế hoạch nhiều lễ (dạm ngõ, ăn hỏi, lễ gia
   tiên/vu quy, rước dâu, tiệc nhà gái, tiệc nhà trai, báo hỷ, lại mặt),
   quản lý khách mời/RSVP, ngân sách hai nhà, checklist, sơ đồ bàn, thiệp
   online (tính năng 15–34).
2. **Marketplace nhà cung cấp**: studio, váy, makeup, nhà hàng/sảnh, planner,
   decor, MC/ban nhạc, xe, tráp, quay phim, freelancer (35–52).
3. **Lõi đặt dịch vụ và thương mại**: lịch khả dụng theo tài nguyên, giữ lịch
   tạm (hold), chống trùng lịch, báo giá có phiên bản, hợp đồng điện tử, lịch
   thanh toán, VietQR đối soát, hoàn tiền/đổi ngày, hóa đơn, hoa hồng và chi
   trả (53–72).
4. **SaaS vận hành cho nhà cung cấp** (CRM, nhân sự/ca/lương đầu vào, tồn kho
   váy/thiết bị, quy trình studio, quy trình nhà hàng/BEO) và **quản trị nền
   tảng** (73–94, 95–112).

Wedding Hub **không** là trang giới thiệu kèm form liên hệ. Nếu hệ thống không
giữ được lịch tài nguyên khan hiếm (ngày đẹp, sảnh, chiếc váy cụ thể, nghệ sĩ
đích danh, xe cụ thể), không đối soát được tiền và không lưu được phiên bản
báo giá/hợp đồng, nó không giải quyết bài toán thật của ngành cưới.

Nguyên tắc clean-room: chỉ học pattern nghiệp vụ từ nghiên cứu thị trường và
repository tham khảo (xem
[research-references](../01-product/research-references.md),
[competitor-analysis](../01-product/competitor-analysis.md)); không sao chép
mã nguồn, văn bản, giao diện hay dữ liệu của bất kỳ sản phẩm nào.

## 2. Nguyên tắc sản phẩm

### 2.1. Một đám cưới là nhiều sự kiện, nhiều đơn dịch vụ liên kết

Không mô hình hóa đám cưới thành một "booking" duy nhất. `WeddingProject` chứa
nhiều `WeddingEvent`; mỗi lễ có ngày/giờ âm–dương, địa điểm, khách mời,
timeline và ngân sách riêng; mỗi hạng mục dịch vụ là một booking riêng nối vào
lễ tương ứng (15, 33). Đổi ngày cưới là một yêu cầu thay đổi lan truyền phải
kiểm tra lại từng booking, không phải sửa một trường ngày.

### 2.2. Tài nguyên khan hiếm là trung tâm

Mọi thứ bán được đều quy về tài nguyên có lịch: người (photographer, makeup,
MC, tài xế, đội bê tráp), sảnh/ca tiệc, phòng studio/phòng thử, từng chiếc
váy/áo dài/vest theo serial, xe theo biển số, thiết bị/decor/vỏ tráp. Lịch
phải tính buffer chuẩn bị, di chuyển, vệ sinh/giặt ủi, bảo trì và tháo dỡ —
chỉ so giờ bắt đầu–kết thúc là chưa đủ (53–55). Chi tiết mô hình đặt chỗ ở
[data-model](../03-backend-data/data-model.md) và
[platform-rules](../03-backend-data/platform-rules.md).

### 2.3. Tiền phải gọi đúng tên

Bốn khái niệm không bao giờ trộn lẫn (63):

| Khái niệm | Ý nghĩa | Hệ quả |
|---|---|---|
| Tiền đặt cọc | Bảo đảm giao kết/thực hiện hợp đồng | Chính sách mất/hoàn cọc khi hủy; thời điểm hóa đơn khác |
| Thanh toán trước | Trả trước một phần giá dịch vụ | Là doanh thu thu trước, lập hóa đơn khi thu theo quy định |
| Ký quỹ tài sản | Bảo đảm váy/vỏ tráp/thiết bị | Hoàn theo kết quả kiểm tra bàn giao, khấu trừ có bằng chứng |
| Giữ lịch tạm (hold) | Khóa tài nguyên có thời hạn, chưa chắc có tiền | Hết hạn tự giải phóng, không giữ miệng vô thời hạn |

Mọi khoản thu có mã đối soát riêng; **không bao giờ xác nhận đã thu tiền chỉ
dựa trên ảnh chụp màn hình chuyển khoản** (61, 62).

### 2.4. Mọi thỏa thuận có phiên bản và bằng chứng

Báo giá đã duyệt, hợp đồng đã ký, số bàn đã chốt, bản retouch/album đã duyệt
đều bất biến; thay đổi tạo phiên bản/phụ lục mới kèm lịch sử ai duyệt lúc nào
(58, 59, 84, 85). "Đã chốt miệng qua Zalo" không phải trạng thái hệ thống.

### 2.5. Hai gia đình, nhiều mức riêng tư

Ngân sách, sổ tiền mừng, ghi chú gia đình, dị ứng/tôn giáo của khách, địa chỉ
nhà hai bên là dữ liệu nhạy cảm. Mặc định ẩn; người nhà được mời chỉ thấy phần
được cấp quyền (16, 24). Khách mời chỉ thấy lễ mình được mời qua link riêng
(22). Phân quyền chi tiết ở
[rbac-permission-matrix](../04-security-privacy/rbac-permission-matrix.md) và
[privacy-and-compliance](../04-security-privacy/privacy-and-compliance.md).

### 2.6. Minh bạch giá và xếp hạng

Giá "từ", hạng mục gồm/không gồm, phụ phí thường gặp, VAT/phí phục vụ phải
hiển thị trước khi gửi yêu cầu báo giá (35, 36, 40). Quảng cáo nổi bật phải
gắn nhãn, tách khỏi xếp hạng chất lượng (96); gợi ý nhà cung cấp giải thích
được lý do (49). Đánh giá chỉ từ booking thật đã hoàn thành (42).

### 2.7. Thiết kế cho mùa cao điểm và ngày đẹp

Tải đỉnh theo lịch âm và cuối tuần, không đều theo tháng. Hệ thống phải có
hold có thời hạn, danh sách chờ, cảnh báo quá tải nhân sự/hậu kỳ, giới hạn
công suất và quy tắc không overbook (54, 69, 77). Ngày âm hiển thị kèm ngày
dương ở mọi nơi liên quan đến lễ; thông tin "xem ngày" chỉ là tham khảo,
không khẳng định thay gia đình (31).

## 3. Nguyên tắc giao diện

- **Ba bề mặt, một hệ thiết kế**: trang công khai SEO (SSR), dashboard cặp
  đôi/nhà cung cấp/quản trị (ứng dụng web responsive/PWA), trang khách mời
  mobile-first không cần tài khoản (12, 21, 22). Ứng dụng di động (101) dùng
  chung API và ngôn ngữ thiết kế, không fork nghiệp vụ.
- **Việc sắp đến hạn lên trước**: màn hình tổng quan của cặp đôi (34) và lịch
  vận hành của nhà cung cấp (74) trả lời ngay "còn thiếu gì, hạn nào sắp tới",
  không bắt người dùng tự lục danh sách.
- **Trạng thái luôn nhìn thấy được**: hold còn bao lâu, khoản nào đã cọc/còn
  nợ, số bàn dự kiến/bảo đảm/dự phòng/thực tế, ảnh đã chọn/đã duyệt — dùng
  badge màu nhất quán, kèm chữ, không chỉ dựa vào màu.
- **Không để người dùng đoán hậu quả**: hủy/đổi ngày hiển thị trước số tiền
  hoàn, phí và chênh lệch theo chính sách (64, 65); xác nhận phát sinh tại
  tiệc ghi nhận tại chỗ (70, 86).
- Quy tắc chi tiết: [frontend-requirements](frontend-requirements.md),
  [ui-design-rules](ui-design-rules.md),
  [validation-rules](validation-rules.md).

## 4. Nguyên tắc kiến trúc và backend

- **Modular monolith thực dụng**: một backend Rust (Axum + Tokio + sqlx) +
  PostgreSQL, chia module theo miền nghiệp vụ với ranh giới rõ, triển khai một
  khối; chỉ tách dịch vụ khi có bằng chứng tải/đội ngũ, ghi ADR tại
  [adr/README](../adr/README.md). Xem
  [architecture](../03-backend-data/architecture.md) và
  [module-detail](../03-backend-data/module-detail.md).
- **Đa tenant từ ngày đầu**: dữ liệu nhà cung cấp cách ly theo
  `organization_id`; dự án cưới của cặp đôi là phạm vi riêng, không phải
  tenant nhà cung cấp (2, 7). Mọi truy vấn nghiệp vụ lọc theo phạm vi ở tầng
  repository, không tin tham số từ client.
- **Nguyên tử ở điểm tranh chấp**: tạo hold/xác nhận booking, đối soát thanh
  toán, dùng coupon, ghi nhận hoa hồng phải chạy trong transaction với ràng
  buộc CSDL (exclusion constraint cho đặt chỗ tài nguyên), khóa và idempotency
  key — không dựa vào kiểm tra "đọc rồi ghi" ở tầng ứng dụng (55, 62).
- **Sự kiện và job nền**: thông báo, nhắc hạn, hết hạn hold, đối soát, xuất
  file chạy qua hàng đợi Redis + outbox; API đồng bộ chỉ làm việc cần trả lời
  ngay (3, 10, 28).
- **Redis và object storage đúng vai**: Redis cho cache ngắn hạn, hàng đợi,
  rate-limit và khóa/hold phụ trợ (nguồn sự thật vẫn là PostgreSQL); media và
  file giao khách ở object storage S3-compatible với URL ký có hạn (9, 83, 84).
- Quy tắc chi tiết: [backend-rules](../03-backend-data/backend-rules.md),
  [database-rules](../03-backend-data/database-rules.md),
  [platform-rules](../03-backend-data/platform-rules.md),
  [external-integrations](../03-backend-data/external-integrations.md).

## 5. Nguyên tắc dữ liệu

- **Tiền là số nguyên VND** (`bigint`), không số thập phân; phần trăm và tỷ lệ
  lưu dạng basis point hoặc số nguyên kèm quy tắc làm tròn ghi rõ. Giá tại
  thời điểm đặt được chụp lại (price snapshot), sửa bảng giá sau không đổi đơn
  đã ký.
- **Thời gian lưu `timestamptz` (UTC), hiển thị Asia/Saigon**; ngày lễ lưu kèm
  ngày âm đã quy đổi và cờ "ngày dự kiến/chính thức" để tránh lệch khi gia
  đình chốt lại ngày.
- **Trạng thái tách theo khía cạnh**: thương mại, lịch, thanh toán, sản xuất,
  quyết toán là các máy trạng thái riêng, không gộp một cột trạng thái khổng
  lồ (57). Xem [data-model](../03-backend-data/data-model.md).
- **Sổ cái bất biến cho tiền**: bút toán thu/hoàn/hoa hồng/clawback/chi trả là
  bản ghi chỉ thêm, sửa sai bằng bút toán đảo, không sửa/xóa dòng cũ (67, 68).
- **Audit mọi hành động nhạy cảm**: giá, lịch, thanh toán, xuất dữ liệu, phân
  quyền, xác nhận tay (11). Nhật ký không sửa được từ ứng dụng.
- **Xóa mềm có kiểm soát** cho dữ liệu nghiệp vụ; dữ liệu cá nhân có vòng đời
  lưu trữ và quy trình xóa theo yêu cầu chủ thể dữ liệu — xem
  [privacy-and-compliance](../04-security-privacy/privacy-and-compliance.md).

## 6. Bảo mật theo thiết kế

- Xác thực một tài khoản nhiều vai (4, 5); RBAC theo vai trò + phạm vi dữ liệu
  chống IDOR (6). Vai trò chuẩn: `PLATFORM_ADMIN`, `PLATFORM_SUPPORT`,
  `VENDOR_OWNER`, `VENDOR_MANAGER`, `VENDOR_STAFF`, `FREELANCER`,
  `COUPLE_OWNER`, `FAMILY_MEMBER`, `GUEST` (token), `PARTNER`.
- Link khách mời/RSVP và link gallery là token khó đoán, thu hồi được, có hạn,
  chỉ mở đúng phạm vi được mời (22, 83).
- Bí mật tích hợp (ngân hàng, Zalo OA, email/SMS, ký số, hóa đơn điện tử, AI)
  nằm ở kho bí mật của môi trường triển khai, không trong mã nguồn/tài liệu;
  webhook luôn kiểm chữ ký và chống phát lại. Xem
  [security-rules](../04-security-privacy/security-rules.md) và
  [security-testing-plan](../04-security-privacy/security-testing-plan.md).
- Chống gian lận từ thiết kế: coupon/đánh giá/lead có giới hạn lượt, chống tự
  giới thiệu, clawback khi hoàn tiền (44, 67, 97, 112).

## 7. Nguyên tắc vận hành và chất lượng

- Cấu hình môi trường fail-fast: thiếu biến bắt buộc thì không khởi động (1).
  Healthcheck, log cấu trúc, metric, cảnh báo theo SLO (13) — xem
  [deployment-and-operations](../06-operations-customers/deployment-and-operations.md)
  và [observability-and-slo](../06-operations-customers/observability-and-slo.md).
- Migration đã merge là đóng băng; thay đổi schema bằng migration mới. CI kiểm
  tra mã, kiểm thử và link tài liệu nội bộ (13).
- Mọi tính năng chỉ đóng khi có kiểm thử tương ứng trong
  [test-plan](../05-quality-process/test-plan.md) /
  [test-cases](../05-quality-process/test-cases.md) và tài liệu liên quan đã
  cập nhật; yêu cầu phi chức năng ở
  [nonfunctional-requirements](../05-quality-process/nonfunctional-requirements.md).
- Quy ước mã nguồn, đặt tên và review ở
  [conventions](../05-quality-process/conventions.md) và
  [git-and-review-rules](../05-quality-process/git-and-review-rules.md);
  cổng bắt đầu code ở
  [coding-readiness-checklist](../05-quality-process/coding-readiness-checklist.md).
- Định danh mã nguồn và comment bằng tiếng Anh chuyên nghiệp; chuỗi hiển thị
  cho người dùng và tài liệu bằng tiếng Việt. Phiên bản sản phẩm bắt đầu
  1.0.0.

## 8. Quyết định mở

Các mặc định dưới đây là đề xuất thiết kế, **Quyết định mở — cần chủ dự án
chốt** trước khi code phần liên quan (chi tiết ở
[platform-rules](../03-backend-data/platform-rules.md) và
[booking-cancellation-refund-policy](../01-product/booking-cancellation-refund-policy.md),
[pricing-and-packages](../01-product/pricing-and-packages.md)):

| Chủ đề | Đề xuất mặc định |
|---|---|
| Thời hạn hold chưa cọc | 48 giờ, gia hạn tối đa 1 lần 24 giờ nếu không có danh sách chờ |
| Tỷ lệ cọc giữ lịch | 30% giá trị hợp đồng, cấu hình được theo nhà cung cấp/dịch vụ |
| Hoa hồng nền tảng | 8% trên giá trị dịch vụ đã thu đủ, cấu hình theo danh mục |
| Cửa sổ hủy/hoàn | Hoàn 100% cọc trước 90 ngày, 50% từ 30–90 ngày, 0% dưới 30 ngày (trừ chi phí đã phát sinh tách riêng) |
| Ngưỡng chi trả payout | Tối thiểu 500.000 VND, kỳ đối soát tuần |

Luồng người dùng đầy đủ: [user-flows](../01-product/user-flows.md); câu chuyện
người dùng: [user-stories-use-cases](../01-product/user-stories-use-cases.md);
nghiệm thu MVP: [mvp-acceptance-criteria](../01-product/mvp-acceptance-criteria.md).
