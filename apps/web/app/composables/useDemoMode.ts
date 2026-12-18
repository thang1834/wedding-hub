/**
 * Demo mode (GitHub Pages preview): enabled only when the build sets
 * NUXT_PUBLIC_DEMO_MODE=true. In demo mode public pages render the
 * labelled sample data from ~/utils/demoData instead of calling the
 * API (Pages has no backend), and signed-in areas show a demo notice.
 * Normal builds are unaffected: the flag defaults to false.
 */
export function isDemoMode(): boolean {
  const value: unknown = useRuntimeConfig().public.demoMode;
  return value === true || value === 'true';
}

export const DEMO_BANNER_TEXT =
  'Bản demo — dữ liệu mẫu, chưa deploy chính thức';

/** Route prefixes that need a real account/backend, hidden behind a
 * demo notice in demo mode instead of broken API errors. */
const DEMO_PRIVATE_PREFIXES = [
  '/bang-dieu-khien',
  '/ke-hoach',
  '/dat-lich',
  '/quan-tri',
  '/doi-tac',
  '/uu-dai',
  '/dang-nhap',
  '/dang-ky',
  '/nha-cung-cap/quan-ly',
  '/nha-cung-cap/dat-lich',
  '/nha-cung-cap/tang-truong',
  '/nha-cung-cap/van-hanh',
];

export function isDemoPrivateRoute(path: string): boolean {
  return DEMO_PRIVATE_PREFIXES.some(
    (prefix) => path === prefix || path.startsWith(`${prefix}/`),
  );
}
