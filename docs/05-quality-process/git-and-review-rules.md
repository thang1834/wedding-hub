# Quy Tắc Git, Pull Request Và Review — Wedding Hub

> Áp dụng từ v1.0.0. Issue lấy từ
> [feature-catalog.md](../01-product/feature-catalog.md) (112 tính năng,
> GĐ0 #1–14, GĐ1 #15–34, GĐ2 #35–52, GĐ3 #53–72, GĐ4 #73–94, GĐ5 #95–112).
> Quy ước đặt tên/commit: [conventions.md](conventions.md). Cổng kiểm thử:
> [test-plan.md](test-plan.md).

## 1. Nguyên tắc

1. `main` luôn ở trạng thái phát hành được: CI xanh, migration chạy được,
   tài liệu khớp code.
2. **Không merge khi CI đỏ.** Kể cả lỗi "không liên quan" phải được xác minh
   là flake có bằng chứng, ghi issue theo dõi, và chủ dự án quyết định nếu
   muốn merge vượt đỏ. Không ai tự ý merge đỏ im lặng.
3. Mỗi PR một mục đích rõ ràng, gắn số tính năng catalog hoặc issue lỗi.
4. Thay đổi hành vi đi kèm test + cập nhật tài liệu trong cùng PR.
5. Xóa dữ liệu, xóa tính năng, đổi chính sách tiền/hủy là thay đổi cần chủ
   dự án duyệt riêng, không gói lén trong PR kỹ thuật.

## 2. Issue và Project

- Mỗi tính năng catalog là một issue: tiêu đề `55 · Chống trùng lịch nguyên
  tử cho người, sảnh, phòng, váy, xe, thiết bị kèm buffer`, nhãn
  `giai-doan-0`…`giai-doan-5`, `uu-tien-p0/p1/p2`, `nhom-<slug>`.
- Issue lỗi (bug) ghi: môi trường, bước tái hiện, kết quả mong đợi/thực tế,
  phạm vi ảnh hưởng (tenant, tiền, lịch), bằng chứng đã che dữ liệu nhạy cảm.
- Project board hiển thị toàn bộ 112 tính năng từ đầu (view Tính năng),
  thêm view Giai đoạn/Nhóm/Bug; cột Nhóm/Giai đoạn/Ưu tiên/Status dùng badge
  màu, tiêu đề mô tả đầy đủ không chỉ mã số.
- Tính năng chỉ đóng khi: code merge, test tương ứng trong
  [test-plan.md](test-plan.md)/[test-cases.md](test-cases.md) xanh, tài liệu
  liên quan cập nhật, board đồng bộ. Lỗi tái diễn bình luận vào issue cũ,
  không mở issue trùng.
- Quyết định kiến trúc/chính sách lớn ghi [ADR](../adr/README.md), liên kết
  từ issue/PR; quyết định mở trong tài liệu được chốt thì cập nhật tài liệu
  và ADR trong cùng đợt.

## 3. Nhánh

| Loại | Mẫu tên | Ví dụ |
|---|---|---|
| Tính năng | `feat/<so>-<slug-tieng-anh>` | `feat/55-resource-overlap-guard` |
| Sửa lỗi | `fix/<issue>-<slug>` | `fix/210-hold-expiry-race` |
| Tài liệu | `docs/<slug>` | `docs/rbac-matrix` |
| Hạ tầng/CI | `chore/<slug>` | `chore/ci-link-check` |
| Nóng production | `hotfix/<issue>-<slug>` | `hotfix/301-reconciliation-duplicate` |

Nhánh ngắn hạn, rebase/cập nhật từ `main` trước khi xin review nếu `main`
đã đổi phần liên quan. Không commit trực tiếp lên `main` trừ tài liệu khẩn
được chủ dự án cho phép và vẫn qua kiểm tra liên kết.

## 4. Commit

- Conventional Commits tiếng Anh, kèm số tính năng/issue:
  `feat(booking): reject overlapping resource reservations (#55)`,
  `fix(payment): make webhook reconciliation idempotent (#62)`,
  `docs(security): add token link rules (#22)`.
- Commit nhỏ, một ý, build được; không commit file sinh tự động không cần
  thiết, bí mật, dữ liệu thật, ảnh khách, file Excel khách mời.
- Không sửa lịch sử đã chia sẻ (force-push) trên nhánh người khác đang review.

## 5. Pull request

Nội dung PR tối thiểu:

- Tính năng/issue liên quan (`#55`), giai đoạn, mô tả thay đổi và lý do.
- Ảnh/chụp màn hình hoặc video ngắn cho thay đổi giao diện; liên kết bản
  xem trước nếu có.
- Test đã chạy: lệnh + kết quả; test chưa chạy được ghi rõ lý do và rủi ro.
- Ảnh hưởng dữ liệu: migration mới, backfill, thay đổi quyền/RBAC, thay đổi
  chính sách tiền/lịch, tương thích API ngược.
- Tài liệu đã cập nhật hoặc lý do không cần cập nhật.
- Rủi ro và cách quay lui nếu thay đổi chạm thanh toán, lịch, migration.

PR lớn hơn khoảng 800 dòng thay đổi logic nên tách; PR migration + tính
năng lớn tách bước mở rộng/thu hẹp theo mục 7.

## 6. CI và cổng merge

CI chạy theo vùng thay đổi cho PR thường, kiểm tra đầy đủ trước phát hành:

| Cổng | Nội dung |
|---|---|
| Tài liệu | Liên kết nội bộ không gãy, markdown lint cơ bản |
| Backend Rust | `cargo fmt --check`, clippy, test đơn vị/tích hợp, test migration từ đầu |
| Frontend Nuxt | Lint, typecheck, test đơn vị, kiểm tra khóa locale |
| Bảo mật | Quét bí mật, quét dependency, test quyền/IDOR của endpoint đổi |
| E2E chọn lọc | Luồng vàng của giai đoạn hiện tại (mục test-plan) |

- Chỉ báo "CI xanh" khi run đã kết thúc trên đúng commit đầu PR; run đang
  chạy/xếp hàng không phải xanh. Báo cáo ghi commit + kết quả run.
- Flake: chạy lại một lần để xác nhận, ghi issue flake kèm log; flake tái
  diễn phải sửa gốc, không tăng số lần chạy lại vô hạn.
- Review tối thiểu một người khác tác giả cho code; thay đổi tiền, quyền,
  migration, chính sách hủy/hoàn cần thêm người rà soát miền tương ứng hoặc
  chủ dự án. *Quyết định mở — cần chủ dự án chốt:* số reviewer bắt buộc theo
  loại thay đổi khi đội còn nhỏ.

## 7. Migration và dữ liệu

- Migration sqlx đánh số tăng dần, không sửa migration đã phát hành/đã chạy
  ở môi trường dùng chung (**migration freeze**); sửa sai bằng migration mới.
- Thay đổi phá vỡ (xóa/đổi cột, đổi ý nghĩa trạng thái) đi theo mở rộng →
  chuyển dữ liệu → thu hẹp qua nhiều bản phát hành, có kế hoạch quay lui ở
  [deployment-and-operations.md](../06-operations-customers/deployment-and-operations.md).
- Backfill dữ liệu tiền/lịch phải idempotent, chạy thử trên bản sao, đối
  chiếu số dòng/tổng tiền trước-sau, ghi vào PR.
- Không chạy script sửa dữ liệu production bằng tay ngoài quy trình phát
  hành; trường hợp khẩn có biên bản, sao lưu trước, audit sau.

## 8. Checklist review

### Backend

- [ ] Phạm vi tenant/hồ sơ cưới trong mọi truy vấn; quyền `resource:action` khai báo.
- [ ] Tiền số nguyên đồng, thời gian UTC + buffer, trạng thái qua máy trạng thái.
- [ ] Giao dịch nguyên tử cho lịch/tiền/coupon; idempotency cho webhook/thử lại.
- [ ] Không sửa lịch sử: phiên bản/phụ lục/bút toán đảo thay vì update phá vỡ.
- [ ] Audit cho hành động nhạy cảm; log không chứa bí mật/dữ liệu nhạy cảm.
- [ ] Test cho phép/từ chối/chéo phạm vi và test đua khi chạm lịch/tiền.

### Frontend

- [ ] Chuỗi tiếng Việt qua locale, định dạng tiền/ngày vi-VN, ngày âm hiển thị đúng.
- [ ] Ẩn/hiện theo quyền chỉ là trải nghiệm; lỗi quyền từ API hiển thị rõ.
- [ ] Trạng thái tải/rỗng/lỗi/hết hạn token có thiết kế; dùng được trên điện
  thoại phổ thông và mạng yếu (khách mời, ekip hiện trường).
- [ ] Không lộ ngân sách/sổ mừng/SĐT khách ở màn hình gia đình/khách mời.
- [ ] Ảnh chụp PR khớp bản xem trước; kiểm tra cache khi báo "chưa thấy thay đổi".

### Tài liệu/chính sách

- [ ] Liên kết nội bộ đúng, số tính năng catalog đúng, quyết định mở ghi đúng cụm.
- [ ] Chính sách tiền/hủy/riêng tư khớp [booking-cancellation-refund-policy](../01-product/booking-cancellation-refund-policy.md)
  và [privacy-and-compliance](../04-security-privacy/privacy-and-compliance.md).

## 9. Phát hành và quay lui

- Phát hành theo [deployment-and-operations.md](../06-operations-customers/deployment-and-operations.md)
  và [app-release-rules.md](../06-operations-customers/app-release-rules.md);
  chỉ phát hành từ `main` xanh đầy đủ, gắn thẻ phiên bản bắt đầu `v1.0.0`.
- Hotfix production: nhánh từ thẻ đang chạy, PR rút gọn nhưng vẫn CI + review,
  sau đó hợp nhất ngược về `main`.
- Không tự phát hành production, bật thanh toán thật, hay xóa nhánh/dữ liệu
  khi chưa có ý kiến chủ dự án. *Quyết định mở — cần chủ dự án chốt:* ai có
  quyền bấm phát hành production ở từng giai đoạn.
