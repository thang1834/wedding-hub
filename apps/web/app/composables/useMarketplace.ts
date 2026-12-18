import type { Favorite } from '~/types/marketplace';
import type { WeddingProject } from '~/types/planning';

/**
 * Marketplace session helpers (GĐ2). There is no global "current project"
 * or "current organisation" selection in the app yet, so these
 * composables own it: the couple's projects come from
 * `GET /wedding-projects`, the vendor's organisations from the
 * memberships on `GET /me` (auth store). The selected project id is kept
 * in a cookie so favorites/RFQ forms agree across pages.
 */

function asList<T>(payload: T[] | { items?: T[] } | null | undefined): T[] {
  if (Array.isArray(payload)) return payload;
  return payload?.items ?? [];
}

export function useMyProjects() {
  const api = useApi();
  const auth = useAuthStore();
  const projects = useState<WeddingProject[]>('my-projects', () => []);
  const loaded = useState<boolean>('my-projects-loaded', () => false);
  const loading = useState<boolean>('my-projects-loading', () => false);
  const error = useState<string | null>('my-projects-error', () => null);
  const selectedProjectId = useCookie<string | null>('wh_selected_project', {
    path: '/',
    sameSite: 'lax',
    maxAge: 60 * 60 * 24 * 30,
    default: () => null,
  });

  const selectedProject = computed(
    () =>
      projects.value.find((project) => project.id === selectedProjectId.value) ??
      projects.value[0] ??
      null,
  );

  async function load(force = false): Promise<WeddingProject[]> {
    if (!auth.isSignedIn) return [];
    if (loaded.value && !force) return projects.value;
    loading.value = true;
    error.value = null;
    try {
      const payload = await api.get<
        WeddingProject[] | { items: WeddingProject[] }
      >('/wedding-projects');
      projects.value = asList(payload);
      loaded.value = true;
      if (
        !selectedProjectId.value ||
        !projects.value.some((project) => project.id === selectedProjectId.value)
      ) {
        selectedProjectId.value = projects.value[0]?.id ?? null;
      }
      return projects.value;
    } catch (err) {
      error.value = errorMessage(err, 'Không tải được kế hoạch cưới của bạn.');
      return projects.value;
    } finally {
      loading.value = false;
    }
  }

  return { projects, selectedProjectId, selectedProject, loading, error, load };
}

export interface MyOrganization {
  organizationId: string;
  role: string;
  name: string;
  kind: string | null;
}

/** Vendor organisations from the signed-in user's memberships (/me). */
export function useMyOrganizations() {
  const auth = useAuthStore();
  const loading = ref(false);
  const error = ref<string | null>(null);
  const selectedOrganizationId = useCookie<string | null>(
    'wh_selected_organization',
    {
      path: '/',
      sameSite: 'lax',
      maxAge: 60 * 60 * 24 * 30,
      default: () => null,
    },
  );

  const organizations = computed<MyOrganization[]>(() => {
    const seen = new Set<string>();
    const rows: MyOrganization[] = [];
    for (const membership of auth.memberships) {
      if (!membership.organizationId || seen.has(membership.organizationId)) {
        continue;
      }
      seen.add(membership.organizationId);
      rows.push({
        organizationId: membership.organizationId,
        role: membership.role,
        name: membership.organizationName ?? 'Tổ chức của bạn',
        kind: membership.organizationKind ?? null,
      });
    }
    return rows;
  });

  const selectedOrganization = computed(
    () =>
      organizations.value.find(
        (org) => org.organizationId === selectedOrganizationId.value,
      ) ??
      organizations.value[0] ??
      null,
  );

  async function load(force = false): Promise<void> {
    if (!auth.isSignedIn) return;
    if (!force && auth.memberships.length > 0) return;
    loading.value = true;
    error.value = null;
    try {
      await auth.fetchMe();
      if (
        !selectedOrganizationId.value ||
        !organizations.value.some(
          (org) => org.organizationId === selectedOrganizationId.value,
        )
      ) {
        selectedOrganizationId.value =
          organizations.value[0]?.organizationId ?? null;
      }
    } catch (err) {
      error.value = errorMessage(err, 'Không tải được tổ chức của bạn.');
    } finally {
      loading.value = false;
    }
  }

  return {
    organizations,
    selectedOrganizationId,
    selectedOrganization,
    loading,
    error,
    load,
  };
}

/**
 * Favorite toggle bound to the selected wedding project. Guests are sent
 * to login (keeping the return path); signed-in users without a project
 * are sent to create one first — a favorite always belongs to a project.
 */
export function useFavorites() {
  const api = useApi();
  const auth = useAuthStore();
  const toast = useToast();
  const route = useRoute();
  const { selectedProject, load: loadProjects } = useMyProjects();

  /** organizationId -> favoriteId, for the selected project. */
  const favoriteIds = useState<Record<string, string>>('favorite-ids', () => ({}));
  const favoritesProjectId = useState<string | null>(
    'favorite-ids-project',
    () => null,
  );
  const busyOrganizationId = ref<string | null>(null);

  async function loadFavorites(force = false): Promise<void> {
    if (!auth.isSignedIn) return;
    await loadProjects();
    const project = selectedProject.value;
    if (!project) return;
    if (!force && favoritesProjectId.value === project.id) return;
    try {
      const payload = await api.get<Favorite[] | { items: Favorite[] }>(
        `/wedding-projects/${project.id}/favorites`,
      );
      const map: Record<string, string> = {};
      for (const favorite of asList(payload)) {
        const orgId =
          favorite.vendorOrganizationId ?? favorite.vendor?.organizationId;
        if (orgId) map[orgId] = favorite.id;
      }
      favoriteIds.value = map;
      favoritesProjectId.value = project.id;
    } catch {
      // Favorite state is decorative on listing pages; toggling will
      // surface the real error if the backend is unreachable.
    }
  }

  function isFavorite(organizationId?: string | null): boolean {
    return Boolean(organizationId && favoriteIds.value[organizationId]);
  }

  async function toggleFavorite(vendor: {
    organizationId: string;
    name: string;
  }): Promise<void> {
    if (!auth.isSignedIn) {
      toast.add({
        title: 'Hãy đăng nhập để lưu nhà cung cấp yêu thích',
        color: 'warning',
      });
      await navigateTo({
        path: '/dang-nhap',
        query: { redirect: route.fullPath },
      });
      return;
    }
    await loadProjects();
    const project = selectedProject.value;
    if (!project) {
      toast.add({
        title: 'Hãy tạo kế hoạch cưới trước',
        description:
          'Danh sách yêu thích gắn với một kế hoạch cưới của bạn.',
        color: 'warning',
      });
      await navigateTo('/ke-hoach');
      return;
    }
    busyOrganizationId.value = vendor.organizationId;
    try {
      const existingId = favoriteIds.value[vendor.organizationId];
      if (existingId) {
        await api.request(
          `/wedding-projects/${project.id}/favorites/${existingId}`,
          { method: 'DELETE' },
        );
        const next = { ...favoriteIds.value };
        delete next[vendor.organizationId];
        favoriteIds.value = next;
        toast.add({
          title: `Đã bỏ "${vendor.name}" khỏi yêu thích`,
          color: 'success',
        });
      } else {
        const created = await api.post<Favorite>(
          `/wedding-projects/${project.id}/favorites`,
          { vendorOrganizationId: vendor.organizationId },
        );
        if (created?.id) {
          favoriteIds.value = {
            ...favoriteIds.value,
            [vendor.organizationId]: created.id,
          };
        } else {
          await loadFavorites(true);
        }
        toast.add({
          title: `Đã lưu "${vendor.name}" vào yêu thích`,
          description: `Trong kế hoạch "${project.title}".`,
          color: 'success',
        });
      }
    } catch (err) {
      toast.add({
        title: errorMessage(err, 'Không cập nhật được danh sách yêu thích.'),
        color: 'error',
      });
    } finally {
      busyOrganizationId.value = null;
    }
  }

  return {
    favoriteIds,
    busyOrganizationId,
    loadFavorites,
    isFavorite,
    toggleFavorite,
  };
}
