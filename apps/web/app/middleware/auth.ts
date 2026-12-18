/**
 * Route guard for signed-in pages: without an access-token cookie the
 * visitor is sent to the login page, keeping the intended destination
 * so login can return them there. In demo mode there is no account to
 * log into; the layout shows a demo notice at the intended URL instead
 * of bouncing to a login form that cannot work.
 */
export default defineNuxtRouteMiddleware((to) => {
  if (isDemoMode()) return;
  const auth = useAuthStore();
  if (!auth.accessToken) auth.syncFromCookies();
  if (!auth.accessToken) {
    return navigateTo({
      path: '/dang-nhap',
      query: { redirect: to.fullPath },
    });
  }
});
