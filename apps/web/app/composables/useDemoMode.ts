/**
 * Demo mode (GitHub Pages preview): enabled only when the build sets
 * NUXT_PUBLIC_DEMO_MODE=true. In demo mode every API call is answered
 * locally with labelled mock data (see ~/utils/demoApi), so public
 * pages and the signed-in planning/vendor areas all render sample
 * content instead of calling a backend the static demo does not have.
 * Normal builds are unaffected: the flag defaults to false.
 */
export function isDemoMode(): boolean {
  const value: unknown = useRuntimeConfig().public.demoMode;
  return value === true || value === 'true';
}

export const DEMO_BANNER_TEXT =
  'Bản demo — dữ liệu mẫu, chưa deploy chính thức';

/**
 * No route is hidden behind a demo notice any more: the mock API
 * covers the signed-in areas too. Kept as an (empty) export so the
 * layout check stays a no-op in demo mode.
 */
const DEMO_PRIVATE_PREFIXES: string[] = [];

export function isDemoPrivateRoute(path: string): boolean {
  return DEMO_PRIVATE_PREFIXES.some(
    (prefix) => path === prefix || path.startsWith(`${prefix}/`),
  );
}
