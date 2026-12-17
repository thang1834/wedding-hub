# Quy Tắc Cơ Sở Dữ Liệu — Wedding Hub

> Phiên bản 1.0.0 · PostgreSQL + migration sqlx. Mô hình:
> [data-model](data-model.md); backend: [backend-rules](backend-rules.md);
> kiến trúc: [architecture](architecture.md).

## 1. Nguyên tắc chung

- PostgreSQL là nguồn sự thật cho lịch, tiền, trạng thái; ràng buộc CSDL là
  lớp bảo vệ cuối cùng, không chỉ kiểm tra ở ứng dụng.
- Mọi bảng nghiệp vụ nhà cung cấp mang `organization_id`; mọi bảng kế hoạch
  cặp đôi mang `wedding_project_id`. Bảng không có khóa phạm vi phải giải
  trình được là dữ liệu nền tảng/danh mục dùng chung.
- Không sửa dữ liệu tiền/lịch trực tiếp bằng tay trên production; sửa sai qua
  use case điều chỉnh/bút toán đảo có audit.

## 2. Đặt tên

- Bảng snake_case số nhiều (`resource_reservations`), cột snake_case, khóa
  chính `id`, khóa ngoại `<entity>_id`, chỉ mục `idx_<table>_<columns>`,
  duy nhất `uq_<table>_<columns>`, kiểm tra `ck_<table>_<rule>`, exclusion
  `ex_<table>_<rule>`.
- Cột tiền hậu tố `_vnd` (`total_vnd`), tỷ lệ hậu tố `_bp` (basis point),
  thời điểm hậu tố `_at`, ngày hậu tố `_date` hoặc tên rõ nghĩa
  (`event_date`), cờ boolean tiền tố `is_`/`has_`.
- Trạng thái cột tên `<aspect>_status` khi tách khía cạnh
  (`commercial_status`, `payment_status`), giá trị snake_case trong danh
  sách đóng có `CHECK`.

## 3. Khóa chính, khóa ngoại, quan hệ

- Khóa chính `uuid` cho bảng nghiệp vụ; bảng danh mục ổn định có thể thêm
  `slug`/`code` duy nhất làm khóa tự nhiên phụ.
- Khóa ngoại khai báo tường minh, `ON DELETE RESTRICT` mặc định cho dữ liệu
  nghiệp vụ/tiền; `CASCADE` chỉ cho bảng con thuần túy thuộc sở hữu cha và
  không có ý nghĩa độc lập (dòng báo giá theo phiên bản, biến thể file).
- Quan hệ nhiều-nhiều qua bảng nối có trường riêng khi cần (thành viên, lễ
  được mời, hạng mục combo), không dùng mảng id trong cột cho quan hệ nghiệp vụ.
- JSONB chỉ cho dữ liệu bán cấu trúc thật sự (cấu hình mẫu, snapshot điều
  khoản, payload webhook gốc, thuộc tính lọc theo danh mục); trường cần lọc/
  sắp xếp/ràng buộc thường xuyên phải là cột thật có chỉ mục.

## 4. Trường kiểm toán và xóa mềm

- Mọi bảng nghiệp vụ: `created_at timestamptz not null`, `updated_at`,
  `created_by uuid`, `updated_by uuid`. Trigger hoặc tầng repository cập
  nhật `updated_at` nhất quán.
- Xóa mềm `deleted_at`, `deleted_by` cho dữ liệu người dùng quản lý (khách,
  gói, tài nguyên, mẫu). Truy vấn nghiệp vụ mặc định loại bản ghi đã xóa mềm;
  duy nhất theo phạm vi dùng chỉ mục một phần `WHERE deleted_at IS NULL`.
- Không xóa mềm cho sổ cái, audit log, giao dịch ngân hàng, hợp đồng đã ký,
  bút toán hoa hồng: các bảng này chỉ thêm/đảo ngược.
- Xóa cứng chỉ theo vòng đời lưu giữ dữ liệu cá nhân và quy trình ở
  [privacy-and-compliance](../04-security-privacy/privacy-and-compliance.md),
  có ghi audit tổng hợp.

## 5. Kiểu dữ liệu và ràng buộc miền giá trị

| Loại | Kiểu | Ràng buộc |
|---|---|---|
| Tiền VND | `bigint` | `>= 0` (bút toán sổ cái cho phép âm có dấu theo loại) |
| Tỷ lệ | `integer` basis point | `0..10000` |
| Thời điểm | `timestamptz` | Lưu UTC, hiển thị Asia/Saigon |
| Ngày thuần | `date` | Kèm cột âm lịch khi là ngày lễ |
| Khoảng đặt chỗ | `tstzrange` cột sinh | Từ `starts_at - buffer_before` đến `ends_at + buffer_after` |
| Số lượng khách/bàn | `integer` | `>= 0`, sức chứa `> 0` |
| Đánh giá | `smallint` | `1..5` |
| Văn bản ngắn/dài | `text` + `CHECK` độ dài | Theo [validation-rules](../02-design-frontend/validation-rules.md) |
| Mã đối soát/coupon | `text` chuẩn hóa | Duy nhất theo phạm vi, không dấu với mã đối soát |

- `CHECK` cho khoảng giờ `starts_at < ends_at`, hạn sau thời điểm tạo khi áp
  dụng được, tổng mốc thanh toán kiểm tra ở use case + ràng buộc tổng hợp
  khi chốt lịch.
- Không dùng số thập phân (`float`) cho tiền; `numeric` chỉ cho đo lường
  (km, giờ phát sinh, số đo cm).

## 6. Chỉ mục

- Chỉ mục phạm vi đứng đầu: `(organization_id, …)`,
  `(wedding_project_id, …)` cho mọi truy vấn danh sách nghiệp vụ.
- Chỉ mục thời gian/trạng thái cho hàng đợi việc: hold đang hoạt động theo
  `expires_at`, khoản thu chưa đủ theo `due_at`, nhắc việc theo hạn, lead
  theo trạng thái + ngày cưới.
- GiST trên `(resource_id, occupied_range)` phục vụ exclusion constraint và
  truy vấn chồng lấn lịch.
- Chỉ mục một phần cho tập đang hoạt động (chưa xóa mềm, chưa hoàn thành,
  chưa khớp) để giữ chỉ mục nhỏ.
- Tìm kiếm marketplace: chỉ mục danh mục + địa bàn + khoảng giá + đánh giá;
  tìm kiếm văn bản tiếng Việt đánh giá nhu cầu trước khi thêm tiện ích mở rộng.
- Thêm chỉ mục phải kèm truy vấn thật và kiểm tra kế hoạch; không thêm chỉ
  mục "phòng khi cần" làm chậm ghi mùa cao điểm.

## 7. Exclusion constraint cho đặt chỗ tài nguyên

Tài nguyên độc quyền (người đích danh, sảnh/ca, phòng, chiếc váy, xe) chống
trùng bằng exclusion constraint trên `resource_reservations`:

```sql
ALTER TABLE resource_reservations
ADD CONSTRAINT ex_resource_reservations_no_overlap
EXCLUDE USING gist (
  resource_id WITH =,
  occupied_range WITH &&
) WHERE (status IN ('held', 'confirmed') AND is_exclusive);
```

- `occupied_range` gồm buffer trước/sau; hai đặt chỗ sát nhau vẫn xung đột
  nếu buffer chồng lấn — đúng ý đồ nghiệp vụ (giặt váy, di chuyển makeup).
- Tài nguyên sức chứa không dùng exclusion; khóa hàng tài nguyên trong
  transaction và cộng `quantity` chồng lấn (xem
  [data-model](data-model.md) mục 5).
- Hold hết hạn phải chuyển trạng thái đặt chỗ sang `released` để nhả ràng
  buộc; job hết hạn hold là đường vận hành bắt buộc có cảnh báo khi trễ.
- Vi phạm constraint ánh xạ thành `RESOURCE_CONFLICT`, không lộ chi tiết
  CSDL (xem [api-error-codes](api-error-codes.md)).

## 8. Transaction, khóa, đồng thời

- Transaction ngắn, không gọi hệ ngoài (ngân hàng, Zalo, ký số) trong
  transaction đang giữ khóa hàng.
- Thứ tự khóa nhất quán theo loại đối tượng rồi mã tăng dần; khóa hàng tài
  nguyên trước khi cộng sức chứa; khóa khoản phải thu trước khi ghi thanh toán.
- Mức cách ly mặc định `READ COMMITTED` + ràng buộc/khóa tường minh cho điểm
  tranh chấp; chỉ nâng mức cách ly khi có phân tích cụ thể.
- Idempotency key và mã giao dịch nhà cung cấp có ràng buộc duy nhất ở CSDL,
  không chỉ kiểm tra ứng dụng.

## 9. Migration sqlx

- Migration đánh số tăng dần, mỗi thay đổi schema một migration có mô tả rõ;
  chạy một lần có kiểm soát khi triển khai, kiểm tra trạng thái trước/sau.
- **Migration đã merge là đóng băng**: không sửa, không đổi tên, không xóa;
  sửa sai bằng migration mới. Quy tắc này áp dụng từ migration đầu tiên của
  dự án (tính năng 2).
- Migration phải tương thích ngược trong cửa sổ triển khai (thêm cột nullable
  trước, backfill theo lô, thêm ràng buộc sau khi dữ liệu sạch); thay đổi phá
  vỡ cần kế hoạch hai bước và ADR nếu ảnh hưởng dữ liệu tiền/lịch.
- Seed danh mục/địa bàn/mẫu checklist/dữ liệu demo tách khỏi migration schema
  (14); seed chạy lặp lại được (upsert theo khóa tự nhiên), không chứa dữ
  liệu thật của khách.
- Kiểm thử migration trên bản sao dữ liệu staging trước production; sao lưu
  trước migration lớn theo
  [deployment-and-operations](../06-operations-customers/deployment-and-operations.md).

## 10. Sao lưu, lưu trữ, bảo mật dữ liệu

- Sao lưu tự động + khôi phục theo thời điểm (PITR); diễn tập khôi phục định
  kỳ, đo thời gian khôi phục theo
  [observability-and-slo](../06-operations-customers/observability-and-slo.md).
- Mã hóa khi truyền (TLS) và khi lưu theo khả năng hạ tầng; quyền truy cập
  CSDL theo nguyên tắc tối thiểu, tài khoản ứng dụng không có quyền sửa audit
  log/sổ cái ngoài thêm mới.
- Dữ liệu nhạy cảm (sổ mừng, dị ứng, thông tin ngân hàng chi trả) hạn chế
  cột hiển thị, ghi audit khi xuất; vòng đời lưu giữ/xóa theo
  [privacy-and-compliance](../04-security-privacy/privacy-and-compliance.md).
- Không sao chép dữ liệu production chứa thông tin cá nhân về máy cá nhân để
  gỡ lỗi; dùng dữ liệu mẫu ẩn danh (14).

## 11. Quyết định mở

- Thời hạn lưu file gốc studio và gallery sau giao hàng — đề xuất mặc định
  12 tháng kể từ giao, gia hạn trả phí; **Quyết định mở — cần chủ dự án chốt**.
- Thời hạn lưu audit log và giao dịch ngân hàng gốc — đề xuất tối thiểu 5 năm
  theo nhu cầu đối soát/tranh chấp; **Quyết định mở — cần chủ dự án chốt**
  cùng tư vấn kế toán/pháp lý.

## 12. Checklist duyệt thay đổi CSDL

- [ ] Bảng mới có khóa phạm vi tenant/dự án và trường kiểm toán?
- [ ] Ràng buộc duy nhất/CHECK/exclusion đặt ở CSDL, không chỉ ứng dụng?
- [ ] Chỉ mục phạm vi + thời gian cho truy vấn danh sách/hàng đợi?
- [ ] Migration mới, không sửa migration đã merge, tương thích cửa sổ triển khai?
- [ ] Kiểm thử cách ly tenant và đồng thời cho bảng tranh chấp?
- [ ] [data-model](data-model.md) cập nhật cùng thay đổi?
