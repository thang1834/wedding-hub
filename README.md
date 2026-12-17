# Wedding Hub

Nền tảng cưới hỏi toàn diện (all-in-one) cho thị trường Việt Nam, đa tenant
(multi-tenant), nối năm phía trong **một vòng giao dịch khép kín**: cặp đôi
lập kế hoạch nhiều lễ → tìm nhà cung cấp còn lịch thật → nhận báo giá so sánh
được → giữ lịch, đặt cọc, ký hợp đồng → nhà cung cấp vận hành nhân sự, tài
nguyên, tồn kho → ngày cưới điều phối, check-in → quyết toán, đánh giá sau
sự kiện → dữ liệu giá và nhu cầu cho lần bán tiếp theo.

> **Trạng thái hiện tại (17/12/2026): khởi tạo tài liệu.**
> Repo hiện chỉ chứa tài liệu thiết kế, **chưa có mã nguồn ứng dụng** và chưa
> có bản chạy thử. Mọi mô tả tính năng, API và cấu trúc thư mục là **thiết kế
> đích**, không phải hệ thống đang vận hành. Phiên bản bắt đầu từ **1.0.0**.
> Việc code chỉ bắt đầu khi chủ dự án yêu cầu, theo từng giai đoạn GĐ0–GĐ5.

## Năm phía của nền tảng

| Phía | Ai | Việc chính trên Wedding Hub |
|---|---|---|
| 1. Cặp đôi & gia đình | Cô dâu, chú rể, người đại diện hai nhà (`COUPLE_OWNER`, `FAMILY_MEMBER`) | Hồ sơ cưới nhiều lễ (dạm ngõ, ăn hỏi, gia tiên, rước dâu, tiệc hai nhà, lại mặt), checklist, ngân sách hai nhà, khách mời theo hộ, thiệp online/RSVP từng lễ, sơ đồ bàn, sổ tiền mừng riêng tư, kịch bản ngày cưới |
| 2. Khách mời | Người được mời (`GUEST`, vào bằng link token, không cần tài khoản) | Xem thiệp đúng lễ mình được mời, RSVP, lời chúc, QR check-in, album ảnh cưới |
| 3. Marketplace nhà cung cấp | Studio/ảnh viện, váy cưới, makeup, nhà hàng/sảnh tiệc, decor/planner, MC/ban nhạc, xe hoa, nhẫn, thiệp, tráp/lễ vật, trăng mật, freelancer (`VENDOR_OWNER`, `VENDOR_MANAGER`, `VENDOR_STAFF`, `FREELANCER`) | Hồ sơ công khai, gói dịch vụ và giá từ, lịch trống thật, nhận yêu cầu báo giá (RFQ), coupon/ưu đãi lịch trống, đánh giá sau booking thật |
| 4. Lõi đặt lịch & thương mại | Cả cặp đôi và nhà cung cấp, nền tảng làm trọng tài dữ liệu | Lịch khả dụng + giữ lịch tạm (hold) + chống trùng lịch nguyên tử, báo giá/hợp đồng có phiên bản và ký điện tử, phân biệt đặt cọc / thanh toán trước / ký quỹ tài sản, VietQR đối soát tự động (không bao giờ xác nhận bằng ảnh chụp màn hình), hoàn tiền theo bậc, hoa hồng và clawback |
| 5. Vận hành nhà cung cấp (B2B SaaS) & quản trị nền tảng | Doanh nghiệp cưới; đội Wedding Hub (`PLATFORM_ADMIN`, `PLATFORM_SUPPORT`, `PARTNER`) | CRM lead, nhân sự/ca làm/đầu vào lương, tồn kho váy/thiết bị theo chiếc, gallery chọn ảnh/proofing của studio, phiếu vận hành tiệc BEO của nhà hàng; phía nền tảng: xác minh nhà cung cấp, kiểm duyệt, tranh chấp, đối soát/chi trả, báo cáo |

Điểm khác biệt cốt lõi so với các công cụ chỉ làm checklist/thiệp hoặc danh bạ
nhà cung cấp: Wedding Hub sở hữu **trạng thái giao dịch thật** — còn lịch hay
không, đã giữ lịch chưa, đã cọc bao nhiêu, hợp đồng bản nào, ai vận hành ngày
cưới — thay vì dừng ở form liên hệ. Phân tích đối thủ chi tiết:
[competitor-analysis.md](docs/01-product/competitor-analysis.md).

## Tính năng nổi bật (thiết kế đích)

Danh mục cố định **112 tính năng** đánh số 1–112, chia 6 giai đoạn
([feature-catalog.md](docs/01-product/feature-catalog.md) là nguồn duy nhất
để tạo issue/Project):

- **Cặp đôi:** hồ sơ cưới nhiều lễ với ngày âm/dương, checklist tính ngược từ
  ngày cưới theo vùng miền/tôn giáo, ngân sách tách nhà trai/nhà gái/cặp
  đôi/chung, khách theo hộ một thiệp nhiều người đi, RSVP từng lễ qua
  Zalo/Messenger, sơ đồ bàn với kịch bản dự kiến/bảo đảm/dự phòng, sổ mừng
  ẩn mặc định, run-of-show theo phút, QR check-in dùng được khi mạng yếu.
- **Marketplace:** tìm theo địa bàn, ngày còn lịch, ngân sách, phong cách,
  đánh giá; RFQ chuẩn hoá gửi nhiều nhà cung cấp; so sánh báo giá cùng cấu
  trúc; xác minh pháp nhân và huy hiệu tin cậy; coupon và ưu đãi lịch trống
  (ngày thường, giờ trống, phút chót); hồ sơ freelancer nhận việc trực tiếp.
- **Đặt lịch & thanh toán:** mọi tài nguyên khan hiếm (người, sảnh, phòng,
  váy theo chiếc, xe, thiết bị) có lịch riêng kèm buffer chuẩn bị/di
  chuyển/vệ sinh; hold có thời hạn tự giải phóng; chống trùng lịch nguyên tử
  bằng transaction; báo giá/phụ lục/hợp đồng có phiên bản bất biến sau ký;
  lịch thanh toán nhiều mốc; VietQR riêng từng khoản thu với mã đối soát duy
  nhất; đổi ngày/huỷ/hoàn theo bậc; hoa hồng ghi nhận có điều kiện và đảo
  ngược (clawback) khi hoàn tiền.
- **Vận hành nhà cung cấp:** CRM pipeline chống tranh chấp nguồn khách; phân
  công ekip mời–xác nhận–thay thế; ca làm/chấm công/cảnh báo quá tải mùa
  cưới; lương khoán và hoa hồng sale/upsell; tồn kho váy theo serial với
  fitting, giao/trả, kiểm tra hư hỏng, giặt ủi, ký quỹ; quy trình studio từ
  buổi chụp, sao lưu file, chọn ảnh, retouch nhiều vòng tới giao album; nhà
  hàng với sảnh/ca/thực đơn/thử món/số bàn bảo đảm và BEO dùng chung cho
  sale, bếp, phục vụ, decor.
- **Tăng trưởng:** gói thuê bao SaaS cho nhà cung cấp, quảng cáo nổi bật có
  gắn nhãn, đối tác giới thiệu/affiliate, trợ lý AI trên dữ liệu thật (không
  bịa giá), ứng dụng di động, API công khai/webhook, tích hợp Zalo OA.

## Kiến trúc và công nghệ

| Thành phần | Công nghệ | Ghi chú |
|---|---|---|
| Backend | Rust (Axum + Tokio + sqlx) + PostgreSQL | Modular monolith theo domain, clean architecture thực dụng; cách ly đa tenant theo `organization_id` — [architecture.md](docs/03-backend-data/architecture.md), [backend-rules.md](docs/03-backend-data/backend-rules.md) |
| Web | Nuxt 4 + Nuxt UI v4 | Responsive/PWA; trang công khai (nhà cung cấp, danh mục, thiệp) render phía máy chủ (SSR) cho SEO; dashboard là SPA — [frontend-requirements.md](docs/02-design-frontend/frontend-requirements.md), [DESIGN.md](DESIGN.md) |
| Mobile | Tauri 2 (dự kiến, giai đoạn sau) | Cho cặp đôi, nhà cung cấp, nhân sự hiện trường; dùng chung API với web; push, QR check-in, lịch ekip |
| Cache / hàng đợi | Redis | Cache ngắn hạn, job nền (thông báo, đối soát, hết hạn hold), giới hạn tần suất, hỗ trợ giữ lịch |
| Lưu trữ file | Object storage tương thích S3 | Ảnh portfolio, gallery khách hàng, hợp đồng, media thiệp; upload trực tiếp có ký, biến thể kích thước |
| Thanh toán | VietQR + đối soát chuyển khoản | QR riêng từng khoản thu; xác nhận từ biến động số dư/sao kê, **không** từ ảnh chụp màn hình |

Quy ước đặt tên xuyên suốt: thực thể tiếng Anh PascalCase (`WeddingProject`,
`ResourceReservation`), bảng/cột snake_case, API `/api/v1` kebab-case, JSON
camelCase, mã lỗi SCREAMING_SNAKE_CASE. Mọi định danh và comment trong code
viết **tiếng Anh chuyên nghiệp**; tiếng Việt chỉ cho chuỗi hiển thị người
dùng và tài liệu — chi tiết ở [conventions.md](docs/05-quality-process/conventions.md)
và [glossary.md](docs/01-product/glossary.md).

### Cấu trúc monorepo dự kiến

```text
backend/            # Rust API (Axum + sqlx), module theo domain
apps/
  web/              # Nuxt 4 + Nuxt UI v4 (SSR công khai + dashboard)
  mobile/           # Tauri 2 (giai đoạn sau)
packages/
  ui/               # Design system Vue dùng chung
  api-client/       # Client TypeScript sinh từ OpenAPI
  shared/           # Type, hằng số, tiện ích dùng chung
docs/               # Tài liệu thiết kế (thư mục hiện có)
scripts/            # Kiểm tra tài liệu (link nội bộ, catalog)
DESIGN.md           # Định hướng thiết kế
```

Cấu trúc trên là thiết kế đích; các thư mục code chưa tồn tại trong repo.

## Kế hoạch theo giai đoạn

| Giai đoạn | Trọng tâm | Số tính năng | Tính năng # |
|---|---|---:|---|
| GĐ0 | Nền tảng: xác thực, đa tenant, taxonomy, media, audit, thông báo | 14 | 1–14 |
| GĐ1 | Cặp đôi lập kế hoạch + thiệp/RSVP | 20 | 15–34 |
| GĐ2 | Marketplace: khám phá, lead/RFQ, coupon, đánh giá | 18 | 35–52 |
| GĐ3 | Đặt lịch, hợp đồng, thanh toán, hoàn tiền, hoa hồng | 20 | 53–72 |
| GĐ4 | Vận hành nhà cung cấp: CRM, nhân sự, tồn kho, studio, nhà hàng, báo cáo | 22 | 73–94 |
| GĐ5 | Tăng trưởng nền tảng: đối tác, thuê bao, AI, mobile, API | 18 | 95–112 |
| **Tổng** | | **112** | |

**MVP** được định nghĩa hẹp hơn tổng GĐ0–GĐ3: GĐ0 + GĐ1 + lõi GĐ2 + lõi GĐ3,
giới hạn một thành phố/tỉnh và một số danh mục đầu tiên, để vòng giao dịch
khép kín chạy thật trước khi mở rộng — xem
[mvp-acceptance-criteria.md](docs/01-product/mvp-acceptance-criteria.md).
Chưa gắn lịch ngày tháng cho từng giai đoạn.

## Tài liệu

Mục lục đầy đủ mọi file tài liệu: [docs/README.md](docs/README.md).

| Tài liệu | Nội dung |
|---|---|
| [docs/01-product/brd.md](docs/01-product/brd.md) | BRD: bài toán, thị trường, mô hình kinh doanh, phạm vi, rủi ro |
| [docs/01-product/requirements.md](docs/01-product/requirements.md) | SRS: yêu cầu chức năng theo phía/giai đoạn, truy vết tới tính năng #1–112 |
| [docs/01-product/feature-catalog.md](docs/01-product/feature-catalog.md) | Catalog cố định 112 tính năng, nguồn tạo issue/Project |
| [docs/01-product/user-flows.md](docs/01-product/user-flows.md) | Luồng người dùng theo vai trò, gồm RFQ → báo giá → hold → cọc → hợp đồng → sự kiện → quyết toán → đánh giá |
| [docs/01-product/mvp-acceptance-criteria.md](docs/01-product/mvp-acceptance-criteria.md) | Định nghĩa MVP, cổng quyết định, tiêu chí nghiệm thu |
| [docs/01-product/pricing-and-packages.md](docs/01-product/pricing-and-packages.md) | Gói cặp đôi, thuê bao nhà cung cấp, hoa hồng, coupon (giá là đề xuất chờ chốt) |
| [docs/01-product/booking-cancellation-refund-policy.md](docs/01-product/booking-cancellation-refund-policy.md) | Khung chính sách đặt lịch, huỷ, đổi ngày, hoàn tiền |
| [docs/03-backend-data/architecture.md](docs/03-backend-data/architecture.md) | Kiến trúc hệ thống, module, mô hình dữ liệu |
| [docs/04-security-privacy/rbac-permission-matrix.md](docs/04-security-privacy/rbac-permission-matrix.md) | Ma trận phân quyền 10 vai trò × phạm vi dữ liệu |
| [docs/05-quality-process/test-plan.md](docs/05-quality-process/test-plan.md) | Chiến lược kiểm thử và test case nghiệp vụ |
| [docs/adr/README.md](docs/adr/README.md) | Quyết định kiến trúc ADR-0001 đến ADR-0010 |
| [CHANGELOG.md](CHANGELOG.md) | Lịch sử thay đổi tài liệu và kế hoạch |

## Kiểm tra tài liệu

Repo ở giai đoạn tài liệu; kiểm tra tự động hiện nay gồm kiểm tra link nội bộ
và tính nhất quán của catalog:

```bash
python3 scripts/check_links.py
python3 scripts/create_issues.py --dry-run
```

`check_links.py` kiểm tra mọi link markdown tương đối trỏ tới file tồn tại
trong repo và mọi file `.md` không rỗng, mở đầu bằng tiêu đề `#`.
`create_issues.py --dry-run` kiểm tra catalog đủ 112 tính năng, đánh số 1–112
không trùng không thiếu và đúng khoảng từng giai đoạn, không gọi GitHub API.
CI (`.github/workflows/ci.yml`) chạy cả hai kiểm tra này; workflow
`.github/workflows/tao-issue.yml` tạo issue từ catalog khi được kích hoạt.

## Nguyên tắc không thương lượng

- **Không xác nhận thanh toán bằng ảnh chụp màn hình.** Chỉ biến động số dư /
  sao kê / webhook ngân hàng mới chuyển trạng thái đã thu.
- **Không giữ lịch miệng vô thời hạn.** Hold luôn có thời hạn và tự giải
  phóng; chỉ cọc đã đối soát mới khoá lịch chính thức.
- **Không sửa trực tiếp báo giá/hợp đồng đã duyệt.** Mọi thay đổi là phiên
  bản mới hoặc phụ lục, có lịch sử duyệt.
- **Đánh giá chỉ từ booking thật đã hoàn thành.** Quảng cáo trả phí luôn gắn
  nhãn, tách khỏi xếp hạng chất lượng.
- **Riêng tư mặc định:** ngân sách, sổ tiền mừng, danh sách khách, ảnh cưới
  chỉ hiện theo vai trò và phạm vi được cấp; khách mời chỉ thấy lễ mình được
  mời.
- **Quyết định mở phải ghi rõ là mở.** Giá thuê bao, tỷ lệ hoa hồng/cọc, thời
  hạn hold, bậc hoàn tiền, ai giữ tiền — các mặc định trong tài liệu đều ghi
  "Quyết định mở — cần chủ dự án chốt" kèm đề xuất, không trình bày như đã
  quyết.

## Quy ước đóng góp

- Thay đổi tài liệu đi kèm cập nhật [CHANGELOG.md](CHANGELOG.md); thay đổi
  quyết định kiến trúc phải ghi ADR mới trong [docs/adr/](docs/adr/README.md).
- Không commit secret, dữ liệu thật của khách/cặp đôi, hay thông tin đăng
  nhập mặc định. Biến môi trường mẫu ở `.env.example` chỉ chứa placeholder.
- Nội dung nghiên cứu đối thủ/GitHub chỉ dùng để học pattern theo hướng
  clean-room: không sao chép code, asset hay văn bản marketing của bên thứ ba.
- Issue là đơn vị công việc, mỗi tính năng trong catalog là một issue riêng;
  tính năng chỉ đóng khi có kiểm thử tương ứng và tài liệu liên quan đã cập
  nhật.
