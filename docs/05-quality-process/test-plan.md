# Kế Hoạch Kiểm Thử — Wedding Hub

> Thiết kế đích v1.0.0. Case nghiệp vụ cốt lõi ở [test-cases.md](test-cases.md),
> kiểm thử bảo mật ở [security-testing-plan.md](../04-security-privacy/security-testing-plan.md),
> tiêu chí nghiệm thu ở [mvp-acceptance-criteria.md](../01-product/mvp-acceptance-criteria.md).

## 1. Chiến lược

- **Kim tự tháp kiểm thử:** nhiều test đơn vị miền (tính tiền hoàn, buffer
  lịch, bậc hoa hồng), test tích hợp API + PostgreSQL/Redis thật trong
  container, ít E2E trình duyệt cho luồng vàng, kiểm thử thủ công khám phá
  cho trải nghiệm ngày cưới/mạng yếu.
- Ưu tiên bất biến không được sai: không trùng lịch tài nguyên, không cộng
  tiền hai lần, không lộ dữ liệu chéo tenant/gia đình/khách, không mất file
  ảnh gốc, không tính sai bàn bảo đảm/hoa hồng.
- Mỗi tính năng catalog có test tương ứng trước khi đóng issue; tính năng
  tiền/lịch/quyền bắt buộc test âm (từ chối) và test đua đồng thời.
- Test phải chạy lặp lại được, không phụ thuộc ngày/giờ thật của máy CI:
  đồng hồ giả lập được (clock injection) cho hold hết hạn, hạn cọc, bậc
  hoàn tiền, hết hạn gallery/coupon.

## 2. Cấp độ kiểm thử

| Cấp | Phạm vi | Công cụ dự kiến |
|---|---|---|
| Đơn vị | Hàm miền Rust: giá, hoàn tiền, buffer, trạng thái, coupon; composable Vue | `cargo test`, Vitest |
| Tích hợp | API Axum + PostgreSQL + Redis + object storage giả lập; migration từ đầu | Test container/local stack |
| Hợp đồng API | Schema request/response, mã lỗi, tương thích ngược app cũ | Snapshot schema + test hợp đồng |
| E2E | Luồng vàng theo giai đoạn trên trình duyệt thật | Playwright |
| Hiệu năng/tải | Tìm kiếm, RSVP hàng loạt, đối soát, gallery | Kịch bản tải riêng, mục 6 |
| Bảo mật | IDOR, token, webhook, upload, rate limit | [security-testing-plan](../04-security-privacy/security-testing-plan.md) |
| Khả dụng/thiết bị | Điện thoại phổ thông, mạng yếu, TV/trình duyệt cũ cho trang thiệp | Kiểm thử thủ công theo ma trận [nonfunctional-requirements](nonfunctional-requirements.md) |
| Diễn tập vận hành | Sao lưu/khôi phục, quay lui, hàng đợi đối soát tồn đọng | Theo [deployment](../06-operations-customers/deployment-and-operations.md) |

## 3. Môi trường

| Môi trường | Mục đích | Dữ liệu |
|---|---|---|
| Local | Phát triển, test đơn vị/tích hợp | Seed demo #14 |
| CI | Cổng merge theo [git-and-review-rules](git-and-review-rules.md) | Dữ liệu giả sinh trong test |
| Staging | E2E, nghiệm thu, diễn tập phát hành | Dữ liệu giả giống thật về quy mô, không dữ liệu khách thật |
| Production | Vận hành thật | Dữ liệu thật, không kiểm thử xâm nhập/tải phá hoại |

Biến môi trường thiếu làm backend fail-fast (#1) cũng là một test: khởi
động thiếu từng biến bắt buộc phải dừng với thông báo rõ tên biến.

## 4. Dữ liệu kiểm thử

- Bộ seed demo gồm: hai tổ chức nhà cung cấp (studio + nhà hàng), chi nhánh,
  nhân sự/freelancer, một hồ sơ cưới nhiều lễ, khách theo hộ, gói/bảng giá,
  lịch tài nguyên ngày đẹp, booking ở từng trạng thái. Dữ liệu hư cấu hoàn
  toàn, tên/SĐT/ảnh không lấy từ khách thật.
- Dữ liệu biên: ngày cưới trùng ngày đẹp nhiều booking, váy buffer giặt,
  sảnh chia khu, khách ăn chay/dị ứng/trẻ em, chuyển khoản thiếu/thừa/sai mã,
  coupon hết lượt, gallery hết hạn.
- Mỗi test tự tạo dữ liệu phạm vi riêng hoặc dùng transaction rollback;
  không phụ thuộc thứ tự chạy, không dùng chung tài khoản quản trị thật.

## 5. Test doubles cho thanh toán, lịch, tích hợp

- **Ngân hàng/VietQR:** máy chủ giả lập webhook biến động số dư: gửi đúng,
  trùng, đảo thứ tự, sai chữ ký, thiếu/thừa/sai mã, chậm. Không dùng tài
  khoản ngân hàng thật trong CI.
- **Cổng thanh toán/hóa đơn/chữ ký số** (khi tích hợp): sandbox của nhà cung
  cấp + double ghi lại yêu cầu để kiểm tra idempotency và nội dung chứng từ.
- **Email/SMS/Zalo:** hộp thư giả lập, kiểm tra mẫu thông báo, không gửi
  thật; test thất bại gửi → hàng đợi thử lại và cảnh báo.
- **Object storage:** bản giả lập S3 trong CI; staging dùng bucket riêng,
  kiểm tra URL ký hết hạn và sinh biến thể ảnh.
- **Đồng hồ:** thời gian điều khiển được cho hold, hạn thanh toán, bậc hoàn,
  hết hạn token/coupon/gallery, nhắc việc.
- **Bản đồ/địa chỉ:** double cho geocoding; trang thiệp vẫn hiển thị địa chỉ
  chữ khi dịch vụ bản đồ lỗi.

## 6. Hiệu năng và tải mùa cưới

Tải đỉnh theo ngày đẹp/cuối tuần và mùa cưới, không đều theo tháng. Kịch
bản tải tối thiểu trước GĐ2/GĐ3:

- Tìm kiếm/lọc nhà cung cấp theo địa bàn + ngày (#37) giờ cao điểm tối.
- Gửi thiệp/RSVP hàng loạt: nhiều hộ mở link cùng lúc sau khi cặp đôi gửi
  Zalo; RSVP ghi đồng thời không mất cập nhật.
- Giữ lịch/đặt lịch ngày đẹp: nhiều cặp đôi tranh một sảnh/photographer.
- Webhook đối soát dồn dập cuối ngày; hàng đợi chưa khớp xử lý không chặn API.
- Gallery chọn ảnh: tải thumbnail nhiều, tải file gốc có giới hạn băng thông.
- Check-in khách ngày cưới mạng yếu: danh sách tải trước, quét ngoại tuyến,
  đồng bộ sau không trùng.

Ngưỡng số cụ thể ở [nonfunctional-requirements.md](nonfunctional-requirements.md);
kết quả tải ghi kèm cấu hình máy chủ, không báo số trần không ngữ cảnh.

## 7. Cổng theo giai đoạn

| Giai đoạn | Cổng kiểm thử trước khi coi là xong |
|---|---|
| GĐ0 #1–14 | Xác thực/phiên/thu hồi, RBAC chéo tenant, upload an toàn, audit, CI tài liệu + code |
| GĐ1 #15–34 | Hồ sơ nhiều lễ, quyền gia đình ẩn ngân sách/sổ mừng, nhập khách trùng, RSVP token theo lễ, sơ đồ bàn, export |
| GĐ2 #35–52 | Tìm kiếm/lọc, RFQ chống spam, so sánh báo giá, coupon giới hạn, đánh giá chỉ sau booking, kiểm duyệt |
| GĐ3 #53–72 | Đua trùng lịch, hold hết hạn, báo giá/hợp đồng phiên bản, VietQR đối soát trùng/sai, hoàn bậc + clawback, tranh chấp |
| GĐ4 #73–94 | CRM/phân công ekip, lương/hoa hồng đảo ngược, tồn kho váy buffer giặt, gallery/proofing, BEO/bàn bảo đảm, nhập Excel |
| GĐ5 #95–112 | Giới hạn gói thuê bao, attribution đối tác, API/webhook ký + rate limit, AI không bịa giá/lịch, mobile/PWA |

Không mở giai đoạn thanh toán thật khi cổng GĐ3 chưa xanh trên staging với
double ngân hàng và diễn tập đối soát thủ công.

## 8. Kiểm thử hồi quy và flake

- Lỗi production/tranh chấp thật → thêm case hồi quy vào
  [test-cases.md](test-cases.md) trước hoặc cùng PR sửa.
- Test flake ghi issue, xác định nguyên nhân (thời gian, thứ tự, mạng,
  runner), không tắt test im lặng. Tắt tạm cần chủ dự án duyệt + hạn bật lại.
- Báo cáo CI ghi commit, run, số test chạy/bỏ qua; test bỏ qua phải có lý do
  trong code/issue, đặc biệt test tiền/lịch/quyền không được bỏ qua ở cổng
  phát hành.

## 9. Nghiệm thu thủ công

Mỗi giai đoạn có kịch bản nghiệm thu theo vai: cặp đôi, gia đình, khách
mời, sale, chủ studio, quản lý nhà hàng, freelancer, hỗ trợ nền tảng.
Kịch bản gồm cả đường lỗi: hết lịch ngày đẹp, chuyển khoản sai mã, khách
RSVP đổi ý, váy hư hỏng khi trả, số bàn giảm dưới bảo đảm, nhân sự hủy ca
sát ngày. Kết quả nghiệm thu ghi vào issue tính năng, không chỉ nói miệng.

## 10. Quyết định mở

- *Quyết định mở — cần chủ dự án chốt:* ngưỡng bao phủ test bắt buộc; thiết
  bị/trình duyệt thật đưa vào ma trận nghiệm thu; ngân sách kiểm thử tải và
  pentest trước GĐ3; ai ký nghiệm thu từng giai đoạn (xem RACI ở
  [coding-readiness-checklist.md](coding-readiness-checklist.md)).
