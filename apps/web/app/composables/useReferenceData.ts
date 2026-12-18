import type { Province, ServiceCategory } from '~/types/api';

/**
 * Public reference data (service categories + provinces), fetched during
 * SSR for SEO pages. When the API is unreachable the static seed fallback
 * is used and `fromFallback` is true so pages can say so honestly.
 */
export function useReferenceData() {
  const api = useApi();
  const demo = isDemoMode();

  const categories = useAsyncData<ServiceCategory[]>(
    'service-categories',
    async () => {
      if (demo) return fallbackCategories;
      try {
        const payload = await api.get<{ serviceCategories: ServiceCategory[] }>(
          '/service-categories',
          { auth: false },
        );
        const rows = payload.serviceCategories ?? [];
        return rows.length > 0 ? rows : fallbackCategories;
      } catch {
        return fallbackCategories;
      }
    },
    { default: () => fallbackCategories },
  );

  const provinces = useAsyncData<Province[]>(
    'provinces',
    async () => {
      if (demo) return fallbackProvinces;
      try {
        const payload = await api.get<{ provinces: Province[] }>('/provinces', {
          auth: false,
        });
        const rows = payload.provinces ?? [];
        return rows.length > 0 ? rows : fallbackProvinces;
      } catch {
        return fallbackProvinces;
      }
    },
    { default: () => fallbackProvinces },
  );

  return { categories, provinces };
}
