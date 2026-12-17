# Yêu Cầu Frontend — Wedding Hub

> Phiên bản 1.0.0 · Thiết kế đích. Nền tảng: Nuxt 4 + Nuxt UI v4, web
> responsive/PWA, trang công khai render phía máy chủ (SSR) cho SEO (tính năng
> 12). Nguyên tắc chung: [design-principles](design-principles.md); quy tắc
> giao diện: [ui-design-rules](ui-design-rules.md); kiểm tra dữ liệu:
> [validation-rules](validation-rules.md); tính năng đánh số theo
> [feature-catalog](../01-product/feature-catalog.md); luồng:
> [user-flows](../01-product/user-flows.md).

## 1. Bề mặt và cách phân loại trang

| Bề mặt | Đối tượng | Render | Ghi chú |
|---|---|---|---|
| Trang công khai SEO | Khách chưa đăng nhập, công cụ tìm kiếm | SSR, cache CDN | Danh mục × địa bàn, hồ sơ nhà cung cấp, gói dịch vụ, cẩm nang (35, 36, 38, 52) |
| Website cưới/thiệp online | Khách mời có link, gia đình | SSR + tương tác nhẹ | Mobile-first, không cần tài khoản (21, 22, 107) |
| Dashboard cặp đôi | `COUPLE_OWNER`, `FAMILY_MEMBER` | SPA trong shell đã đăng nhập | Kế hoạch nhiều lễ, khách, ngân sách, booking (15–34) |
| Dashboard nhà cung cấp | `VENDOR_OWNER/MANAGER/STAFF`, `FREELANCER` | SPA, tối ưu desktop + tablet hiện trường | CRM, lịch, tồn kho, studio, nhà hàng (73–94) |
| Quản trị nền tảng | `PLATFORM_ADMIN`, `PLATFORM_SUPPORT` | SPA | Kiểm duyệt, tranh chấp, đối soát, rủi ro (43, 51, 71, 112) |
| Cổng đối tác | `PARTNER` | SPA gọn | Link/mã giới thiệu, hoa hồng, chi trả (97) |

Quy tắc phân loại:

- Trang công khai không chứa dữ liệu cá nhân, không yêu cầu đăng nhập để xem
  giá "từ"/portfolio; hành động gửi RFQ/giữ lịch mới yêu cầu tài khoản (39).
- Mọi trang dashboard kiểm quyền ở cả giao diện (ẩn menu/nút) và API (nguồn
  sự thật); ẩn nút không thay thế kiểm quyền phía máy chủ. Ma trận quyền:
  [rbac-permission-matrix](../04-security-privacy/rbac-permission-matrix.md).
- Một tài khoản có thể mang nhiều vai (cặp đôi đồng thời là freelancer…);
  giao diện có bộ chuyển ngữ cảnh (dự án cưới / tổ chức nhà cung cấp / quản
  trị) và luôn hiển thị ngữ cảnh đang thao tác để tránh sửa nhầm tenant (4, 7).
- Song ngữ Việt/Anh ưu tiên thiệp/website cưới và trang khách mời trước,
  dashboard sau (107).

## 2. Màn hình công khai và marketplace

| Màn hình | Nội dung chính | Tính năng |
|---|---|---|
| Trang chủ | Tìm theo danh mục/địa bàn/ngày cưới, danh mục nổi bật, cẩm nang | 37, 38, 52 |
| Trang danh mục × địa bàn | Danh sách nhà cung cấp, bộ lọc, nội dung hướng dẫn, breadcrumb SEO | 38 |
| Tìm kiếm và lọc | Lọc địa bàn, ngày còn lịch, ngân sách, phong cách, đánh giá; sắp xếp minh bạch, quảng cáo gắn nhãn | 37, 45, 49, 96 |
| Hồ sơ nhà cung cấp (storefront) | Giới thiệu, portfolio, khu vực phục vụ, giá từ, điều khoản hủy tóm tắt, huy hiệu xác minh, đánh giá | 35, 42, 43 |
| Gói dịch vụ | Hạng mục gồm/không gồm, phụ phí thường gặp, điều kiện theo ngày/mùa | 36 |
| Hồ sơ freelancer | Portfolio cá nhân, lịch khả dụng, đánh giá riêng | 48 |
| So sánh nhà cung cấp/báo giá | Bảng so sánh cùng cấu trúc hạng mục, tổng chi phí gồm VAT/phí | 40, 47 |
| Cẩm nang cưới | Bài viết theo nghi lễ/vùng miền, gắn checklist/danh mục | 52 |
| Trang giá thuê bao nhà cung cấp | Gói SaaS, giới hạn theo gói, đăng ký mở gian hàng | 95 |

Yêu cầu SEO/hiệu năng: URL thân thiện tiếng Việt không dấu, thẻ meta/Open
Graph theo nhà cung cấp/danh mục, dữ liệu cấu trúc (LocalBusiness, FAQ khi
phù hợp), ảnh có biến thể kích thước và lazy-load (9), điểm Core Web Vitals
đạt ngưỡng trong
[nonfunctional-requirements](../05-quality-process/nonfunctional-requirements.md).
Trang storefront tùy biến tên miền riêng vẫn nối cùng booking/lịch (108).

## 3. Màn hình cặp đôi và gia đình

| Màn hình | Nội dung chính | Vai | Tính năng |
|---|---|---|---|
| Tổng quan tiến độ | Đếm ngược, việc sắp hạn, ngân sách tóm tắt, khách/RSVP, hạng mục chưa đặt | COUPLE_OWNER, FAMILY_MEMBER (theo quyền) | 31, 34 |
| Hồ sơ cưới nhiều lễ | Danh sách lễ, ngày âm/dương, địa điểm, trạng thái chốt ngày | COUPLE_OWNER | 15 |
| Chi tiết một lễ | Timeline, khách được mời, nhà cung cấp gắn lễ, ghi chú hai nhà | COUPLE_OWNER, FAMILY_MEMBER | 15, 25, 33 |
| Checklist | Việc theo mẫu vùng/miền/tôn giáo/quy mô, người phụ trách, hạn tự dời khi đổi ngày | COUPLE_OWNER, FAMILY_MEMBER | 17, 28 |
| Ngân sách hai nhà | Dự toán/báo giá/đã ký/đã trả/còn nợ theo bên chi trả, cảnh báo vượt | COUPLE_OWNER (gia đình chỉ khi được cấp) | 18 |
| Danh sách khách theo hộ | Hộ, phía mời, quan hệ, ưu tiên, lễ được mời, đi kèm/trẻ em/ăn chay/dị ứng | COUPLE_OWNER, FAMILY_MEMBER được cấp | 19 |
| Nhập khách | Tải Excel/CSV, dán danh sách, ánh xạ cột, xem trước, báo trùng | COUPLE_OWNER | 20 |
| Thiệp/website cưới (trình sửa) | Mẫu giao diện, album, lịch trình, bản đồ, lời chúc, QR mừng cưới tùy chọn | COUPLE_OWNER | 21 |
| Gửi thiệp và theo dõi RSVP | Link riêng từng hộ, trạng thái đã xem/đã trả lời theo từng lễ | COUPLE_OWNER | 22 |
| Sơ đồ bàn tiệc | Kéo thả bàn/khách, sức chứa, kịch bản dự kiến/bảo đảm/dự phòng, xuất gửi nhà hàng | COUPLE_OWNER | 23, 32 |
| Sổ tiền mừng/quà | Ghi phong bì/vàng/quà theo phía, ẩn mặc định | COUPLE_OWNER | 24 |
| Kịch bản ngày cưới | Run-of-show theo phút, cue đầu mối, phương án dự phòng | COUPLE_OWNER, FAMILY_MEMBER được cấp | 25 |
| Giấy tờ và kho tài liệu | Checklist đăng ký kết hôn, hợp đồng/báo giá/hóa đơn đã ký | COUPLE_OWNER | 26 |
| Moodboard | Ảnh tham khảo, tone màu, ghi chú quyết định hai gia đình | COUPLE_OWNER, FAMILY_MEMBER | 27 |
| Yêu cầu báo giá của tôi | RFQ đã gửi, trạng thái phản hồi, so sánh báo giá, nhắn tin | COUPLE_OWNER | 39–41 |
| Booking của tôi | Hold còn hạn, hợp đồng, lịch thanh toán, VietQR từng khoản, đổi/hủy, phát sinh, đánh giá | COUPLE_OWNER | 54–72, 42 |
| Yêu thích/shortlist | Nhà cung cấp đã lưu, ghi chú, chia sẻ chỉ xem cho gia đình | COUPLE_OWNER, FAMILY_MEMBER | 47 |
| Check-in khách ngày cưới | Quét QR, danh sách đón khách, dùng khi mạng yếu | COUPLE_OWNER, FAMILY_MEMBER được cấp | 29 |
| Album khách mời | Duyệt ảnh khách tải, sổ lưu bút | COUPLE_OWNER | 30 |
| Thành viên và quyền | Mời bạn đời/gia đình, cấp quyền theo phần | COUPLE_OWNER | 16 |
| Xuất dữ liệu | PDF/Excel kế hoạch, khách, sơ đồ bàn | COUPLE_OWNER | 32 |

## 4. Màn hình khách mời (token, không tài khoản)

| Màn hình | Nội dung chính | Tính năng |
|---|---|---|
| Thiệp online riêng | Tên khách/hộ, lễ được mời, đếm ngược, lịch trình, bản đồ/chỉ đường, album | 21, 22 |
| RSVP theo từng lễ | Xác nhận đi/không, số người đi kèm, trẻ em, ăn chay/dị ứng, lời chúc | 22 |
| QR mừng cưới (nếu cặp đôi bật) | QR và thông tin nhận mừng, không lộ sổ mừng | 21, 24 |
| QR check-in của khách | Mã trên thiệp để quét tại cửa | 29 |
| Tải ảnh album khách | Tải ảnh không cần tài khoản, chờ cặp đôi duyệt | 30 |
| Sổ lưu bút | Gửi lời chúc, kiểm duyệt trước khi hiện | 30 |

Yêu cầu: mobile-first, tải nhanh trên mạng yếu, nút gọi/chỉ đường một chạm,
không lộ danh sách khách khác/số tiền mừng, link thu hồi được và hết hạn sau
sự kiện theo chính sách riêng tư
([privacy-and-compliance](../04-security-privacy/privacy-and-compliance.md)).
Khách chỉ thấy đúng lễ mình được mời — hộ được mời tiệc nhà gái không thấy
thông tin tiệc nhà trai nếu không được mời.

## 5. Màn hình nhà cung cấp

### 5.1. Chủ và quản lý (`VENDOR_OWNER`, `VENDOR_MANAGER`)

| Màn hình | Nội dung chính | Tính năng |
|---|---|---|
| Tổng quan vận hành | Lịch hôm nay/tuần, lead mới, khoản sắp thu, việc quá hạn, cảnh báo quá tải | 50, 74, 91 |
| CRM lead | Pipeline theo trạng thái, nguồn, ngày cưới, ngân sách, phân công sale, lý do mất | 73 |
| Báo giá | Soạn từ mẫu/gói, phiên bản, hạn báo giá, gửi/duyệt, phụ lục | 40, 58, 92 |
| Booking và hợp đồng | Máy trạng thái, tài nguyên đã giữ, hợp đồng điện tử, lịch thanh toán, đổi/hủy | 56–65, 72 |
| Lịch khả dụng tài nguyên | Lịch người/sảnh/phòng/váy/xe/thiết bị, ca làm, nghỉ, blackout, hold | 53–55, 69 |
| Đối soát thu tiền | Khoản phải thu, VietQR, giao dịch chưa khớp, xác nhận tay có lý do | 60–63 |
| Gian hàng công khai | Hồ sơ, portfolio, gói/bảng giá, khu vực phục vụ, coupon/ưu đãi lịch trống | 35, 36, 44, 45 |
| Nhân sự và phân công | Hồ sơ, kỹ năng, khu vực, giới hạn ca, mời/xác nhận/thay thế ekip | 75, 76 |
| Ca làm/chấm công/lương đầu vào | Ca, nghỉ phép, chấm công, khoán/hoa hồng, kỳ lương, phiếu lương | 77, 78 |
| Tồn kho váy/trang phục | Từng chiếc theo serial, size/màu/tình trạng/vị trí, lịch thuê–giặt–sửa | 79, 80 |
| Fitting và bàn giao váy | Lịch fitting, số đo, sửa size, giao/trả, ảnh tình trạng, ký quỹ | 80 |
| Tồn kho thiết bị/decor/vỏ tráp | Tài sản cho thuê, bảo trì, giao–nhận–thu hồi, ký quỹ | 81, 89 |
| Studio: buổi chụp | Lịch chụp, shot list, ingest/sao lưu, hạn chọn ảnh | 82 |
| Studio: gallery/proofing | Chọn ảnh, bình luận từng ảnh, duyệt retouch, link khách có hạn | 83 |
| Studio: hậu kỳ và giao hàng | Retouch nhiều vòng, album, in ấn, giao file có hạn, lưu trữ | 84 |
| Nhà hàng: sảnh/ca tiệc | Sảnh, ca, thực đơn, thử món, số bàn dự kiến/bảo đảm/dự phòng/thực tế | 85 |
| Nhà hàng: BEO | Phiếu vận hành tiệc, sơ đồ sảnh, phát sinh tại tiệc | 86, 70 |
| Makeup theo khuôn mặt | Từng người, thử tone, dị ứng, lịch di chuyển ekip, dặm lại | 87 |
| Xe cưới | Lộ trình, tài xế, biển số, km/giờ phát sinh | 88 |
| Tráp/lễ vật | Cấu hình bộ tráp, giao nhận, thu hồi vỏ, đội bê tráp | 89 |
| Công việc nội bộ | Việc gắn booking, nhắc hạn, bàn giao khi nhân viên nghỉ | 90 |
| Báo cáo | Doanh thu, công nợ, sử dụng tài nguyên, hiệu quả sale/lead | 50, 91 |
| Mẫu tài liệu | Mẫu báo giá/hợp đồng/kịch bản/checklist có phiên bản | 92 |
| Chi nhánh/thương hiệu | Nhiều chi nhánh, chuyển tài nguyên giữa chi nhánh | 7, 93 |
| Nhập dữ liệu Excel | Khách, dịch vụ, nhân sự, tồn kho; xem trước lỗi | 94 |
| Gói thuê bao và hóa đơn nền tảng | Gói SaaS, giới hạn, lịch sử thanh toán phí | 95 |
| Nhắn tin với khách | Hội thoại gắn lead/booking | 41 |

### 5.2. Nhân viên và freelancer (`VENDOR_STAFF`, `FREELANCER`)

| Màn hình | Nội dung chính | Tính năng |
|---|---|---|
| Lịch của tôi | Ca/booking được giao, địa điểm, giờ có mặt, buffer di chuyển | 53, 74, 76 |
| Chi tiết nhiệm vụ | Khách liên hệ cần thiết, shot list/cue/kịch bản, checklist hiện trường | 25, 82, 86, 87 |
| Xác nhận/từ chối phân công | Mời–xác nhận–từ chối kèm lý do, đề xuất thay thế | 76 |
| Chấm công/check-in | Check-in hiện trường, OT, phụ cấp đi tỉnh | 77 |
| Thu nhập của tôi | Khoán/hoa hồng của chính mình, kỳ lương, phiếu lương | 78 |
| Hồ sơ freelancer công khai | Portfolio, lịch khả dụng tự quản, đánh giá | 48 |
| Việc nội bộ được giao | Việc, hạn, bàn giao | 90 |

Nhân viên/freelancer chỉ thấy dữ liệu cần cho ca được giao; không thấy giá
vốn, lương người khác, sổ mừng hay toàn bộ danh sách khách (xem
[rbac-permission-matrix](../04-security-privacy/rbac-permission-matrix.md)).

## 6. Màn hình quản trị nền tảng và đối tác

| Màn hình | Vai | Nội dung chính | Tính năng |
|---|---|---|---|
| Tổng quan nền tảng | PLATFORM_ADMIN | GMV, booking, nhà cung cấp, rủi ro, SLO tóm tắt | 112 |
| Xác minh nhà cung cấp | PLATFORM_ADMIN/SUPPORT | Pháp nhân, địa chỉ, portfolio, huy hiệu tin cậy, thu hồi | 43 |
| Kiểm duyệt nội dung | PLATFORM_ADMIN/SUPPORT | Hàng đợi ảnh/đánh giá/báo cáo vi phạm, ẩn nội dung, lịch sử | 51 |
| Taxonomy và địa bàn | PLATFORM_ADMIN | Danh mục dịch vụ, tỉnh/thành, quận/huyện | 8 |
| Tranh chấp/khiếu nại | PLATFORM_ADMIN/SUPPORT | Hồ sơ bằng chứng, hạn xử lý, phân xử, bồi thường | 71 |
| Đối soát hoa hồng/chi trả | PLATFORM_ADMIN | Kỳ đối soát, clawback, payout nhà cung cấp/đối tác | 67, 68 |
| Coupon/chiến dịch nền tảng | PLATFORM_ADMIN | Chiến dịch đồng tài trợ, giới hạn, gian lận | 44, 98 |
| Gói thuê bao và quảng cáo | PLATFORM_ADMIN | Gói SaaS, vị trí nổi bật gắn nhãn | 95, 96 |
| Chống gian lận/rủi ro | PLATFORM_ADMIN | Tín hiệu coupon/đánh giá/lead, khóa tài khoản | 112 |
| Audit log | PLATFORM_ADMIN | Tra cứu hành động quản trị/giá/lịch/thanh toán/xuất dữ liệu | 11 |
| Hỗ trợ khách hàng | PLATFORM_SUPPORT | Tra cứu theo quyền, không sửa tiền/lịch thay người dùng nếu không có quy trình duyệt | 71 |
| Cổng đối tác | PARTNER | Link/mã/QR giới thiệu, attribution, hoa hồng, lịch chi trả | 97 |
| Phân tích thị trường | PLATFORM_ADMIN | Giá trung vị, nhu cầu theo mùa, dự báo lịch trống (ẩn danh) | 104 |

## 7. Điều hướng và bố cục

- Dashboard dùng thanh bên theo ngữ cảnh (cặp đôi/nhà cung cấp/quản trị) +
  thanh trên chứa chuyển ngữ cảnh, tìm kiếm, thông báo (10), tài khoản.
  Trên di động, điều hướng chính chuyển thành thanh dưới với tối đa 5 mục
  quan trọng nhất theo vai; mục còn lại trong menu "Thêm".
- Mọi màn hình chi tiết (booking, lead, khách hộ, chiếc váy, buổi chụp, BEO)
  có breadcrumb, tiêu đề kèm mã/trạng thái, và các tab theo khía cạnh
  (tổng quan, lịch/tài nguyên, tiền, tài liệu, lịch sử) thay vì một trang dài
  trộn mọi thứ.
- Hành động nguy hiểm (hủy booking, hoàn tiền, xóa khách, thu hồi link) luôn
  qua hộp xác nhận nêu hậu quả cụ thể; hành động tiền/lịch hiển thị số liệu
  tính trước từ máy chủ, không tự tính ở client rồi gửi lên tin cậy.
- Thông báo trong ứng dụng và email (10); Zalo OA/SMS/push bổ sung theo
  [external-integrations](../03-backend-data/external-integrations.md).
  Nhắc việc gắn hạn thật của checklist/booking (28), không nhắc chung chung.

## 8. Trạng thái, quyền và dữ liệu biên ở frontend

- Mọi danh sách có đủ trạng thái tải, rỗng (kèm hành động tạo đầu tiên), lỗi
  (kèm thử lại), và không có quyền (giải thích + đường liên hệ người cấp).
  Quy tắc trình bày ở [ui-design-rules](ui-design-rules.md).
- Hold sắp hết hạn, khoản thanh toán quá hạn, số bàn chưa chốt quá hạn,
  gallery sắp hết hạn tải phải có cảnh báo trực quan và thông báo (54, 60, 83,
  85).
- Dữ liệu tiền hiển thị VND có dấu phân cách nghìn, không phần thập phân;
  ngày hiển thị dd/MM/yyyy kèm ngày âm khi liên quan lễ; giờ theo Asia/Saigon.
  Kiểm tra nhập liệu theo [validation-rules](validation-rules.md) và luôn kiểm
  lại phía máy chủ.
- Mất mạng khi check-in khách/ekip: hàng đợi thao tác cục bộ, đồng bộ khi có
  mạng, hiển thị rõ bản ghi chưa đồng bộ (29, 77, 101).

## 9. Hiệu năng và chất lượng frontend

- Chia gói theo route; trang công khai ưu tiên HTML SSR và ảnh tối ưu; dashboard
  tải lười module nặng (sơ đồ bàn kéo thả, gallery, trình sửa thiệp).
- Danh sách dài dùng phân trang máy chủ mặc định 20 dòng/trang (xem
  [ui-design-rules](ui-design-rules.md)); gallery ảnh dùng tải lười và biến
  thể thumbnail/preview (9, 83).
- Kiểm thử giao diện theo [test-plan](../05-quality-process/test-plan.md):
  kiểm thử thành phần cho form/bảng/lịch, kiểm thử đầu-cuối cho luồng RFQ →
  báo giá → hold → cọc → xác nhận và RSVP khách mời; kiểm tra accessibility
  tự động trong CI.
- Câu chuyện người dùng tương ứng:
  [user-stories-use-cases](../01-product/user-stories-use-cases.md); nghiệm
  thu: [mvp-acceptance-criteria](../01-product/mvp-acceptance-criteria.md).
