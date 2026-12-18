// PWA registration (feature 101): register the service worker after the
// app has loaded so it never competes with first paint. Production only
// — a service worker in dev would cache stale HMR assets. The worker
// URL/scope follow app.baseURL so subpath deploys (GitHub Pages demo
// under /wedding-hub/) register inside their own scope.
export default defineNuxtPlugin(() => {
  if (process.env.NODE_ENV !== 'production') return;
  if (!('serviceWorker' in navigator)) return;

  const baseURL = useRuntimeConfig().app.baseURL || '/';
  window.addEventListener('load', () => {
    navigator.serviceWorker
      .register(`${baseURL}sw.js`, { scope: baseURL })
      .catch(() => {
        // Installability is progressive enhancement; the site must keep
        // working when registration is blocked (private mode, policy).
      });
  });
});
