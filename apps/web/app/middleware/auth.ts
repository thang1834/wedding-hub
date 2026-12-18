/**
 * Route guard for signed-in pages: without an access-token cookie the
 * visitor is sent to the login page, keeping the intended destination
 * so login can return them there.
 */
export default defineNuxtRouteMiddleware((to) => {
  const auth = useAuthStore();
  if (!auth.accessToken) auth.syncFromCookies();
  if (!auth.accessToken) {
    return navigateTo({
      path: '/dang-nhap',
      query: { redirect: to.fullPath },
    });
  }
});
