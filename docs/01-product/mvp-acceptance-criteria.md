# Tiêu chí nghiệm thu MVP — Wedding Hub

Định nghĩa MVP, cổng quyết định và tiêu chí nghiệm thu. Phạm vi tính năng
chuẩn: [feature-catalog.md](feature-catalog.md); yêu cầu:
[requirements.md](requirements.md); kiểm thử:
[test-plan.md](../05-quality-process/test-plan.md),
[test-cases.md](../05-quality-process/test-cases.md); cổng sẵn sàng code:
[coding-readiness-checklist.md](../05-quality-process/coding-readiness-checklist.md).

## 1. Định nghĩa MVP

MVP là **vòng giao dịch khép kín hẹp nhưng thật**: một cặp đôi thật lập kế
hoạch, gửi thiệp/RSVP, tìm nhà cung cấp thật còn lịch, nhận báo giá, giữ
lịch, ký hợp đồng, đặt cọc đối soát tự động, nhà cung cấp vận hành ngày sự
kiện và quyết toán — trên cùng một hệ thống, không cần thao tác tay ngoài hệ
thống cho các bước cốt lõi.

MVP gồm **GĐ0 + GĐ1 + lõi GĐ2 + lõi GĐ3**, giới hạn địa bàn và danh mục:

| Hạng mục | Phạm vi MVP |
|---|---|
| GĐ0 Nền tảng (1–14) | Toàn bộ: đa tenant, xác thực/RBAC, taxonomy, media, thông báo email/trong ứng dụng, audit, khung Nuxt SSR/PWA, dữ liệu mẫu |
| GĐ1 Cặp đôi + thiệp/RSVP (15–34) | Toàn bộ trọng tâm P0/P1: hồ sơ nhiều lễ, cộng tác gia đình, checklist, ngân sách hai nhà, khách theo hộ + nhập Excel, thiệp/link riêng/RSVP từng lễ, sơ đồ bàn, sổ mừng, run-of-show, nhắc việc, QR check-in, xuất PDF/Excel, tổng quan tiến độ |
| GĐ2 Marketplace lõi (35–52) | Hồ sơ nhà cung cấp, gói/giá từ, tìm/lọc theo địa bàn + ngày còn lịch, RFQ, so sánh báo giá, nhắn tin gắn yêu cầu, xác minh nhà cung cấp, kiểm duyệt, báo cáo lead cơ bản, đánh giá sau booking |
| GĐ3 Đặt lịch/thương mại lõi (53–72) | Lịch tài nguyên, hold tự giải phóng, chống trùng nguyên tử kèm buffer, booking nhiều hạng mục, báo giá có phiên bản, hợp đồng điện tử, lịch thanh toán nhiều mốc, VietQR + đối soát tự động + hàng đợi chưa khớp, phân biệt cọc/thanh toán trước/ký quỹ, đổi ngày, huỷ/hoàn theo bậc, hoa hồng + clawback, tranh chấp cơ bản, biên nhận/thanh lý |
| Địa bàn | **Một** thành phố/tỉnh đầu tiên. **Quyết định mở — cần chủ dự án chốt** địa bàn cụ thể; đề xuất chọn nơi có sẵn quan hệ nhà cung cấp thí điểm và mật độ đám cưới đủ để đo thanh khoản |
| Danh mục đầu tiên | Studio/ảnh viện, makeup, nhà hàng/sảnh tiệc (ba danh mục có tài nguyên khan hiếm rõ nhất: ekip/phòng/váy, khuôn mặt/giờ, sảnh/số bàn). Danh mục khác mở sau khi vòng lõi ổn định |
| Nhà cung cấp thí điểm | Nhóm nhà cung cấp thật tại địa bàn MVP đã xác minh, có lịch/giá cập nhật trong hệ thống; số lượng tối thiểu theo danh mục là quyết định mở kèm mục tiêu thanh khoản ở mục 4 |

Ngoài MVP (làm ở giai đoạn sau, không chặn nghiệm thu MVP): vận hành sâu GĐ4
(CRM đầy đủ, lương, tồn kho chi tiết, gallery/proofing, BEO đầy đủ — MVP chỉ
cần nhà cung cấp nhận lead, báo giá, giữ lịch, phân công cơ bản và quyết
toán), coupon/combo/ưu đãi lịch trống nâng cao, thuê bao SaaS tính phí thật,
quảng cáo, AI, mobile app, API công khai, tích hợp Zalo OA/kế toán. Các tính
năng này vẫn nằm trong catalog 112 và làm theo giai đoạn, không bị xoá khỏi
phạm vi sản phẩm.

## 2. Cổng quyết định (gates)

Không qua cổng thì không mở rộng phạm vi; mỗi cổng cần bằng chứng kiểm chứng
trực tiếp, không chỉ báo cáo tóm tắt.

| Cổng | Thời điểm | Điều kiện qua |
|---|---|---|
| G0 — Sẵn sàng code | Trước khi viết mã GĐ0 | Checklist sẵn sàng code đạt; quyết định mở chặn code đã chốt (mô hình giữ tiền, khung chính sách huỷ/hoàn mặc định, thời hạn hold mặc định); ADR nền đã ghi |
| G1 — Kế hoạch dùng được | Cuối GĐ1 | Cặp đôi thí điểm hoàn thành trọn vòng hồ sơ nhiều lễ → khách → thiệp → RSVP → xếp bàn không cần hỗ trợ tay; riêng tư ngân sách/sổ mừng kiểm thử đạt |
| G2 — Marketplace có thanh khoản | Cuối lõi GĐ2 | Nhà cung cấp thí điểm thật nhận/phản hồi RFQ trong hệ thống; tỷ lệ RFQ có báo giá và thời gian phản hồi đạt ngưỡng mục 4 |
| G3 — Giao dịch khép kín | Cuối lõi GĐ3 = nghiệm thu MVP | Booking thật đi trọn hold → hợp đồng → cọc đối soát → sự kiện → quyết toán → đánh giá; không trùng lịch, không xác nhận bằng ảnh chụp, hoàn tiền/clawback đúng chính sách |
| G4 — Mở rộng địa bàn/danh mục | Sau MVP | Chỉ mở khi địa bàn/danh mục hiện tại giữ được chất lượng lịch/giá và hỗ trợ; mở rộng từng địa bàn × danh mục, không mở toàn quốc cùng lúc |

Quyết định thuộc chủ dự án, không tự động: chốt giá/hoa hồng/cọc, phát hành
production, mở địa bàn/danh mục mới, bật tính phí thuê bao/hoa hồng thật,
xoá dữ liệu. Các quyết định mở và đề xuất mặc định nằm ở
[pricing-and-packages.md](pricing-and-packages.md),
[booking-cancellation-refund-policy.md](booking-cancellation-refund-policy.md)
và [risk-register.md](../06-operations-customers/risk-register.md).

## 3. Tiêu chí nghiệm thu chức năng

Nghiệm thu theo kịch bản đầu-cuối (UAT) với dữ liệu thật của nhà cung cấp/cặp
đôi thí điểm, không chỉ dữ liệu mẫu:

1. **Cặp đôi:** tạo hồ sơ nhiều lễ, mời gia đình theo quyền, nhập khách từ
   Excel có trùng, gửi thiệp link riêng, nhận RSVP từng lễ, xếp bàn theo
   kịch bản, xuất gửi nhà hàng — số liệu khớp nhau xuyên suốt.
2. **Marketplace:** tìm nhà cung cấp theo ngày cưới chỉ hiện nơi còn lịch
   thật; gửi RFQ cho nhiều nhà cung cấp; so sánh báo giá thấy rõ khoản chưa
   gồm; nhà cung cấp chưa xác minh không xuất hiện công khai.
3. **Giao dịch:** chọn báo giá → hold → hợp đồng điện tử → cọc VietQR đối
   soát tự động → booking xác nhận; thử đồng thời hai cặp đôi giữ cùng một
   tài nguyên, chỉ một thành công; hold hết hạn tự nhả; chuyển khoản
   thiếu/sai mã vào hàng đợi chưa khớp, không tự xác nhận.
4. **Thay đổi/huỷ:** đổi ngày kiểm tra lại toàn bộ tài nguyên và ký phụ lục
   trước khi nhả ngày cũ; huỷ tính hoàn theo bậc, tách chi phí đã phát sinh,
   clawback hoa hồng; nhà cung cấp huỷ kích hoạt luồng hoàn/tìm thay thế.
5. **Nhà cung cấp:** nhận lead vào CRM, báo giá có phiên bản, phân công ekip
   không trùng lịch, ghi phát sinh tại sự kiện có xác nhận, quyết toán và
   thanh lý, xem báo cáo lead/doanh thu cơ bản.
6. **Nền tảng:** xác minh/kiểm duyệt nhà cung cấp, xử lý tranh chấp bằng hồ
   sơ bằng chứng, đối soát kỳ/chi trả, audit truy vết được mọi can thiệp
   giá/lịch/tiền.

## 4. Tiêu chí nghiệm thu phi chức năng và vận hành

- **Đúng đắn:** 0 sự cố trùng lịch tài nguyên và 0 xác nhận thanh toán trùng
  trong kiểm thử đồng thời/webhook lặp; đối soát khớp mã + số tiền, giao
  dịch chưa khớp không tự biến mất.
- **Riêng tư/phân quyền:** kiểm thử IDOR theo ma trận RBAC đạt; khách mời
  không thấy lễ khác/danh sách khách/sổ mừng; gia đình không thấy ngân sách
  khi chưa được cấp; xuất dữ liệu hàng loạt có audit.
- **Hiệu năng/khả dụng:** trang nhà cung cấp/danh mục/thiệp SSR mở nhanh trên
  mạng di động; tìm kiếm theo ngày và kiểm tra lịch trống trong ngân sách
  hiệu năng ở
  [nonfunctional-requirements.md](../05-quality-process/nonfunctional-requirements.md);
  check-in khách dùng được khi mạng yếu.
- **Vận hành:** sao lưu/khôi phục đã diễn tập, cảnh báo đối soát kẹt/hold
  không giải phóng hoạt động, runbook sự cố ngày cưới có người trực — xem
  [deployment-and-operations.md](../06-operations-customers/deployment-and-operations.md),
  [observability-and-slo.md](../06-operations-customers/observability-and-slo.md).
- **Thanh khoản thí điểm (ngưỡng đề xuất, quyết định mở cần chủ dự án
  chốt):** tỷ lệ RFQ nhận được ít nhất một báo giá, thời gian phản hồi trung
  vị của nhà cung cấp, tỷ lệ báo giá → cọc, và số booking hoàn tất trọn vòng
  trong kỳ thí điểm. Không đạt ngưỡng thì sửa vận hành/onboarding trước khi
  mở rộng, không bù bằng quảng cáo.

## 5. Điều kiện không nghiệm thu (chặn phát hành)

- Còn đường xác nhận đã thu tiền bằng ảnh chụp màn hình hoặc sửa trực tiếp
  báo giá/hợp đồng đã duyệt.
- Trùng lịch tài nguyên tái hiện được, hoặc hold không tự giải phóng.
- Lộ dữ liệu chéo tenant, lộ sổ mừng/ngân sách cho vai không có quyền, link
  thiệp đoán được hoặc không thu hồi được.
- Hoàn tiền/clawback tính sai so với điều khoản hợp đồng trong test case
  chuẩn.
- Chưa có sao lưu/khôi phục và người trực sự cố cho ngày cưới thật đầu tiên.
