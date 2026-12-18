/* Wedding Hub service worker (feature 101, PWA).
 *
 * Strategy:
 * - Navigations: network-first, falling back to the cached page and
 *   finally to /offline.html, so previously opened pages (invitation,
 *   wedding website, guest check-in) still render at the venue.
 * - Static assets (/_nuxt/*, icons, fonts, images): cache-first with
 *   runtime fill; hashed Nuxt assets are immutable per build.
 * - API requests and non-GET requests are never cached or replayed
 *   here: they carry auth and mutations. Offline guest check-ins are
 *   queued by the check-in page itself and resent on reconnect.
 * Bump CACHE_VERSION whenever this file's precache list changes.
 */
const CACHE_VERSION = 'wh-v2';
// Base path this worker is served under ('/' in production,
// '/wedding-hub/' on the GitHub Pages demo) — every precache/asset
// URL is derived from it so subpath deploys stay inside their scope.
const BASE = self.location.pathname.replace(/sw\.js$/, '');
const SHELL_CACHE = `${CACHE_VERSION}-shell`;
const RUNTIME_CACHE = `${CACHE_VERSION}-runtime`;
const PRECACHE_URLS = [
  BASE,
  `${BASE}offline.html`,
  `${BASE}manifest.webmanifest`,
  `${BASE}icons/icon-192.png`,
  `${BASE}icons/icon-512.png`,
  `${BASE}icons/apple-touch-icon.png`,
];

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches
      .open(SHELL_CACHE)
      .then((cache) => cache.addAll(PRECACHE_URLS))
      .then(() => self.skipWaiting()),
  );
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) =>
        Promise.all(
          keys
            .filter((key) => !key.startsWith(CACHE_VERSION))
            .map((key) => caches.delete(key)),
        ),
      )
      .then(() => self.clients.claim()),
  );
});

function isStaticAsset(url) {
  return (
    url.pathname.startsWith(`${BASE}_nuxt/`) ||
    url.pathname.startsWith(`${BASE}icons/`) ||
    /\.(?:js|css|woff2?|png|jpe?g|webp|svg|ico)$/.test(url.pathname)
  );
}

self.addEventListener('fetch', (event) => {
  const { request } = event;
  if (request.method !== 'GET') return;

  const url = new URL(request.url);
  if (url.origin !== self.location.origin) return;
  // API traffic (same-origin deployments) must always hit the network.
  if (url.pathname.startsWith('/api/') || url.pathname.startsWith(`${BASE}api/`)) return;

  if (request.mode === 'navigate') {
    event.respondWith(
      fetch(request)
        .then((response) => {
          const copy = response.clone();
          caches
            .open(RUNTIME_CACHE)
            .then((cache) => cache.put(request, copy))
            .catch(() => {});
          return response;
        })
        .catch(async () => {
          const cached = await caches.match(request, { ignoreSearch: true });
          return cached || caches.match(`${BASE}offline.html`);
        }),
    );
    return;
  }

  if (isStaticAsset(url)) {
    event.respondWith(
      caches.match(request).then(
        (cached) =>
          cached ||
          fetch(request).then((response) => {
            if (response.ok) {
              const copy = response.clone();
              caches
                .open(RUNTIME_CACHE)
                .then((cache) => cache.put(request, copy))
                .catch(() => {});
            }
            return response;
          }),
      ),
    );
  }
});

/* Push notifications: show what the server sent; clicking opens the app. */
self.addEventListener('push', (event) => {
  let payload = {};
  try {
    payload = event.data ? event.data.json() : {};
  } catch {
    payload = { body: event.data ? event.data.text() : '' };
  }
  const title = payload.title || 'Wedding Hub';
  event.waitUntil(
    self.registration.showNotification(title, {
      body: payload.body || '',
      icon: `${BASE}icons/icon-192.png`,
      badge: `${BASE}icons/icon-192.png`,
      data: { url: payload.url || `${BASE}bang-dieu-khien` },
    }),
  );
});

self.addEventListener('notificationclick', (event) => {
  event.notification.close();
  const target = (event.notification.data && event.notification.data.url) || BASE;
  event.waitUntil(
    self.clients
      .matchAll({ type: 'window', includeUncontrolled: true })
      .then((clients) => {
        for (const client of clients) {
          if ('focus' in client) {
            client.navigate(target);
            return client.focus();
          }
        }
        return self.clients.openWindow(target);
      }),
  );
});
