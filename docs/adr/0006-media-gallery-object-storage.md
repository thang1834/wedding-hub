# ADR-0006: Media/Gallery Trên Object Storage S3-Compatible

- Trạng thái: Accepted
- Ngày: 2026-12-17

## Bối cảnh (Context)

Media là lõi trải nghiệm cưới: portfolio nhà cung cấp, ảnh thiệp/website cưới,
album khách mời qua QR, và đặc biệt gallery studio — file gốc/RAW lớn, chọn ảnh,
proofing/retouch nhiều vòng, giao file có thời hạn, bán thêm ảnh in/album. Ảnh
cưới là dữ liệu cá nhân nhạy cảm; link gallery rò rỉ gây hại thật. Lưu file trên
đĩa máy chủ API không mở rộng được và khó sao lưu/CDN.

## Quyết định (Decision)

- Mọi media lưu trên object storage S3-compatible; database chỉ giữ metadata
  (chủ sở hữu, tổ chức/hồ sơ cưới, loại, kích thước, checksum, trạng thái,
  thời hạn lưu). Upload trực tiếp từ trình duyệt bằng URL ký trước (presigned),
  kiểm tra loại/kích thước file trước và sau upload; job nền tạo biến thể
  thumbnail/preview/watermark.
- Truy cập file riêng tư qua signed URL ngắn hạn cấp sau kiểm tra quyền
  (ADR-0007); không có URL công khai đoán được cho gallery khách, hợp đồng, giấy
  tờ. Ảnh portfolio/thiệp công khai đi qua CDN với biến thể đã tối ưu.
- Gallery studio là miền nghiệp vụ riêng: album theo booking, chọn ảnh in,
  bình luận/annotation từng ảnh, vòng retouch có phiên bản, duyệt cuối có dấu
  thời gian, quyền tải file gốc theo gói, hạn giao/hạn lưu rõ trong hợp đồng
  (tính năng 82–84). Ingest thẻ nhớ có checksum và nhật ký sao lưu.
- Album khách mời qua QR: khách tải ảnh không cần tài khoản bằng token có hạn,
  cặp đôi duyệt trước khi hiển thị (tính năng 30); giới hạn dung lượng/tốc độ
  chống spam.
- Lưu trữ có hạn (retention): mỗi loại media có chính sách giữ/xóa (file gốc
  studio, gallery, album khách, giấy tờ), nhắc trước khi xóa, xóa thật khỏi
  storage kèm audit; quyền yêu cầu xóa ảnh của cặp đôi được tôn trọng, kể cả
  rút đồng ý dùng ảnh quảng cáo.

## Hệ quả (Consequences)

- Chi phí storage/băng thông tăng theo gallery RAW; cần giới hạn theo gói thuê
  bao và biến thể nén cho xem trước, chỉ tải gốc khi có quyền.
- Signed URL hết hạn làm link chia sẻ "chết" đúng thiết kế; giao diện phải cấp
  lại link dễ dàng cho người có quyền và giải thích cho khách.
- Thời hạn lưu mặc định từng loại media và giá lưu trữ dài hạn là quyết định mở
  — cần chủ dự án chốt cùng gói thuê bao nhà cung cấp.

## Phương án đã cân nhắc (Alternatives)

- Lưu file trên đĩa VPS/đĩa gắn kèm: rẻ lúc đầu, khó sao lưu/mở rộng/CDN, rủi ro
  mất file cưới không chấp nhận được.
- Chỉ lưu link Google Drive của studio: không kiểm soát quyền/hạn/watermark,
  proofing không gắn booking; chỉ là tích hợp phụ nếu khách yêu cầu.
- Dùng dịch vụ gallery bên ngoài nhúng vào: nhanh nhưng dữ liệu khách và doanh
  thu bán ảnh nằm ngoài nền tảng, license/chi phí dài hạn khó kiểm soát.
