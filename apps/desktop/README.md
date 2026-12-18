# Wedding Hub Desktop (Tauri 2)

Vỏ ứng dụng máy tính (desktop shell) bọc giao diện web Nuxt dùng chung ở
[`../web`](../web) — tính năng 101, phần còn lại sau PWA. Frontend gọi
backend Wedding Hub qua HTTP y như bản web/PWA; shell này chỉ thêm một
command native duy nhất là `desktop_info` (version/OS/identifier) và
không cấp quyền plugin nào cho frontend
(`src-tauri/capabilities/default.json` = `core:default`).

> **Trạng thái: scaffold chưa ký số (unsigned).** Phát hành lên store
> (Microsoft Store / Mac App Store / …), ký số/notarization và push
> notification trên thiết bị thật là các bước bên ngoài, cần tài khoản
> nhà phát triển + chứng thư ký số và **chưa** nằm trong scaffold này.
> Identifier `vn.weddinghub.app` trong `src-tauri/tauri.conf.json` là
> placeholder — chốt identifier chính thức trước lần phát hành đầu
> tiên, vì đổi sau này sẽ đứt tính liên tục của bản cập nhật.

## Cách hoạt động

| Chế độ | Frontend nạp từ | Lệnh chạy trước |
| --- | --- | --- |
| Dev (`tauri dev`) | `http://localhost:3000` (`devUrl`) | `npm --prefix ../web run dev` |
| Build (`tauri build`) | `../../web/.output/public` (`frontendDist`) | `cd ../web && npx nuxt generate` |

Bản build dùng `nuxt generate` (xuất tĩnh) chứ không phải `nuxt build`
(SSR) vì webview cần `index.html` tĩnh; các trang SSR cho SEO vẫn
prerender được, trang dashboard vốn đã là SPA shell. API base URL bị
nướng vào bản tĩnh lúc generate qua biến `NUXT_PUBLIC_API_BASE_URL`
(mặc định `http://localhost:8080/api/v1` — chỉ hợp bản thử nội bộ;
đặt URL API thật trước khi build bản phát hành).

CSP trong `tauri.conf.json` cho phép `connect-src` tới
`http://localhost:8080`, mọi `https:`/`wss:` và ảnh `https:` — đủ cho
API/ảnh nhà cung cấp hiện tại, nên siết lại theo domain API/media thật
trước khi phát hành.

Icon trong `src-tauri/icons/` sinh từ
`../web/public/icons/icon-512.png` (32/128/256/512 PNG + `icon.ico` +
`icon.icns`); thay icon nguồn rồi sinh lại bằng
`npx tauri icon ../web/public/icons/icon-512.png` khi có bộ nhận diện
chính thức.

## Điều kiện tiên quyết (build prerequisites)

- Node 24 + npm; Rust stable (`cargo`).
- Linux: `libwebkit2gtk-4.1-dev libgtk-3-dev
  libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev
  build-essential curl wget file patchelf` (Ubuntu 22.04/24.04).
- Windows: Microsoft C++ Build Tools + WebView2 (có sẵn trên
  Windows 10/11 hiện đại).
- macOS: Xcode Command Line Tools.
- Chi tiết: <https://v2.tauri.app/start/prerequisites/>

## Lệnh

```bash
# Cài dependency web + Tauri CLI (từ thư mục gốc repo)
npm ci --prefix apps/web
npm install --prefix apps/desktop

# Chạy dev (tự khởi động Nuxt dev server ở :3000)
cd apps/desktop
npm run dev

# Build installer unsigned cho hệ điều hành hiện tại
# (đặt NUXT_PUBLIC_API_BASE_URL tới API thật trước khi build phát hành)
npm run build

# Kiểm tra logic Rust không cần GUI/thư viện webview
npm run check:headless
# tương đương: cargo test --manifest-path src-tauri/Cargo.toml --no-default-features
```

Feature `gui` (mặc định) kéo theo Tauri + thư viện webview hệ thống;
tắt nó (`--no-default-features`) thì chỉ còn logic thuần trong
`src/lib.rs`, kiểm tra/test được trên máy không có GTK/WebKit.

## CI

[`.github/workflows/desktop.yml`](../../.github/workflows/desktop.yml)
chỉ chạy tay (`workflow_dispatch`, không trigger theo push/PR), build
unsigned cho linux-x64 (deb/appimage), windows-x64 (nsis/msi) và
macos-arm64 (dmg/app), artifact giữ 14 ngày. Repository variable
`WEDDING_HUB_DESKTOP_IDENTIFIER` ghi đè identifier lúc build;
`WEDDING_HUB_API_BASE_URL` đặt API base URL nướng vào bản tĩnh.
