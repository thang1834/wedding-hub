# ADR-0009: Web-First PWA, Ứng Dụng Di Động Sau

- Trạng thái: Accepted
- Ngày: 2026-12-17

## Bối cảnh (Context)

Cặp đôi và khách mời đến chủ yếu qua link Zalo/Messenger/Facebook: thiệp/RSVP
phải mở ngay không cài app, không đăng ký. Nhà cung cấp cần quản trị trên máy
tính (lịch, báo giá, tồn kho, BEO) và thao tác hiện trường bằng điện thoại
(check-in QR, phân công ekip, phát sinh tại tiệc). Đội nhỏ không nuôi nổi đồng
thời web + iOS + Android + desktop ở giai đoạn đầu; đối thủ Việt Nam nhiều bên
app-first nhưng vòng giao dịch hai phía mới là khoảng trống, không phải kênh
phân phối app.

## Quyết định (Decision)

- Web-first: Nuxt 4 PWA responsive là sản phẩm chính cho cặp đôi, khách mời,
  nhà cung cấp và quản trị; cài được lên màn hình chính, thông báo đẩy web khi
  trình duyệt hỗ trợ, dùng được các luồng ngày cưới khi mạng yếu (danh sách đón
  khách, check-in QR xếp hàng đồng bộ lại có kiểm soát xung đột — tính năng 29).
- Trang công khai SSR cho SEO (ADR-0010); thiệp/RSVP khách mời không cần tài
  khoản, qua token link riêng (ADR-0007).
- API backend là hợp đồng dùng chung; ứng dụng di động (dự kiến Tauri 2, hoặc
  phương án thay thế nếu spike không đạt) và desktop làm ở GĐ5 (tính năng 101)
  khi có nhu cầu đã chứng minh: push tin cậy, QR hiện trường, lịch ekip offline.
  Không xây tính năng chỉ có trên mobile trước khi web tương đương ổn định.
- Mọi tính năng mới phải chạy trên web trước; mobile chỉ là vỏ trải nghiệm tốt
  hơn trên cùng API, không fork nghiệp vụ.

## Hệ quả (Consequences)

- Một codebase frontend, phát hành tức thì không qua duyệt store; chi phí bảo
  trì thấp, tập trung vào vòng giao dịch.
- PWA trên iOS có giới hạn push/cài đặt; luồng quan trọng vẫn phải có email/
  trong ứng dụng, Zalo OA/SMS bổ sung sau (tính năng 10, 103).
- Offline PWA phức tạp: chỉ cam kết offline cho luồng hiện trường đã liệt kê,
  dữ liệu tiền/lịch luôn cần máy chủ xác nhận.

## Phương án đã cân nhắc (Alternatives)

- App mobile native ngay từ đầu: trải nghiệm tốt nhưng nhân ba bề mặt, chậm vòng
  lặp sản phẩm, khách mời vẫn cần web thiệp.
- Chỉ web desktop cho nhà cung cấp + app cho cặp đôi: tách trải nghiệm, nhân bản
  nghiệp vụ, không hợp đội nhỏ.
- WebView bọc website thành app store ngay: có mặt trên store nhưng trải nghiệm
  kém, rủi ro duyệt; hoãn tới khi có giá trị native rõ.
