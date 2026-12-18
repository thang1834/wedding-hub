// Wedding Hub web: SSR for public SEO pages, SPA shell for the dashboard
// (docs/02-design-frontend/frontend-requirements.md section 1).
//
// Demo / GitHub Pages build: NUXT_PUBLIC_DEMO_MODE=true renders labelled
// sample data with no backend, NUXT_APP_BASE_URL=/wedding-hub/ bakes the
// project-site base path into every asset/link, and an explicitly empty
// NUXT_PUBLIC_API_BASE_URL means "no API" (demo data only). Unset env
// keeps the normal local/production behaviour unchanged.
const baseSegment = (process.env.NUXT_APP_BASE_URL ?? '/')
  .trim()
  .replace(/^\/+|\/+$/g, '');
const appBaseUrl = baseSegment ? `/${baseSegment}/` : '/';
const demoMode = process.env.NUXT_PUBLIC_DEMO_MODE === 'true';
const prerenderRoutes =
  demoMode || process.env.npm_lifecycle_event === 'generate'
    ? [
        '/',
        '/danh-muc',
        '/nha-cung-cap',
        '/nha-cung-cap/studio-anh-cuoi-demo',
        '/nha-cung-cap/nha-hang-tiec-cuoi-demo',
        '/nha-cung-cap/trang-diem-co-dau-demo',
        '/nha-cung-cap/vay-cuoi-ao-dai-demo',
        '/nha-cung-cap/trang-tri-planner-demo',
        '/nha-cung-cap/trap-le-vat-demo',
        '/cam-nang',
        '/cam-nang/chon-studio-anh-cuoi-demo',
        '/cam-nang/du-toan-ngan-sach-cuoi-demo',
        '/cam-nang/nghi-le-an-hoi-demo',
        '/bang-gia',
        '/cuoi/minh-anh-demo',
        '/thiep/demo',
        '/dang-nhap',
        '/dang-ky',
        '/bang-dieu-khien',
        '/ke-hoach',
        '/uu-dai',
        '/doi-tac',
        '/nha-cung-cap/quan-ly',
        '/nha-cung-cap/tang-truong',
        '/nha-cung-cap/van-hanh',
        '/nha-cung-cap/dat-lich',
        '/dat-lich',
      ]
    : [];

export default defineNuxtConfig({
  modules: ['@nuxt/ui', '@pinia/nuxt'],
  css: ['~/assets/css/main.css'],
  routeRules: {
    // The dashboard needs the client-side session, so it renders as SPA.
    '/bang-dieu-khien': { ssr: false },
    // The couple planning area is behind the client-side session too.
    '/ke-hoach': { ssr: false },
    '/ke-hoach/**': { ssr: false },
    // Vendor dashboard needs the client-side session too (public vendor
    // profiles under /nha-cung-cap/[slug] stay SSR for SEO).
    '/nha-cung-cap/quan-ly': { ssr: false },
    // Booking area (GĐ3) is behind the client-side session too
    // (public vendor profiles under /nha-cung-cap/[slug] stay SSR).
    '/dat-lich': { ssr: false },
    '/dat-lich/**': { ssr: false },
    '/nha-cung-cap/dat-lich': { ssr: false },
    '/quan-tri/**': { ssr: false },
    // GĐ5 growth pages are behind the client-side session too (the
    // public pricing page /bang-gia stays SSR for SEO).
    '/nha-cung-cap/tang-truong': { ssr: false },
    '/doi-tac': { ssr: false },
    '/uu-dai': { ssr: false },
    '/nha-cung-cap/van-hanh': { ssr: false },
  },
  runtimeConfig: {
    public: {
      // Explicitly empty (Pages demo) must stay empty, not fall back to
      // localhost; only an unset variable uses the dev default.
      apiBaseUrl:
        process.env.NUXT_PUBLIC_API_BASE_URL ??
        'http://localhost:8080/api/v1',
      siteUrl: process.env.NUXT_PUBLIC_SITE_URL || 'http://localhost:3000',
      demoMode,
    },
  },
  app: {
    baseURL: appBaseUrl,
    head: {
      htmlAttrs: { lang: 'vi' },
      titleTemplate: '%s | Wedding Hub',
      meta: [
        { name: 'viewport', content: 'width=device-width, initial-scale=1' },
        { name: 'theme-color', content: '#9f1239' },
        // PWA (feature 101): installable shell + iOS home-screen app.
        { name: 'mobile-web-app-capable', content: 'yes' },
        { name: 'apple-mobile-web-app-capable', content: 'yes' },
        { name: 'apple-mobile-web-app-status-bar-style', content: 'default' },
        { name: 'apple-mobile-web-app-title', content: 'Wedding Hub' },
      ],
      link: [
        { rel: 'manifest', href: `${appBaseUrl}manifest.webmanifest` },
        { rel: 'icon', type: 'image/png', href: `${appBaseUrl}icons/favicon.png` },
        { rel: 'apple-touch-icon', href: `${appBaseUrl}icons/apple-touch-icon.png` },
      ],
    },
  },
  // Prerender list only for static generation / demo builds, so a
  // normal SSR build never bakes demo or API-less pages into output.
  nitro: {
    prerender: {
      // Static generation (demo/Pages): prerender the public surface
      // plus the labelled demo detail routes; dynamic routes outside
      // this list fall back to the generated 404.html SPA shell.
      crawlLinks:
        demoMode || process.env.npm_lifecycle_event === 'generate',
      routes: prerenderRoutes,
    },
  },
  compatibilityDate: '2025-07-15',
});
