# BRD — Wedding Hub

Tài liệu yêu cầu kinh doanh (Business Requirements Document). Phạm vi tính
năng chuẩn ở [feature-catalog.md](feature-catalog.md) (112 tính năng,
GĐ0–GĐ5); yêu cầu chi tiết ở [requirements.md](requirements.md); phân tích
đối thủ ở [competitor-analysis.md](competitor-analysis.md); nguồn nghiên cứu
ở [research-references.md](research-references.md).

> Trạng thái: khởi tạo tài liệu 17/12/2026, chưa có mã nguồn. Các con số giá,
> tỷ lệ hoa hồng/cọc và mô hình giữ tiền trong tài liệu này là đề xuất —
> **quyết định mở, cần chủ dự án chốt** — chi tiết ở
> [pricing-and-packages.md](pricing-and-packages.md) và
> [booking-cancellation-refund-policy.md](booking-cancellation-refund-policy.md).

## 1. Bài toán

Một đám cưới Việt Nam không phải một sự kiện mà là một **chuỗi lễ của hai gia
đình** — dạm ngõ, ăn hỏi, lễ gia tiên/vu quy, rước dâu, tiệc nhà gái, tiệc
nhà trai, lại mặt — mỗi lễ có ngày/giờ (âm và dương), địa điểm, danh sách
khách và nhà cung cấp riêng. Quanh chuỗi lễ đó là hàng chục đầu mối dịch vụ:
studio/ảnh viện, váy cưới, makeup, nhà hàng/sảnh tiệc, decor/planner, MC/ban
nhạc, xe hoa, tráp/lễ vật, nhẫn, thiệp, hoa, bánh, quay phim, trăng mật.

Hiện trạng vận hành của cả hai phía đều rời rạc:

- **Cặp đôi và gia đình** giữ kế hoạch trong Excel, ghi chú điện thoại và
  hàng chục cuộc chat Zalo. Hai nhà giữ hai danh sách khách riêng, trùng và
  lệch số bàn; ngân sách không nối với cọc/hợp đồng thật; RSVP trả lời qua
  tin nhắn nhưng không cập nhật số bàn; không biết khoản nào đã cọc, còn nợ
  nhà cung cấp nào, hạn chốt nào sắp tới; chia sẻ toàn bộ kế hoạch cho gia
  đình thì lộ ngân sách và sổ tiền mừng.
- **Nhà cung cấp** (studio, ảnh viện, tiệm váy, makeup team, nhà hàng,
  planner, freelancer) giữ lịch trong sổ tay, Zalo và trí nhớ của sale. Sale
  nghỉ là mất thông tin; sảnh/váy/nhân sự bị "giữ miệng" cho nhiều khách
  cùng lúc; báo giá sửa tay không có phiên bản; xác nhận cọc bằng ảnh chụp
  màn hình chuyển khoản; lương khoán/hoa hồng tính tay cuối tháng; váy và
  thiết bị không biết đang ở chi nhánh nào, giặt chưa, hỏng ở đâu.
- **Thị trường** đã có công cụ lập kế hoạch/thiệp cho cặp đôi và danh bạ nhà
  cung cấp, nhưng chưa có vòng khép kín: tìm nhà cung cấp **còn lịch thật**
  → báo giá so sánh được → giữ lịch/đặt cọc → hợp đồng/thanh toán → vận hành
  nhân sự/tài nguyên → ngày cưới → quyết toán/đánh giá sau booking thật.
  Khoảng trống này là cơ hội của Wedding Hub (xem
  [competitor-analysis.md](competitor-analysis.md)).

Hệ quả của hiện trạng: trùng lịch ngày đẹp, mất cọc tranh chấp, báo giá
"chưa gồm" gây sốc chi phí, khách mời bị mời trùng/thiếu, nhà cung cấp mất
lead vì phản hồi chậm, và không phía nào có dữ liệu giá/nhu cầu đáng tin để
quyết định.

## 2. Tầm nhìn và định vị

**Wedding Hub là hệ điều hành cưới hỏi Việt Nam hai phía:** cặp đôi lập kế
hoạch nhiều lễ và đặt dịch vụ; nhà cung cấp quản lý lead, lịch, nhân sự, tài
nguyên, hợp đồng, thanh toán và vận hành — trong cùng một hồ sơ sự kiện và
một vòng giao dịch dùng chung cho mọi danh mục dịch vụ.

Nguyên tắc định vị:

1. **Sở hữu trạng thái giao dịch thật**, không chỉ giới thiệu. Còn lịch, giữ
   lịch, báo giá bản nào, đã cọc bao nhiêu, ai vận hành, quyết toán ra sao —
   hệ thống là nguồn sự thật, chat chỉ là kênh trao đổi.
2. **Bản địa hoá sâu nghi lễ Việt Nam:** nhiều lễ, hai nhà, khách theo hộ,
   ngày âm/dương, sổ tiền mừng, tráp/lễ vật theo vùng miền, RSVP qua
   Zalo/Messenger, VietQR. Đây là thứ nền tảng quốc tế không có và công cụ
   trong nước mới làm một phần.
3. **Giá trị độc lập cho từng phía trước khi có hiệu ứng mạng.** Cặp đôi
   dùng được ngay cả khi chưa đặt dịch vụ nào (kế hoạch + thiệp); nhà cung
   cấp dùng được ngay cả khi lead từ nền tảng còn ít (CRM + lịch + tồn kho
   cho khách tự kiếm). Đây là cách giải bài toán gà-và-trứng của marketplace.
4. **Niềm tin bằng dữ liệu, không bằng vị trí trả phí.** Xác minh nhà cung
   cấp, giá từ minh bạch, tốc độ phản hồi đo được, đánh giá chỉ sau booking
   thật; quảng cáo luôn gắn nhãn và tách khỏi xếp hạng chất lượng.

## 3. Năm phía tham gia và giá trị nhận được

| Phía | Vai trò hệ thống | Nỗi đau chính | Giá trị Wedding Hub mang lại |
|---|---|---|---|
| Cặp đôi & gia đình | `COUPLE_OWNER`, `FAMILY_MEMBER` | Kế hoạch rời rạc, ngân sách mơ hồ, sợ trùng lịch/mất cọc, lộ riêng tư khi chia sẻ | Một hồ sơ cưới nhiều lễ; ngân sách nối booking thật; thiệp/RSVP từng lễ; đặt dịch vụ có giữ lịch, hợp đồng, đối soát rõ ràng; phân quyền riêng tư theo phần |
| Khách mời | `GUEST` (link token) | Thiệp giấy dễ thất lạc, không biết đi lễ nào, ở đâu, mấy giờ | Thiệp online đúng lễ được mời, RSVP một chạm, bản đồ/lịch trình, QR check-in, album ảnh sau cưới; không cần tài khoản |
| Nhà cung cấp tổ chức | `VENDOR_OWNER`, `VENDOR_MANAGER`, `VENDOR_STAFF` | Lịch miệng, lead thất lạc, báo giá/hợp đồng sửa tay, lương/hoa hồng tính tay, tồn kho mù | Storefront + lead chuẩn hoá; CRM pipeline; lịch tài nguyên chống trùng; báo giá/hợp đồng/thanh toán có phiên bản và đối soát; nhân sự/ca/lương đầu vào; tồn kho theo chiếc; gallery/BEO theo ngành |
| Freelancer / cộng tác viên | `FREELANCER` | Nhận việc qua quan hệ, lịch trùng nhiều studio, không có hồ sơ uy tín tích luỹ | Hồ sơ cá nhân, lịch và đánh giá riêng, nhận phân công từ nhiều nhà cung cấp, lịch sử việc/lương khoán rõ ràng |
| Nền tảng & đối tác | `PLATFORM_ADMIN`, `PLATFORM_SUPPORT`, `PARTNER` | Không có dữ liệu giao dịch để vận hành niềm tin và tăng trưởng | Xác minh/kiểm duyệt, tranh chấp có bằng chứng, đối soát hoa hồng/payout, dữ liệu giá/nhu cầu theo mùa và địa bàn, chương trình đối tác giới thiệu |

Danh mục nhà cung cấp bao phủ: studio chụp ảnh/ảnh viện áo cưới, thuê–may–mua
váy và trang phục, makeup/làm tóc, nhà hàng/khách sạn/trung tâm tiệc và tiệc
tại nhà, wedding planner/decor/hoa, MC/ban nhạc/âm thanh–ánh sáng, xe hoa/xe
đón khách, tráp/mâm quả/đội bê tráp, quay phim/phóng sự, thiệp giấy/online,
nhẫn/trang sức, bánh cưới, photobooth/quà cưới, tuần trăng mật/lưu trú qua
đối tác liên kết.

## 4. Phạm vi sản phẩm theo giai đoạn

Phạm vi chuẩn là catalog 112 tính năng; bảng dưới tóm tắt ý nghĩa kinh doanh
từng giai đoạn, không thay thế catalog.

| Giai đoạn | Tính năng | Ý nghĩa kinh doanh | Cổng ra giai đoạn |
|---|---|---|---|
| GĐ0 — Nền tảng | 1–14 | Nền móng đa tenant, xác thực/RBAC, taxonomy dịch vụ/địa bàn, media, thông báo, audit. Chưa có giá trị người dùng trực tiếp nhưng quyết định mọi giai đoạn sau | Đăng nhập/phân quyền/cách ly tenant kiểm thử đạt; trang công khai SSR chạy |
| GĐ1 — Cặp đôi + thiệp/RSVP | 15–34 | Sản phẩm cửa vào: thu hút cặp đôi bằng kế hoạch nhiều lễ, khách theo hộ, thiệp/RSVP, xếp bàn, sổ mừng. Tạo nhu cầu cho marketplace | Cặp đôi hoàn thành trọn vòng kế hoạch → thiệp → RSVP → xếp bàn không cần hỗ trợ tay |
| GĐ2 — Marketplace | 35–52 | Biến nhu cầu thành lead có cấu trúc: storefront, gói/giá từ, tìm theo ngày còn lịch, RFQ, so sánh báo giá, xác minh, coupon, đánh giá | Nhà cung cấp thật nhận và phản hồi RFQ trong hệ thống; lead đo được tới báo giá |
| GĐ3 — Đặt lịch & thương mại | 53–72 | Lõi giao dịch: lịch tài nguyên, hold, chống trùng, hợp đồng điện tử, VietQR đối soát, hoàn tiền, hoa hồng/clawback. Đây là hào nước sâu nhất | Booking thật đi trọn vòng hold → cọc đối soát → hợp đồng → quyết toán; không trùng lịch, không xác nhận bằng ảnh chụp |
| GĐ4 — Vận hành nhà cung cấp | 73–94 | B2B SaaS giữ chân nhà cung cấp: CRM, nhân sự/ca/lương, tồn kho váy/thiết bị, studio gallery/proofing, nhà hàng BEO, báo cáo | Nhà cung cấp vận hành ngày cưới thật trên hệ thống, bỏ sổ/Zalo cho lịch và tồn kho |
| GĐ5 — Tăng trưởng | 95–112 | Thuê bao SaaS, quảng cáo gắn nhãn, đối tác/affiliate, AI trên dữ liệu thật, mobile, API/webhook, phân tích thị trường | Doanh thu lặp lại từ thuê bao/hoa hồng; kênh đối tác đo được attribution |

**MVP** hẹp hơn tổng các giai đoạn: GĐ0 + GĐ1 + lõi GĐ2 + lõi GĐ3, giới hạn
một thành phố/tỉnh và một số danh mục đầu tiên (đề xuất: studio/ảnh viện,
makeup, nhà hàng) để vòng giao dịch khép kín chạy thật với nhà cung cấp thật
trước khi mở rộng địa bàn/danh mục. Định nghĩa và tiêu chí nghiệm thu:
[mvp-acceptance-criteria.md](mvp-acceptance-criteria.md).

Ngoài phạm vi (không làm, hoặc chỉ qua đối tác được cấp phép): giữ tiền mừng
của khách mời khi chưa có cơ chế pháp lý phù hợp; bảo hiểm huỷ cưới tự bán
(chỉ giới thiệu đối tác đủ điều kiện, tính năng #110); tư vấn pháp lý đăng ký
kết hôn (chỉ checklist nhắc việc, #26); cho vay/trả góp tự thực hiện.

## 5. Mô hình kinh doanh

Nguyên tắc: **cặp đôi tạo nhu cầu, nhà cung cấp và giao dịch trả tiền.**
Công cụ cặp đôi trong nước đang miễn phí rộng hoặc bán một lần giá thấp
(khoảng 99.000–899.000đ), thiệp online khoảng 154.000–396.000đ một lần —
không đủ nuôi marketplace nếu chỉ thu cặp đôi. Ngược lại SaaS B2B quốc tế cho
studio/venue thu 16–375 USD/tháng, chứng minh nhà cung cấp sẵn sàng trả cho
vận hành. Wedding Hub kết hợp bốn dòng doanh thu (chi tiết và mọi con số là
đề xuất chờ chốt ở [pricing-and-packages.md](pricing-and-packages.md)):

1. **Gói cặp đôi một lần (premium):** lõi kế hoạch/thiệp cơ bản miễn phí;
   bán gói một lần cho mẫu thiệp cao cấp, lưu trữ dài, tính năng nâng cao,
   AI credits, concierge/planner hỗ trợ.
2. **Thuê bao SaaS nhà cung cấp:** theo chi nhánh/thương hiệu/sảnh, không
   tính cứng theo từng nhân viên; gói cao mở tồn kho, phân ca, báo cáo, API,
   nhiều chi nhánh. Hồ sơ marketplace cơ bản miễn phí có giới hạn để thu hút
   nguồn cung.
3. **Hoa hồng giao dịch:** tỷ lệ minh bạch trên booking hoàn tất qua nền
   tảng, ghi nhận khi đủ điều kiện và clawback khi huỷ/hoàn; kèm phí đối
   soát/thanh toán nếu nền tảng đứng giữa dòng tiền.
4. **Tăng trưởng:** quảng cáo nổi bật gắn nhãn, coupon đồng tài trợ, hoa
   hồng đối tác commerce (nhẫn, quà cưới, trăng mật, nội thất) và chương
   trình giới thiệu chia sẻ doanh thu.

**Quyết định mở — cần chủ dự án chốt:** ai giữ tiền của khách (trả thẳng nhà
cung cấp và nền tảng đối soát hộ, hay nền tảng giữ/chi trả hộ) — quyết định
này kéo theo trách nhiệm hoàn tiền, hoá đơn, thuế và giấy phép liên quan;
mặc định đề xuất trong tài liệu là khách trả thẳng nhà cung cấp ở giai đoạn
đầu, nền tảng đối soát và thu hoa hồng riêng. Các quyết định mở khác: mức
giá thuê bao, tỷ lệ hoa hồng theo danh mục, tỷ lệ cọc mặc định, thời hạn
hold, bậc hoàn tiền chuẩn.

## 6. Chỉ số thành công

Đo theo vòng giao dịch, không đo vanity metric. Sự kiện đo lường chi tiết ở
[analytics-events.md](../06-operations-customers/analytics-events.md).

| Nhóm | Chỉ số | Ý nghĩa |
|---|---|---|
| Nhu cầu | Số hồ sơ cưới tạo mới; tỷ lệ hoàn thành thiệp + gửi RSVP; số khách mời RSVP/tổng khách | Cửa vào có hoạt động thật không |
| Marketplace | RFQ gửi/tuần theo địa bàn × danh mục; tỷ lệ RFQ có ≥1 báo giá; thời gian phản hồi trung vị của nhà cung cấp | Thanh khoản hai phía |
| Giao dịch | Tỷ lệ báo giá → hold → cọc đối soát → hợp đồng; giá trị booking hoàn tất (GMV); tỷ lệ huỷ/đổi ngày; tranh chấp/100 booking | Vòng khép kín có chạy và đáng tin không |
| Vận hành nhà cung cấp | Nhà cung cấp hoạt động tuần; tỷ lệ lịch/tồn kho cập nhật trong hệ thống; booking vận hành trọn trên hệ thống | SaaS có giữ chân không |
| Doanh thu | Doanh thu thuê bao lặp lại (MRR), hoa hồng ghi nhận ròng sau clawback, doanh thu gói cặp đôi, chi phí thu khách theo kênh | Mô hình kinh doanh có bền không |
| Niềm tin | Đánh giá trung bình sau booking, tỷ lệ nhà cung cấp đã xác minh, thời gian xử lý tranh chấp, sự cố trùng lịch/mất dữ liệu (mục tiêu 0) | Tài sản thương hiệu |

## 7. Rủi ro và giả định chính

Sổ rủi ro đầy đủ ở [risk-register.md](../06-operations-customers/risk-register.md);
các rủi ro quyết định sống còn:

- **Gà-và-trứng marketplace:** cặp đôi không đến nếu ít nhà cung cấp chất
  lượng, nhà cung cấp không trả tiền nếu ít lead. Giảm thiểu: bắt đầu hẹp
  một địa bàn × ít danh mục, bán giá trị SaaS độc lập cho nhà cung cấp và
  công cụ kế hoạch độc lập cho cặp đôi trước khi trông vào lưu lượng.
- **Dữ liệu lịch/giá không cập nhật:** listing đẹp nhưng hết lịch hoặc báo
  giá khác thực tế phá niềm tin nhanh hơn thiếu tính năng. Giảm thiểu: lịch
  trống là dữ liệu vận hành thật của nhà cung cấp (không phải ô tick quảng
  cáo), giá từ bắt buộc, đo và hiển thị tốc độ phản hồi.
- **Phạm vi quá rộng:** "tất cả cưới hỏi" dễ thành nhiều module nông. Giảm
  thiểu: một hồ sơ sự kiện và một vòng giao dịch dùng chung; danh mục mới
  chỉ thêm cấu hình tài nguyên/quy trình, không thêm hệ thống riêng.
- **Pháp lý/thanh toán/thuế:** giữ tiền, hoàn/huỷ, hoá đơn, dữ liệu cá nhân
  khách mời, ảnh cưới, đánh giá. Giảm thiểu: thiết kế chính sách ngay từ
  đầu ([booking-cancellation-refund-policy.md](booking-cancellation-refund-policy.md),
  [privacy-and-compliance.md](../04-security-privacy/privacy-and-compliance.md)),
  rà soát pháp lý/kế toán trước production.
- **Mùa vụ và ngày đẹp:** nhu cầu dồn cuối tuần và tháng cao điểm; quá tải
  nhân sự/hậu kỳ gây lỗi chất lượng. Giảm thiểu: hold có thời hạn, danh sách
  chờ, giới hạn công suất, cảnh báo quá tải (tính năng #54, #69, #77).
- **Giả định cần kiểm chứng với người dùng thật:** nhà cung cấp chịu cập
  nhật lịch/tồn kho trong hệ thống; cặp đôi chịu đặt cọc qua kênh đối soát
  thay vì chuyển khoản tay; mức phí/hoa hồng thị trường chấp nhận được. Kế
  hoạch phỏng vấn vận hành nằm trong tài liệu nghiên cứu và
  [vendor-onboarding.md](../06-operations-customers/vendor-onboarding.md).

## 8. Bên liên quan và quyết định cần chốt

- **Chủ dự án:** chốt các quyết định mở về tiền/giá/chính sách, địa bàn và
  danh mục MVP, cổng chuyển giai đoạn và phát hành production.
- **Nhà cung cấp thí điểm:** studio/ảnh viện, makeup, nhà hàng tại địa bàn
  MVP — nguồn kiểm chứng quy trình và dữ liệu lịch/giá thật.
- **Cặp đôi thí điểm:** kiểm chứng vòng kế hoạch → thiệp/RSVP → đặt dịch vụ.
- **Tư vấn pháp lý/kế toán:** hợp đồng điện tử, hoá đơn/thuế theo loại khoản
  thu, bảo vệ dữ liệu cá nhân, mô hình giữ tiền (nếu chọn).

Danh sách quyết định mở tổng hợp ở
[risk-register.md](../06-operations-customers/risk-register.md); mỗi quyết
định khi chốt phải cập nhật tài liệu liên quan và ghi vào
[CHANGELOG.md](../../CHANGELOG.md), quyết định kiến trúc ghi ADR mới trong
[docs/adr/](../adr/README.md).
