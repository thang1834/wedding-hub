# Quy Tắc Phát Hành Ứng Dụng — Wedding Hub

> Web/PWA Nuxt 4 là bề mặt chính v1.0.0 (#12); Tauri desktop/mobile và ứng
> dụng di động (#101) ở giai đoạn sau dùng chung API. Liên quan:
> [deployment-and-operations.md](deployment-and-operations.md),
> [frontend-requirements.md](../02-design-frontend/frontend-requirements.md),
> [git-and-review-rules.md](../05-quality-process/git-and-review-rules.md).

## 1. Nguyên tắc

- Một lõi API, nhiều bề mặt: web/PWA, desktop Tauri, mobile sau này không
  sao chép logic tiền/lịch/quyền ở client.
- Phiên bản bắt đầu **1.0.0** cho sản phẩm mới; không thừa hưởng số phiên
  bản của dự án khác.
- Phát hành không làm mất việc đang dở của cặp đôi/vendor: nháp báo giá,
  RSVP, chọn ảnh, check-in ngoại tuyến đồng bộ an toàn sau cập nhật.
- Không ép nâng cấp giữa ngày cưới/sự kiện đang diễn ra trừ lỗi bảo mật/tiền
  nghiêm trọng có thông báo rõ.

## 2. Đánh số phiên bản và kênh

| Kênh | Đánh số | Ghi chú |
|---|---|---|
| Web/PWA | Thẻ phát hành `vMAJOR.MINOR.PATCH` từ `v1.0.0` | Triển khai liên tục theo đợt, ghi chú phát hành |
| API | `/api/v1/...`, tương thích ngược trong cùng major | Thay đổi phá vỡ tăng major API |
| Desktop Tauri (sau) | Cùng số sản phẩm, kênh ổn định/thử nghiệm | Ký số bản cài đặt |
| Mobile (sau) | Cùng số sản phẩm + build number tăng dần | Qua kiểm duyệt store |

Tăng MINOR cho tính năng mới tương thích, PATCH cho sửa lỗi, MAJOR cho thay
đổi phá vỡ trải nghiệm/API. Ghi chú phát hành tiếng Việt theo số tính năng
catalog.

## 3. Web/PWA

- Trang công khai/storefront/danh mục SSR, cache có kiểm soát; sau phát hành
  kiểm tra bản thật trên trình duyệt sạch và bản đã cache để tránh "chưa
  thấy thay đổi" do cache cũ.
- PWA cập nhật nền, nhắc tải lại khi có bản mới; không tự tải lại giữa lúc
  đang nhập khách/xếp bàn/ghi phát sinh.
- Trang thiệp/RSVP/gallery token nhẹ, tương thích trình duyệt trong
  Zalo/Messenger, không bắt cài ứng dụng để RSVP.
- Cờ tính năng cho tính năng tăng trưởng/AI/quảng cáo; tắt cờ không tắt
  kiểm tra quyền/tiền/lịch.

## 4. Desktop/mobile về sau

- Tauri dùng chung giao diện/API client với web khi khả thi; khác biệt nền
  tảng (file hệ thống, máy in, camera QR, push) tách lớp mỏng.
- Ký số: chứng chỉ phát hành giữ trong secret manager/CI bảo mật, không nằm
  trong repo; bản chưa ký chỉ dùng kiểm thử nội bộ.
- Tự cập nhật: kiểm tra bản mới, tải nền, cài khi người dùng đồng ý hoặc
  khởi động lại; giữ khả năng quay lui bản trước khi cập nhật lỗi.
- Store iOS/Android: nội dung giới thiệu, ảnh chụp, quyền riêng tư khai đúng
  dữ liệu thu thập; không hứa tính năng chưa qua cổng giai đoạn.
- Push/QR check-in/lịch ekip hiện trường kiểm thử trên thiết bị thật, mạng
  yếu, ngoại tuyến đồng bộ sau (#29, #101).

*Quyết định mở — cần chủ dự án chốt:* thời điểm làm desktop/mobile, tài
khoản nhà phát triển store, chứng chỉ ký số.

## 5. Tương thích API ngược

- Client cũ trong thời hạn hỗ trợ đề xuất 6 tháng vẫn đọc/ghi được luồng cốt
  lõi; trường mới thêm dạng tùy chọn, không đổi ý nghĩa trường cũ.
- Máy chủ từ chối client quá cũ bằng thông báo nâng cấp rõ ràng, không lỗi
  khó hiểu; ép nâng cấp chỉ khi bảo mật/tiền hoặc API hết hỗ trợ.
- Thay đổi trạng thái booking/tiền phải tương thích cách client cũ hiển thị
  hoặc tăng major API kèm kế hoạch chuyển đổi.

## 6. Quay lui bản lỗi

Theo [deployment-and-operations.md](deployment-and-operations.md) mục 5:
quay lui web/API về thẻ trước, tắt cờ tính năng lỗi, mobile/desktop phát
hành bản sửa nhanh; dữ liệu đã ghi bởi bản lỗi đối soát bằng bút toán/phụ
lục, không sửa lịch sử im lặng.

## 7. Checklist phát hành

- [ ] CI đầy đủ xanh trên commit phát hành, thẻ phiên bản + ghi chú tiếng Việt.
- [ ] Kiểm tra khói: đăng nhập, storefront, thiệp/RSVP token, hold thử,
  đối soát double, gallery.
- [ ] Cache/CDN/PWA cập nhật đúng; kiểm tra trình duyệt sạch và bản cũ.
- [ ] Sao lưu trước phát hành có migration/tiền/lịch; kế hoạch quay lui rõ.
- [ ] Thông báo vendor/cặp đôi nếu thay đổi vận hành; tránh cuối tuần/ngày
  đẹp cao điểm cho bản lớn.
- [ ] Theo dõi metric lỗi/đối soát/thông báo sau phát hành theo
  [observability-and-slo.md](observability-and-slo.md).
