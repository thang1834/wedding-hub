// Wedding Hub web: SSR for public SEO pages, SPA shell for the dashboard
// (docs/02-design-frontend/frontend-requirements.md section 1).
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
  },
  runtimeConfig: {
    public: {
      apiBaseUrl:
        process.env.NUXT_PUBLIC_API_BASE_URL || 'http://localhost:8080/api/v1',
      siteUrl: process.env.NUXT_PUBLIC_SITE_URL || 'http://localhost:3000',
    },
  },
  app: {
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
        { rel: 'manifest', href: '/manifest.webmanifest' },
        { rel: 'icon', type: 'image/png', href: '/icons/favicon.png' },
        { rel: 'apple-touch-icon', href: '/icons/apple-touch-icon.png' },
      ],
    },
  },
  compatibilityDate: '2025-07-15',
});
