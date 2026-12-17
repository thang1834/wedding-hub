# Phân Tích Đối Thủ Wedding Hub

> Khảo sát ngày 17/12/2026 (Asia/Saigon). Tài liệu này chắt lọc từ báo cáo
> nghiên cứu nội bộ về đối thủ; mọi nhận định đều kèm nguồn công khai để kiểm
> chứng lại. Tính năng đối ứng nằm trong [feature-catalog.md](feature-catalog.md);
> pattern mã nguồn mở tham khảo nằm trong
> [research-references.md](research-references.md).

## Quy ước bằng chứng

- **[Đã xác minh]**: thông tin lấy từ trang chính thức, App Store hoặc nguồn so
  sánh có nêu thời điểm kiểm tra giá/tính năng.
- **[Suy luận]**: nhận định sản phẩm của Wedding Hub, không phải tuyên bố của
  đối thủ. "Không thấy công khai" không đồng nghĩa sản phẩm chắc chắn không có
  tính năng đó (có thể nằm sau tài khoản trả phí).
- Giá ghi theo thời điểm kiểm tra, có thể đổi theo quốc gia/khuyến mãi; trước
  khi dùng làm benchmark chính thức phải kiểm lại trên kênh bán tại Việt Nam.

## Kết luận điều hành

1. **[Đã xác minh]** Công cụ cho cặp đôi tại Việt Nam đã đông: checklist, ngân
   sách, khách mời, RSVP, thiệp online, sơ đồ bàn, sổ tiền mừng là tính năng
   phổ biến (Plan Cưới, Wedding Plan, EasyWedding, MarryMate, CHẠM Wedding,
   Wedly, Sắp Cưới, Mình Cưới). Nguồn: [Wedding Plan](https://weddingplan.online/vi/blog/app-len-ke-hoach-dam-cuoi),
   [EasyWedding](https://www.easywedding.vn/lap-ke-hoach-cuoi),
   [MarryMate](https://www.marry-mate.com/),
   [CHẠM Wedding](https://apps.apple.com/us/app/ch%E1%BA%A1m-wedding/id6829423410).
2. **[Đã xác minh]** Marry.vn là marketplace/danh bạ lâu đời nhất tại Việt Nam,
   trang nhà cung cấp nêu hơn 8.500 nhà cung cấp tham gia, có đánh giá và yêu
   cầu báo giá. Nguồn: [Marry.vn](https://www.marry.vn/nha-cung-cap/cherry-wedding-planner).
3. **[Đã xác minh]** Quốc tế, mô hình thắng thế miễn phí/rẻ cho cặp đôi và kiếm
   tiền từ nhà cung cấp: listing, quảng cáo vị trí, registry/thiệp, concierge
   (The Knot, WeddingWire, Hitched, Bridebook, WedMeGood). Nguồn:
   [so sánh The Knot/Zola/Joy/WeddingWire](https://www.wplegible.com/blog/best-wedding-planner-app/),
   [Hitched/Bridebook phía vendor](https://veonmedia.com/blog/are-wedding-directories-worth-it),
   [WedMeGood Genie](https://www.wedmegood.com/genie).
4. **[Đã xác minh]** SaaS B2B quốc tế đã giải quyết sâu vận hành nhà cung cấp:
   lead, báo giá, hợp đồng, hóa đơn, thanh toán, lịch, workflow, nhân sự/tài
   nguyên, BEO, báo cáo (HoneyBook, Dubsado, Studio Ninja, Sprout Studio,
   Planning Pod, Tripleseat). Nguồn: [so sánh CRM studio](https://lumomagic.com/photography-studio-management-software),
   [so sánh phần mềm venue](https://www.aeolists.com/blog/best-venue-management-software/).
5. **[Suy luận]** Khoảng trống lớn nhất tại Việt Nam không phải thêm một
   checklist nữa, mà là **vòng khép kín hai phía**: cặp đôi lập kế hoạch → tìm
   nhà cung cấp còn lịch thật → báo giá so sánh được → giữ lịch/đặt cọc → hợp
   đồng/thanh toán → nhà cung cấp vận hành nhân sự, váy/phòng/sảnh/thiết bị →
   check-in/run sheet ngày cưới → đánh giá sau sự kiện → dữ liệu giá/nhu cầu
   cho lần bán tiếp theo. Đây là định vị của Wedding Hub.

## Bản đồ thị trường

| Nhóm | Đối thủ tiêu biểu | Vai trò | Nguồn |
|---|---|---|---|
| Công cụ cặp đôi Việt Nam | Plan Cưới, Wedding Plan, EasyWedding, MarryMate, CHẠM Wedding, Wedly, Sắp Cưới, Mình Cưới | Checklist, ngân sách, khách, thiệp/RSVP, xếp bàn, sổ mừng | [Wedding Plan](https://weddingplan.online/vi/blog/app-len-ke-hoach-dam-cuoi), [MarryMate](https://www.marry-mate.com/) |
| Marketplace Việt Nam | Marry.vn | Danh bạ nhà cung cấp, đánh giá, yêu cầu báo giá | [Marry.vn](https://www.marry.vn/nha-cung-cap/cherry-wedding-planner) |
| Thiệp online Việt Nam | ChungVui, ZenLove, Chung Đôi, Miwedi, iWedding/Biihappy | Mẫu thiệp, link riêng từng khách, RSVP, QR mừng, thống kê | [ChungVui](https://www.chungvui.com/pricing), [so sánh thiệp online](https://miwedi.vn/blogs/bai-viet/top-web-tao-thiep-cuoi-online) |
| Nền tảng cưới quốc tế | The Knot, Zola, Joy, WeddingWire, Hitched, Bridebook, WedMeGood | Planning + website/RSVP + registry/thiệp + marketplace/lead | [so sánh quốc tế](https://www.wplegible.com/blog/best-wedding-planner-app/), [Bridebook/Hitched](https://liveandlove.co.uk/compare/bridebook-vs-hitched) |
| SaaS studio/dịch vụ sáng tạo | HoneyBook, Dubsado, Studio Ninja, Sprout Studio | CRM, proposal, hợp đồng, hóa đơn, lịch, workflow, gallery | [so sánh CRM studio](https://lumomagic.com/photography-studio-management-software) |
| SaaS planner/venue | Planning Pod, Tripleseat | Lead, proposal, hợp đồng, BEO, floor plan, thanh toán | [so sánh venue software](https://www.aeolists.com/blog/best-venue-management-software/) |

## Ma trận tính năng tóm tắt

Ký hiệu: **●** có rõ ràng; **◐** có một phần/qua đối tác/gói cao/chỉ lưu thông
tin; **○** không thấy công khai; **—** ngoài định vị chính. Dựa trên thông tin
công khai, không phải kiểm thử tài khoản trả phí.

### Việt Nam: cặp đôi, thiệp, marketplace

| Sản phẩm | Kế hoạch | Thiệp/RSVP | Marketplace/lead | Booking/lịch | CRM/hợp đồng/thanh toán | Nhân sự/tài nguyên | Tồn kho | Coupon | Đánh giá | Báo cáo |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Plan Cưới | ● | ◐ qua ZenLove | ◐ gợi ý | ○ | ◐ theo dõi cọc | ○ | ○ | ◐ điểm AI | ◐ | ◐ Premium |
| Wedding Plan | ● | ● | ○ | ○ | ◐ ngân sách | ○ | ○ | ○ | ○ | ◐ |
| EasyWedding | ● | ● | ◐ đã chọn | ◐ lịch hẹn | ◐ thanh toán vendor | ◐ kịch bản/ekip | ○ | ○ | ○ | ◐ |
| MarryMate | ● | ● | ○ | ○ | ◐ thu chi/cọc | ◐ phân công | ○ | ○ | ○ | ◐ |
| CHẠM Wedding | ● | ● | ◐ cổng vendor | ◐ QR đón khách | ◐ khoản thanh toán | ◐ mời theo quyền | ○ | ○ | ○ | ◐ |
| Wedly / Sắp Cưới / Mình Cưới | ● | ●/◐ | ○ | ○ | ◐ ngân sách/sổ mừng | ○–◐ | ○ | ○ | ○ | ◐ |
| Marry.vn | ◐ | ○ | ● | ◐ yêu cầu báo giá | ○ | ○ | ○ | ◐ khuyến mãi vendor | ● | ○ |
| ChungVui/ZenLove/Chung Đôi/Miwedi/iWedding | ○–◐ | ● | ○–◐ | ○ | ◐ QR mừng trực tiếp | ○ | ○ | ◐ gói/mẫu | ○ | ● thống kê thiệp |

Nguồn: [Plan Cưới](https://apps.apple.com/vn/app/plan-c%C6%B0%E1%BB%9Bi-k%E1%BA%BF-ho%E1%BB%81ch-%C4%91%C3%A1m-c%C6%B0%E1%BB%9Bi/id6838385852?l=vi),
[Wedding Plan](https://weddingplan.online/vi/blog/app-len-ke-hoach-dam-cuoi),
[EasyWedding](https://www.easywedding.vn/), [MarryMate](https://www.marry-mate.com/),
[CHẠM Wedding](https://apps.apple.com/us/app/ch%E1%BA%A1m-wedding/id6829423410),
[Wedly](https://wedly.vn/), [Sắp Cưới](https://saptet.vn/sap-cuoi/),
[Mình Cưới](https://apps.apple.com/ke/app/m%C3%ACnh-c%C6%B0%E1%BB%9Bi-thi%E1%BB%87p-c%C6%B0%E1%BB%9Bi-online/id6840283337),
[Marry.vn](https://www.marry.vn/nha-cung-cap/cherry-wedding-planner),
[ChungVui](https://www.chungvui.com/pricing).

### Quốc tế: nền tảng cưới

| Sản phẩm | Kế hoạch | Thiệp/RSVP | Marketplace/lead | Booking/lịch | CRM/hợp đồng/thanh toán | Nhân sự/tài nguyên | Tồn kho | Coupon | Đánh giá | Báo cáo |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| The Knot | ● | ● | ● | ◐ availability | ◐ ngân sách | ○ | ○ | ◐ ưu đãi | ● | ◐ chi phí địa phương |
| Zola | ● | ● | ◐ | ◐ | ◐ | ○ | ◐ registry | ● completion discount | ◐ | ◐ |
| Joy | ◐ | ● RSVP nhiều lễ | ○ | ○ | ◐ cash fund | ○ | ◐ registry | ◐ | ○ | ◐ RSVP |
| WeddingWire | ● | ● | ● | ◐ availability | ◐ | ○ | ○ | ◐ | ● | ◐ |
| Hitched | ● | ● | ● | ◐ enquiry | ◐ ngân sách | ○ | ○ | ◐ gói hiển thị | ● | ● hiệu quả storefront |
| Bridebook | ● | ● | ● | ◐ enquiry | ◐ ngân sách | ○ | ○ | ● late availability | ● | ◐ dashboard vendor |
| WedMeGood | ◐ | ● e-invite | ● | ◐ concierge Genie | ◐ gói cao | ◐ planner | ◐ tùy thị trường | ● best deals | ● | ◐ dữ liệu giá nội bộ |

Nguồn: [The Knot/Zola/Joy/WeddingWire](https://www.wplegible.com/blog/best-wedding-planner-app/),
[Hitched/Bridebook](https://liveandlove.co.uk/compare/bridebook-vs-hitched),
[Hitched/Bridebook phía vendor](https://veonmedia.com/blog/are-wedding-directories-worth-it),
[WedMeGood Genie](https://www.wedmegood.com/genie).

### SaaS B2B: studio và venue

| Sản phẩm | Marketplace/lead | Booking/lịch | CRM/hợp đồng/thanh toán | Nhân sự/tài nguyên | Tồn kho/gallery | Coupon/discount | Báo cáo |
|---|---:|---:|---:|---:|---:|---:|---:|
| HoneyBook | ◐ lead form | ● scheduler gói cao | ● | ◐ team/workflow | ○ | ◐ | ● |
| Dubsado | ◐ lead form | ● Premier | ● payment plan | ◐ workflow | ○ | ◐ | ● |
| Studio Ninja | ◐ booking form | ● từ Pro | ● | ◐ users/brands | ○ gallery ngoài | ◐ | ● |
| Sprout Studio | ◐ booking page | ● | ● | ◐ team | ◐ gallery/proofing | ◐ | ● |
| Planning Pod | ◐ vendor record | ● | ● BEO | ● | ◐ tài nguyên sự kiện | ◐ | ● |
| Tripleseat | ◐ add-on marketplace | ● Direct Book add-on | ● BEO | ● staffing/venue | ◐ phòng/F&B minimum | ◐ | ● |

Nguồn: [CRM studio](https://lumomagic.com/photography-studio-management-software),
[venue software](https://www.aeolists.com/blog/best-venue-management-software/),
[event vendor management](https://www.wplegible.com/blog/best-event-vendor-management-software/).

## Đối thủ Việt Nam đáng chú ý

### Plan Cưới — trợ lý AI cho cặp đôi

- **[Đã xác minh]** Checklist theo ngày cưới, ngân sách hai nhà, khách/sơ đồ
  bàn, sổ mừng, tìm nhà cung cấp, xem tuổi/ngày cưới, AI Studio; thiệp qua đối
  tác ZenLove. Giá: Premium 299.000đ một lần; Heart cho AI 35.000đ/10 đến
  359.000đ/150 trên App Store. Nguồn:
  [App Store Plan Cưới](https://apps.apple.com/vn/app/plan-c%C6%B0%E1%BB%9Bi-k%E1%BA%BF-ho%E1%BB%81ch-%C4%91%C3%A1m-c%C6%B0%E1%BB%9Bi/id6838385852?l=vi),
  [điều khoản](https://plancuoi.com/terms).
- **[Suy luận]** Nhà cung cấp thiên về gợi ý/tham khảo; chưa thấy công khai lịch
  trống thời gian thực, giữ lịch, hợp đồng, cọc trong nền tảng, CRM vendor,
  nhân sự/tồn kho. Bài học: AI của Wedding Hub phải đứng trên dữ liệu thật
  (lịch trống, báo giá, hợp đồng), không thay giao dịch thật.

### Wedding Plan — planning + thiệp giá thấp

- **[Đã xác minh]** Checklist, ngân sách, đối tác, website cưới, thiệp riêng
  từng khách, RSVP; miễn phí không giới hạn việc/ngân sách/khách tại Việt Nam,
  VIP 99.000đ, SUPER VIP 149.000đ một lần. Chính hãng nêu không có xếp bàn và
  không có danh bạ nhà cung cấp. Nguồn:
  [Wedding Plan](https://weddingplan.online/vi/blog/app-len-ke-hoach-dam-cuoi).
- **[Suy luận]** Giá một lần 99–149 nghìn đồng khó nuôi marketplace; doanh thu
  bền vững phải đến từ phía nhà cung cấp/giao dịch.

### EasyWedding — tri thức planner đóng gói

- **[Đã xác minh]** Checklist/lịch trình, ngân sách/thanh toán, nhà cung cấp,
  kịch bản/MC/bài phát biểu, moodboard; gói cao có thiệp/RSVP/xếp bàn/check-in.
  Easy Premium 899.000đ trọn gói sự kiện (giá gạch 1.499.000đ, gồm VAT). Nguồn:
  [EasyWedding Master Plan](https://www.easywedding.vn/lap-ke-hoach-cuoi).
- **[Suy luận]** Cặp đôi sẵn sàng trả cho "bộ não planner + mẫu chuẩn"; Wedding
  Hub biến tri thức đó thành workflow gắn vendor thật thay vì chỉ tài liệu.

### MarryMate — nhập liệu bằng AI, đúng workflow Việt

- **[Đã xác minh]** Khách, ngân sách, RSVP, checklist, sơ đồ bàn, phong bì,
  website cưới; tách nhà trai/nhà gái, dạm ngõ/ăn hỏi/vu quy; AI nhập khách từ
  ảnh giấy/Excel/Word/PDF; ghi tiền mừng/quà/vàng. Trang chính thức nhấn mạnh
  miễn phí tính năng cần thiết; giá Pro từ nguồn bên thứ ba chưa kiểm chứng trên
  store Việt Nam. Nguồn: [MarryMate](https://www.marry-mate.com/).
- **[Suy luận]** Chưa thấy marketplace/booking/hợp đồng/CRM doanh nghiệp. Bài
  học: nhập từ Excel/ảnh/Zalo là cửa vào quan trọng vì dữ liệu cưới Việt Nam
  nằm rời rạc trong file và tin nhắn.

### CHẠM Wedding — gần nhất với mô hình hai phía

- **[Đã xác minh]** Thiệp, khách theo hộ/CSV/RSVP, checklist, ngân sách/thanh
  toán vendor, sơ đồ bàn, QR đón khách, album, mời gia đình/planner theo quyền,
  tìm/lưu nhà cung cấp đã duyệt; có cổng nhà cung cấp nhận yêu cầu, nền tảng
  nêu không thu tiền đặt dịch vụ và không chia sẻ SĐT/email cặp đôi. Miễn phí
  trên App Store tại thời điểm kiểm. Nguồn:
  [CHẠM Wedding](https://apps.apple.com/us/app/ch%E1%BA%A1m-wedding/id6829423410),
  [cổng nhà cung cấp](http://chamwedding.vn/doi-tac).
- **[Suy luận]** Chưa thấy công khai báo giá chuẩn hóa, giữ lịch, hợp đồng điện
  tử, thanh toán/cọc, CRM pipeline, nhân sự/tài nguyên, tồn kho, coupon, báo
  cáo ROI. Đây là đối thủ cần theo dõi sát nhất ở lớp planning + vendor request;
  Wedding Hub đi sâu hơn vào giao dịch và vận hành doanh nghiệp.

### Wedly, Sắp Cưới, Mình Cưới

- **[Đã xác minh]** Wedly: web planning miễn phí không cần đăng ký, lộ trình 50
  việc/8 giai đoạn/12 hạng mục, checklist/chi phí/khách/xếp bàn/website. Nguồn:
  [Wedly](https://wedly.vn/). Sắp Cưới: checklist ba miền, ngân sách, khách, sổ
  mừng, đếm ngày, thiệp; web miễn phí lưu dữ liệu trên trình duyệt. Nguồn:
  [Sắp Cưới](https://saptet.vn/sap-cuoi/). Mình Cưới: thiệp là trung tâm, kế
  hoạch theo vùng miền/tôn giáo, link riêng từng khách; Wedding Pack 4,99 USD.
  Nguồn: [Mình Cưới](https://apps.apple.com/ke/app/m%C3%ACnh-c%C6%B0%E1%BB%9Bi-thi%E1%BB%87p-c%C6%B0%E1%BB%9Bi-online/id6840283337).
- **[Suy luận]** Bài học chung: onboarding nhẹ/không đăng ký và cá nhân hóa theo
  vùng miền/tôn giáo giảm ma sát; nhưng chưa ai nối marketplace/booking/CRM.

### Marry.vn — marketplace danh bạ

- **[Đã xác minh]** Danh bạ toàn quốc: hồ sơ nhà cung cấp, giá tham khảo, đánh
  giá, yêu cầu báo giá; trang mẫu nêu hơn 8.500 nhà cung cấp. Nguồn bên thứ ba
  ghi thành lập 2010, hơn 8.000 vendor/600 địa điểm (cần kiểm chứng trực tiếp
  nếu dùng trong kế hoạch kinh doanh). Nguồn:
  [Marry.vn](https://www.marry.vn/nha-cung-cap/cherry-wedding-planner),
  [hồ sơ Marry](https://akta.pro/company-profiles/0023d9v/marry).
- **[Suy luận]** Thiên về danh bạ/yêu cầu báo giá; chưa thấy vòng khép kín lịch
  trống → giữ chỗ → hợp đồng → thanh toán → vận hành → đánh giá sau booking,
  cũng chưa thấy B2B SaaS sâu. Wedding Hub không cạnh tranh bằng số listing mà
  bằng dữ liệu còn lịch, báo giá minh bạch, tốc độ phản hồi, giao dịch hoàn tất.

### Thiệp cưới online (ChungVui, ZenLove, Chung Đôi, Miwedi, iWedding/Biihappy)

- **[Đã xác minh]** Mẫu thiệp, link riêng từng khách, RSVP, sổ lưu bút, QR mừng,
  bản đồ/nhạc, thống kê mở thiệp; ChungVui xuất CSV khách, QR mừng chuyển thẳng
  tài khoản cặp đôi. Giá tham khảo: ChungVui Premium 199.000đ; Chung Đôi
  199.000đ; Miwedi 250.000đ; ZenLove 169.000–269.000đ; iWedding/Biihappy
  154.000–396.000đ một lần. Nguồn: [ChungVui](https://www.chungvui.com/pricing),
  [điều khoản ChungVui](https://www.chungvui.com/chinh-sach-su-dung),
  [so sánh thiệp online](https://miwedi.vn/blogs/bai-viet/top-web-tao-thiep-cuoi-online).
- **[Suy luận]** Thiệp là kênh thu hút cặp đôi rẻ và lan truyền qua khách mời;
  Wedding Hub coi thiệp là cửa vào, không phải toàn bộ sản phẩm.

## Đối thủ quốc tế đáng học

- **The Knot / WeddingWire** — **[Đã xác minh]** planning miễn phí cho cặp đôi,
  doanh thu từ listing/quảng cáo nhà cung cấp; WeddingWire được nguồn so sánh
  ghi hơn 250.000 chuyên gia, hơn 3 triệu đánh giá. Bài học: miễn phí cho cặp
  đôi để tạo nhu cầu, thu tiền phía vendor, nhưng minh bạch quảng cáo/xếp hạng.
  Nguồn: [so sánh planner apps](https://www.wplegible.com/blog/best-wedding-planner-app/),
  [so sánh website cưới](https://www.wplegible.com/blog/best-wedding-website-builders/).
- **Zola** — **[Đã xác minh]** website/registry/khách/RSVP/checklist/ngân sách
  một tài khoản; lõi miễn phí, domain khoảng 15 USD/năm. Bài học: chuyển
  registry kiểu Mỹ thành sổ mừng số + QR/VietQR + quà đối tác phù hợp Việt Nam.
  Nguồn: [so sánh website cưới](https://www.wplegible.com/blog/best-wedding-website-builders/).
- **Joy** — **[Đã xác minh]** RSVP nhiều sự kiện, mỗi khách chỉ thấy lễ mình
  được mời, khách không giới hạn ở gói miễn phí. Rất hợp đám cưới Việt nhiều lễ
  (dạm ngõ, ăn hỏi, vu quy, tiệc hai nhà, lại mặt). Nguồn:
  [Zola alternatives](https://www.aeolists.com/blog/zola-alternatives/).
- **Hitched / Bridebook** — **[Đã xác minh]** listing miễn phí hạn chế, gói trả
  phí tăng vị trí/bỏ quảng cáo đối thủ/mở liên hệ khách, giá vendor không công
  khai; Bridebook có promoted offers kiểu late availability/midweek deals và
  dashboard enquiry. Bài học: coupon theo lịch trống đáng học; ngược lại giá
  không minh bạch và bán vị trí là điểm yếu Wedding Hub tránh. Nguồn:
  [phân tích wedding directories](https://veonmedia.com/blog/are-wedding-directories-worth-it),
  [Bridebook vs Hitched](https://liveandlove.co.uk/compare/bridebook-vs-hitched).
- **WedMeGood** — **[Đã xác minh]** marketplace Ấn Độ + e-invite + Genie
  concierge đàm phán/kiểm tra báo giá; vendor trả premium listing không rate
  card công khai. Bài học: "AI + chuyên viên concierge + dữ liệu giá lịch sử"
  hợp thị trường cần người xác thực vendor. Nguồn:
  [WedMeGood Genie](https://www.wedmegood.com/genie),
  [phân tích vendor WedMeGood](https://www.weddingkart.co/blog/is-wedmegood-worth-it-for-vendors).

## SaaS B2B đáng học

- **HoneyBook** — **[Đã xác minh]** lead → proposal → hợp đồng → hóa đơn/thanh
  toán → client portal; 29–109 USD/tháng trả năm theo gói. Bài học: client
  portal và thanh toán theo mốc là chuẩn tối thiểu. Nguồn:
  [CRM nhiếp ảnh](https://www.serplark.com/blog/best-crm-software-photographers/),
  [studio software](https://elizavetaphotography.com/studio-management-software-for-photographers/).
- **Dubsado** — **[Đã xác minh]** forms/workflow tự động/hợp đồng/payment plan;
  Starter 335 USD/năm, Premier 525 USD/năm. Bài học: workflow theo loại dịch vụ
  (chụp, makeup, thuê váy, tiệc). Nguồn:
  [studio software](https://elizavetaphotography.com/studio-management-software-for-photographers/).
- **Studio Ninja / Sprout Studio** — **[Đã xác minh]** CRM nhiếp ảnh giá vào
  thấp (Studio Ninja 16–40 USD/tháng theo job/brand; Sprout 19–69 USD/tháng trả
  năm, có gallery/proofing/album). Bài học: gói theo job/chi nhánh/brand dễ hiểu
  hơn tính theo từng nhân viên; gallery chọn ảnh là doanh thu sau buổi chụp.
  Nguồn: [CRM nhiếp ảnh](https://www.serplark.com/blog/best-crm-software-photographers/),
  [ma trận CRM studio](https://lumomagic.com/photography-studio-management-software).
- **Planning Pod / Tripleseat** — **[Đã xác minh]** planner/venue: lead,
  proposal, hợp đồng, BEO, floor plan, thanh toán, báo cáo; Planning Pod
  74–159 USD/tháng, Tripleseat từ 375 USD/venue/tháng, unlimited users. Bài học:
  nhà hàng cần lịch sảnh, giữ chỗ tạm, thực đơn, số bàn tối thiểu/bảo đảm, BEO,
  cọc theo mốc, báo cáo theo sảnh/ca — với giá bản địa hóa. Nguồn:
  [venue management](https://www.aeolists.com/blog/best-venue-management-software/),
  [venue booking](https://www.aeolists.com/blog/best-venue-booking-software/).

## Benchmark giá và mô hình kiếm tiền

| Nhóm | Giá phía cặp đôi | Doanh thu chính | Nhận định |
|---|---:|---|---|
| App planning Việt Nam | Miễn phí; premium một lần 99.000–899.000đ | Gói, AI credits, thiệp/mẫu | Giá thấp, khó nuôi marketplace nếu chỉ thu cặp đôi |
| Thiệp online Việt Nam | Miễn phí dùng thử; 154.000–396.000đ một lần | Gói thiệp/mẫu | Sản phẩm cửa vào |
| Marketplace quốc tế | Miễn phí; domain 15–24 USD/năm | Listing/quảng cáo/lead, registry, concierge | Cặp đôi tạo nhu cầu, vendor trả tiền |
| SaaS studio quốc tế | — | 16–109 USD/tháng hoặc 335–525 USD/năm | Vendor trả cho vận hành |
| SaaS venue quốc tế | — | 74–375 USD/tháng theo event/venue | Unlimited users là điểm bán |

Nguồn: [Wedding Plan](https://weddingplan.online/vi/blog/app-len-ke-hoach-dam-cuoi),
[EasyWedding](https://www.easywedding.vn/lap-ke-hoach-cuoi),
[ChungVui](https://www.chungvui.com/pricing),
[so sánh thiệp online](https://miwedi.vn/blogs/bai-viet/top-web-tao-thiep-cuoi-online),
[planner quốc tế](https://www.wplegible.com/blog/best-wedding-planner-app/),
[CRM studio](https://lumomagic.com/photography-studio-management-software),
[venue software](https://www.aeolists.com/blog/best-venue-management-software/).

**[Suy luận] Mô hình giá đề xuất cho Wedding Hub** (chi tiết gói giá là
quyết định mở — cần chủ dự án chốt):

- Cặp đôi: miễn phí lõi planning/thiệp cơ bản; bán gói một lần cho mẫu cao cấp,
  lưu trữ dài, AI credits, concierge. Không khóa checklist/ngân sách/khách cơ
  bản vì đối thủ đã miễn phí rộng.
- Nhà cung cấp nhỏ/cá nhân: hồ sơ miễn phí giới hạn lead; thuê bao thấp cho
  CRM/lịch/báo giá/hợp đồng; phí lead chỉ khi lead đủ điều kiện hoặc có booking.
- Studio/ảnh viện/nhà hàng/chuỗi: SaaS theo chi nhánh/brand/sảnh, không tính
  cứng theo nhân viên; gói cao mở tồn kho, phân ca, báo cáo, API.
- Giao dịch: hoa hồng minh bạch trên booking hoàn tất, coupon đồng tài trợ,
  quảng cáo vị trí có gắn nhãn. Không giữ tiền mừng của khách nếu chưa có cơ
  chế pháp lý phù hợp.

## Khoảng trống và định vị Wedding Hub

Top khoảng trống **[Suy luận]** trên nền dữ kiện đã xác minh ở trên:

1. **Chưa có vòng khép kín marketplace → booking → vận hành tại Việt Nam.**
   Wedding Hub sở hữu trạng thái giao dịch thật: còn lịch, giữ lịch, báo giá,
   cọc, hợp đồng, thay đổi, hủy/hoàn, hoàn thành, đánh giá (GĐ2–GĐ3).
2. **Thiếu B2B SaaS bản địa** cho studio/ảnh viện/makeup/nhà hàng: ekip, phòng
   chụp, váy theo chiếc, sảnh/ca/thực đơn/BEO, VietQR/đối soát (GĐ3–GĐ4).
3. **Hồ sơ sự kiện nhiều lễ, hai gia đình, nhiều nhà cung cấp** chưa được nối
   thành một: khách theo hộ, quyền riêng từng lễ, run sheet + BEO dùng chung
   (GĐ1, GĐ4).
4. **Niềm tin chưa chứng minh bằng giao dịch**: xác minh pháp nhân, lịch trống,
   giá từ, tốc độ phản hồi, đánh giá chỉ sau booking, báo cáo ROI minh bạch
   thay vì bán vị trí trá hình (GĐ2).
5. **Khuyến mãi theo lịch trống và mạng lưới đối tác** chưa thành hệ thống:
   coupon ngày thường/giờ trống, combo liên kết, mã giới thiệu, chia hoa hồng
   (GĐ2, GĐ5).

Bổ sung: thanh toán/hợp đồng bản địa (VietQR, đối soát, cọc nhiều mốc, hóa đơn,
tranh chấp); dữ liệu giá thị trường từ giao dịch thật; AI gắn dữ liệu thật (nhập
khách, đọc báo giá, xếp bàn); vận hành ngày cưới (QR check-in, call sheet, cảnh
báo trễ); vòng đời sau cưới (gallery, cảm ơn, kỷ niệm, giới thiệu).

**Định vị [Suy luận]:** Wedding Hub là hệ điều hành cưới hỏi Việt Nam hai phía —
cặp đôi lập kế hoạch và đặt dịch vụ; studio/ảnh viện/makeup/nhà hàng/planner
quản lý lead, lịch, nhân sự, tài nguyên, hợp đồng, thanh toán và vận hành trong
cùng một hồ sơ sự kiện. Thứ tự: MVP hai phía hẹp nhưng khép kín (một địa bàn,
studio + makeup + nhà hàng) → vận hành sâu → hệ sinh thái đối tác/API.

## Rủi ro cạnh tranh

- **[Suy luận] Gà và trứng marketplace:** bắt đầu theo địa bàn/danh mục, bán SaaS
  có giá trị độc lập trước khi có lưu lượng lớn.
- **[Suy luận] Dữ liệu lịch/giá không cập nhật** phá niềm tin nhanh hơn thiếu
  tính năng; cần cơ chế hết hạn báo giá/lịch và đo tốc độ phản hồi.
- **[Suy luận] Phạm vi quá rộng:** một hồ sơ sự kiện và một vòng giao dịch dùng
  chung cho mọi danh mục, tránh nhiều module nông.
- **[Suy luận] Pháp lý/thanh toán:** giữ tiền, hoàn/hủy, hóa đơn, thuế, dữ liệu
  khách mời/ảnh cưới cần chính sách rõ từ đầu (xem ADR thanh toán trong
  [../adr/README.md](../adr/README.md)).
- **[Suy luận] Sao chép tính năng:** checklist/thiệp/RSVP dễ sao chép; lợi thế
  bền nằm ở dữ liệu giao dịch, mạng lưới vendor, workflow vận hành, thương hiệu.

## Nguồn chính

- Việt Nam: [Plan Cưới](https://apps.apple.com/vn/app/plan-c%C6%B0%E1%BB%9Bi-k%E1%BA%BF-ho%E1%BB%81ch-%C4%91%C3%A1m-c%C6%B0%E1%BB%9Bi/id6838385852?l=vi),
  [Wedding Plan](https://weddingplan.online/vi/blog/app-len-ke-hoach-dam-cuoi),
  [EasyWedding](https://www.easywedding.vn/lap-ke-hoach-cuoi),
  [MarryMate](https://www.marry-mate.com/),
  [CHẠM Wedding](https://apps.apple.com/us/app/ch%E1%BA%A1m-wedding/id6829423410),
  [cổng vendor CHẠM](http://chamwedding.vn/doi-tac), [Wedly](https://wedly.vn/),
  [Sắp Cưới](https://saptet.vn/sap-cuoi/),
  [Mình Cưới](https://apps.apple.com/ke/app/m%C3%ACnh-c%C6%B0%E1%BB%9Bi-thi%E1%BB%87p-c%C6%B0%E1%BB%9Bi-online/id6840283337),
  [Marry.vn](https://www.marry.vn/nha-cung-cap/cherry-wedding-planner),
  [ChungVui](https://www.chungvui.com/pricing),
  [so sánh thiệp online](https://miwedi.vn/blogs/bai-viet/top-web-tao-thiep-cuoi-online).
- Quốc tế/SaaS: [planner apps](https://www.wplegible.com/blog/best-wedding-planner-app/),
  [website builders](https://www.wplegible.com/blog/best-wedding-website-builders/),
  [Zola alternatives](https://www.aeolists.com/blog/zola-alternatives/),
  [Bridebook vs Hitched](https://liveandlove.co.uk/compare/bridebook-vs-hitched),
  [wedding directories](https://veonmedia.com/blog/are-wedding-directories-worth-it),
  [WedMeGood Genie](https://www.wedmegood.com/genie),
  [CRM studio](https://lumomagic.com/photography-studio-management-software),
  [venue software](https://www.aeolists.com/blog/best-venue-management-software/).
