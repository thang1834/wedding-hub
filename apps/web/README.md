# Wedding Hub — Web (Nuxt 4)

Frontend GĐ0 (tính năng #12 trong
[feature-catalog.md](../../docs/01-product/feature-catalog.md)): trang
công khai SSR cho SEO, đăng nhập/đăng ký, bảng điều khiển nền tảng (tổ
chức, thông báo). Giao diện tiếng Việt, định danh code tiếng Anh. Đặc tả:
[frontend-requirements.md](../../docs/02-design-frontend/frontend-requirements.md),
định hướng thiết kế [DESIGN.md](../../DESIGN.md). Chưa triển khai
production; chưa có trang nghiệp vụ GĐ1 trở đi.

## Chạy local

```bash
cd apps/web
npm install
npm run dev        # http://localhost:3000
npm run typecheck
npm run build
npm run preview
```

## Biến môi trường

| Biến | Mặc định | Ý nghĩa |
|---|---|---|
| `NUXT_PUBLIC_API_BASE_URL` | `http://localhost:8080/api/v1` | Base URL API backend (envelope `{data, meta, error}`) |
| `NUXT_PUBLIC_SITE_URL` | `http://localhost:3000` | URL công khai của site, dùng cho SEO/Open Graph |

Xem [.env.example](../../.env.example) (không đặt secret vào biến
`NUXT_PUBLIC_*` vì chúng lộ ra phía trình duyệt). CI
([.github/workflows/ci.yml](../../.github/workflows/ci.yml)) chạy
`npm ci`, `npm run typecheck` và `npm run build` với Node.js 24. Backend
chưa chạy thì trang công khai vẫn render với
danh mục/tỉnh thành tĩnh (mirror seed backend); đăng nhập và bảng điều
khiển cần backend thật.

## Cấu trúc

- `app/pages/` — `/` (landing SSR), `/danh-muc` (SSR), `/dang-nhap`,
  `/dang-ky`, `/bang-dieu-khien` (SPA, cần đăng nhập)
- `app/composables/useApi.ts` — client API: unwrap envelope, gắn access
  token, refresh một lần khi 401 `UNAUTHENTICATED`
- `app/stores/auth.ts` — phiên đăng nhập (Pinia + cookie; xem ghi chú
  httpOnly trong file)
- `app/assets/css/main.css` — design token (rose/amber + trạng thái)
