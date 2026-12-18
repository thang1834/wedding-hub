# Backend Wedding Hub (Rust Axum)

API của Wedding Hub, giai đoạn GĐ0 (tính năng 1–14 trong
[feature-catalog.md](../docs/01-product/feature-catalog.md)): xác thực,
RBAC, tổ chức nhà cung cấp, taxonomy/địa bàn, media, thông báo, audit log.
Modular monolith một binary; định danh và comment trong code viết tiếng
Anh, chuỗi hiển thị người dùng viết tiếng Việt. Kiến trúc đích:
[architecture.md](../docs/03-backend-data/architecture.md),
[backend-rules.md](../docs/03-backend-data/backend-rules.md).

## Kiến trúc tóm tắt

- **Axum + Tokio**, API dưới `/api/v1`, JSON camelCase, phong bì phản hồi
  thống nhất `{ data, meta, error }` với mã lỗi SCREAMING_SNAKE_CASE.
- **Đa tenant:** bản ghi thuộc nhà cung cấp luôn mang `organization_id`;
  mọi truy vấn lọc theo tenant, ID của tenant khác trả `NOT_A_MEMBER` /
  `NOT_FOUND` thay vì lộ dữ liệu.
- **Xác thực:** mật khẩu băm Argon2id; access token JWT HS256 ngắn hạn,
  refresh token ngẫu nhiên chỉ lưu bản băm SHA-256, xoay vòng khi dùng và
  thu hồi được theo thiết bị.
- **Cấu hình fail-fast:** thiếu biến bắt buộc thì không khởi động, thông
  báo nêu rõ tên biến. Log JSON cấu trúc, có request-id.

### Bản đồ module (`src/`)

| Module | Việc |
|---|---|
| `main.rs` | Điểm vào: cấu hình, chọn store/cache, seed demo (chỉ bộ nhớ), worker thông báo, tắt êm khi Ctrl-C |
| `config.rs` | Đọc biến môi trường fail-fast (#1) |
| `routes.rs` | Lắp router, middleware request-id, healthcheck (#13) |
| `auth.rs` | Đăng ký/đăng nhập, xác thực email/SĐT, đặt lại mật khẩu, phiên JWT (#4, #5) |
| `rbac.rs` | Quyền `resource:action` + kiểm tra phạm vi dữ liệu (#6) |
| `orgs.rs` | Tổ chức, chi nhánh, thành viên; taxonomy và địa bàn công khai (#7, #8) |
| `media.rs` | Tải lên/tải xuống media qua URL có ký, chế độ local và S3 (#9) |
| `notifications.rs` | Thông báo trong ứng dụng + hộp thư email, mẫu theo sự kiện (#10) |
| `audit.rs` | Audit log chỉ ghi thêm (append-only) (#11) |
| `store.rs` / `pg.rs` | Trừu tượng lưu trữ: `MemoryStore` (dev/test) và `PgStore` PostgreSQL (#2) |
| `cache.rs` | Cache, giới hạn tần suất, hàng đợi job: Redis hoặc fallback bộ nhớ (#3) |
| `models.rs`, `error.rs`, `state.rs` | Bản ghi miền dùng chung, phong bì lỗi, trạng thái ứng dụng |
| `seed_data.rs` | Seed danh mục, địa bàn, mẫu checklist (#8, #14), khớp migration `0002` |

## Hai chế độ store

| | Trong bộ nhớ (`MemoryStore`) | PostgreSQL (`PgStore`) |
|---|---|---|
| Khi nào | Không đặt `DATABASE_URL` (dev/test) | Có `DATABASE_URL` |
| Dữ liệu | Mất khi khởi động lại; healthcheck báo `store: "memory"` | Bền vững; migration chạy lúc khởi động |
| Seed demo | `SEED_DEMO_DATA=true` tạo tài khoản/tổ chức demo, thông tin đăng nhập in trong log khởi động | Bỏ qua kèm cảnh báo, tránh đưa thông tin demo vào môi trường bền vững |
| Production | Cấm: thiếu `DATABASE_URL` ở `APP_ENV=production` thì không khởi động | Bắt buộc |

Redis và S3 theo cùng nguyên tắc: chưa cấu hình (hoặc Redis không tới
được) thì cache/giới hạn tần suất/hàng đợi dùng fallback trong bộ nhớ và
media lưu vào `MEDIA_LOCAL_DIR` — chỉ cho dev/test; production phải cấu
hình thật. SMTP thật chưa kiểm chứng đầu-cuối; thông báo email đi qua hộp
thư (outbox) trong store.

## Biến môi trường

Mẫu đầy đủ ở [.env.example](../.env.example) ở gốc repo (chỉ placeholder).
Backend đọc trực tiếp từ môi trường tiến trình.

| Biến | Bắt buộc | Mặc định / ghi chú |
|---|---|---|
| `JWT_SECRET` | Có, mọi môi trường | Tối thiểu 32 ký tự; production cấm giá trị placeholder |
| `APP_ENV` | Không | `development`; đặt `production` bật kiểm tra chặt |
| `BACKEND_HOST` / `BACKEND_PORT` | Không | `127.0.0.1` / `8080` |
| `JWT_ACCESS_TTL_SECONDS` / `JWT_REFRESH_TTL_SECONDS` | Không | `900` / `2592000` |
| `RATE_LIMIT_AUTH_PER_MINUTE` | Không | `30` |
| `DATABASE_URL` | Production | Thiếu khi dev thì dùng store trong bộ nhớ |
| `DATABASE_MAX_CONNECTIONS` | Không | `20` |
| `REDIS_URL` / `REDIS_KEY_PREFIX` | Production | Thiếu khi dev thì fallback trong bộ nhớ; tiền tố `wedding-hub:` |
| `MEDIA_LOCAL_DIR` | Không | `./data/media` khi chưa cấu hình S3 |
| `MEDIA_MAX_UPLOAD_BYTES` | Không | `26214400` (25 MiB) |
| `S3_ENDPOINT`, `S3_REGION`, `S3_BUCKET`, `S3_ACCESS_KEY_ID`, `S3_SECRET_ACCESS_KEY`, `S3_PUBLIC_BASE_URL` | Production | Đủ bucket + hai khóa mới bật chế độ S3; vùng mặc định `ap-southeast-1` |
| `S3_PRESIGNED_URL_TTL_SECONDS` | Không | `900` |
| `SMTP_FROM_EMAIL` | Không | `no-reply@example.com` |
| `SEED_DEMO_DATA` | Không | `false`; chỉ có tác dụng với store trong bộ nhớ |

## Chạy và kiểm thử

```bash
cd backend
# Dev nhanh, không cần hạ tầng (store + cache trong bộ nhớ, media local):
JWT_SECRET=dev-secret-that-is-at-least-32-characters cargo run
# Với PostgreSQL thật (chạy migration rồi dùng PgStore):
DATABASE_URL=postgres://wedding_hub:change-me@localhost:5432/wedding_hub \
JWT_SECRET=dev-secret-that-is-at-least-32-characters cargo run
```

Mặc định nghe tại `http://127.0.0.1:8080`; kiểm tra nhanh
`GET /health` và `GET /ready`.

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Test dùng store trong bộ nhớ, không cần hạ tầng. CI
([.github/workflows/ci.yml](../.github/workflows/ci.yml)) chạy cùng ba
lệnh trên với PostgreSQL 16 thật (`DATABASE_URL` trỏ vào service CI) để
đường migration/tích hợp cũng được kiểm tra; `JWT_SECRET` trong CI là giá
trị giả chỉ dùng cho CI.

## Migration

- Thư mục `migrations/`, sqlx chạy tự động lúc khởi động khi có
  `DATABASE_URL` (`sqlx::migrate!`), theo thứ tự số: `0001_init.sql`
  (bảng GĐ0, bảng thuộc tenant mang `organization_id`),
  `0002_seed_reference.sql` (seed vai trò/quyền, taxonomy, địa bàn, mẫu
  thông báo/checklist — idempotent, khớp `src/rbac.rs`, `src/seed_data.rs`,
  `src/notifications.rs`, sửa một nơi phải sửa nơi kia).
- Migration đã phát hành không sửa tại chỗ; thay đổi lược đồ thêm file số
  tiếp theo. Truy vấn sqlx viết lúc chạy (không dùng macro `query!`) nên
  crate build được không cần database sống hay cache offline.

## Bề mặt API GĐ0

| Nhóm | Endpoint |
|---|---|
| Sức khỏe | `GET /health`, `GET /ready`, `GET /api/v1/health` |
| Xác thực (#4, #5) | `POST /api/v1/auth/register`, `login`, `refresh`, `logout`, `logout-all`, `verify-email`, `verify-phone`, `forgot-password`, `reset-password` |
| Tài khoản/phiên | `GET`/`PATCH /api/v1/me`, `GET /api/v1/me/sessions`, `DELETE /api/v1/me/sessions/{id}` |
| Tổ chức (#7) | `POST /api/v1/organizations`, `GET`/`PATCH /api/v1/organizations/{id}`, `GET`/`POST .../branches`, `PATCH .../branches/{branch_id}`, `GET .../members`, `POST .../members/invite`, `PATCH`/`DELETE .../members/{membership_id}` |
| Taxonomy/địa bàn (#8, #14) | `GET /api/v1/service-categories`, `GET /api/v1/provinces`, `GET /api/v1/provinces/{code}/districts`, `GET /api/v1/checklist-templates` |
| Media (#9) | `POST /api/v1/media/presign-upload`, `PUT /api/v1/media/{id}/upload` (local), `POST /api/v1/media/{id}/confirm-upload`, `GET /api/v1/media/{id}`, `GET /api/v1/media/{id}/download-url`, `GET /api/v1/media/{id}/download` (local) |
| Thông báo (#10) | `GET /api/v1/me/notifications`, `PATCH /api/v1/me/notifications/{id}/read`, `PATCH /api/v1/me/notification-preferences` |
| Audit (#11) | `GET /api/v1/organizations/{id}/audit-logs` |

Chưa có API nghiệp vụ GĐ1 trở đi (hồ sơ cưới, marketplace, đặt lịch,
thanh toán). Chưa triển khai production; S3/SMTP/Redis thật chưa kiểm
chứng đầu-cuối, PostgreSQL thật mới chạy trong CI.
