import { fallbackCategories, fallbackProvinces } from '~/utils/catalogFallback';
import { demoPlanningRoute } from '~/utils/demoPlanning';
import { demoVendorRoute } from '~/utils/demoVendor';

/**
 * Demo-mode mock API (NUXT_PUBLIC_DEMO_MODE=true, GitHub Pages preview).
 * There is no backend behind the static demo, so every API call is
 * answered locally with labelled sample data: the couple planning area
 * (demoPlanning), vendor/admin dashboards (demoVendor) and the session
 * endpoints below. Normal builds never reach this module's router:
 * rawApiRequest only delegates here when isDemoMode() is true.
 */

export const DEMO_USER = {
  id: 'demo-user-minh',
  email: 'minh.demo@example.com',
  phone: '0900000000',
  displayName: 'Minh (demo)',
  emailVerifiedAt: '2026-01-01T00:00:00.000Z',
  phoneVerifiedAt: '2026-01-01T00:00:00.000Z',
  platformRole: 'PLATFORM_ADMIN',
  status: 'active',
  createdAt: '2026-01-01T00:00:00.000Z',
};

const DEMO_MEMBERSHIPS = [
  {
    id: 'demo-membership-studio',
    organizationId: 'demo-org-studio',
    userId: DEMO_USER.id,
    role: 'VENDOR_OWNER',
    branchId: null,
    status: 'active',
    createdAt: '2026-01-01T00:00:00.000Z',
    organizationName: 'Studio Ánh Sáng (demo)',
    organizationKind: 'studio',
  },
];

function demoAuthResponse() {
  return {
    user: DEMO_USER,
    accessToken: 'demo-access-token',
    refreshToken: 'demo-refresh-token',
  };
}

/**
 * Answer one API request from mock data. Unknown GETs return an empty
 * list/object instead of erroring so a demo page degrades to an empty
 * section rather than a broken screen; unknown mutations echo success.
 */
export function demoApiRoute(
  method: string,
  path: string,
  body?: unknown,
  query?: Record<string, unknown>,
): unknown {
  const verb = method.toUpperCase();
  const cleanPath = path.split('?')[0] ?? path;

  if (cleanPath === '/me' && verb === 'GET') {
    return { user: DEMO_USER, memberships: DEMO_MEMBERSHIPS };
  }
  if (
    verb === 'POST' &&
    ['/auth/login', '/auth/register', '/auth/refresh'].includes(cleanPath)
  ) {
    return demoAuthResponse();
  }
  if (cleanPath.startsWith('/auth/')) {
    return { ok: true, demo: true };
  }
  if (cleanPath === '/service-categories') {
    return { serviceCategories: fallbackCategories };
  }
  if (cleanPath === '/provinces') {
    return { provinces: fallbackProvinces };
  }
  if (cleanPath === '/organizations' && verb === 'GET') {
    return [
      {
        id: 'demo-org-studio',
        name: 'Studio Ánh Sáng (demo)',
        kind: 'studio',
        status: 'active',
        isDemo: true,
      },
    ];
  }

  // Vendor dashboards ask /bookings?organizationId=... and expect an
  // { items } envelope; the couple list is a bare array. Route by query.
  if (cleanPath === '/bookings' && query?.organizationId) {
    const vendorBookings = demoVendorRoute(verb, cleanPath, body, query);
    if (vendorBookings !== undefined) return vendorBookings;
  }

  const planning = demoPlanningRoute(verb, cleanPath, body, query);
  if (planning !== undefined) return planning;
  const vendor = demoVendorRoute(verb, cleanPath, body, query);
  if (vendor !== undefined) return vendor;

  if (verb === 'GET') {
    // Plural-looking collection endpoints get a list, the rest an object.
    return /s(\/|$)/.test(cleanPath) ? [] : {};
  }
  return {
    ok: true,
    demo: true,
    id: `demo-${Math.random().toString(36).slice(2, 10)}`,
    ...(typeof body === 'object' && body !== null ? body : {}),
  };
}
