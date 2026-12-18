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
      ],
    },
  },
  compatibilityDate: '2025-07-15',
});
