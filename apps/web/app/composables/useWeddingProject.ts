import type { WeddingProject } from '~/types/planning';

/**
 * Shared state for one wedding project: the project record itself is
 * cached per id so moving between planning sections does not refetch
 * it, and every section builds its API paths from `basePath`.
 */
export function useWeddingProject(id: string) {
  const api = useApi();
  const project = useState<WeddingProject | null>(
    `wedding-project-${id}`,
    () => null,
  );
  const loading = useState<boolean>(`wedding-project-${id}-loading`, () => false);
  const error = useState<string | null>(`wedding-project-${id}-error`, () => null);

  const basePath = `/wedding-projects/${id}`;

  async function refresh(force = false): Promise<WeddingProject | null> {
    if (project.value && !force) return project.value;
    loading.value = true;
    error.value = null;
    try {
      project.value = await api.get<WeddingProject>(basePath);
      return project.value;
    } catch (err) {
      error.value = errorMessage(err, 'Không tải được kế hoạch cưới.');
      return null;
    } finally {
      loading.value = false;
    }
  }

  /**
   * Whether the signed-in member may use a planning section. Owners can
   * do everything; when the backend has not sent permissions yet the UI
   * stays open and the backend remains the enforcement point.
   */
  function can(section: string, level: 'view' | 'edit' = 'view'): boolean {
    const current = project.value;
    if (!current) return true;
    if (current.myRole === 'owner') return true;
    const granted = current.myPermissions?.[section];
    if (!granted) return true;
    if (granted === 'edit') return true;
    if (granted === 'view') return level === 'view';
    return false;
  }

  return { project, loading, error, refresh, basePath, can };
}

/**
 * Small loader pattern shared by planning sections: run `loader`,
 * expose data/loading/error and a refresh that re-runs it. Errors keep
 * the raw ApiError so pages can special-case 403 (no permission).
 */
export function useSectionData<T>(loader: () => Promise<T>) {
  const data = ref<T | null>(null) as Ref<T | null>;
  const loading = ref(true);
  const error = ref<unknown>(null);

  async function refresh(): Promise<void> {
    loading.value = true;
    error.value = null;
    try {
      data.value = await loader();
    } catch (err) {
      error.value = err;
    } finally {
      loading.value = false;
    }
  }

  onMounted(refresh);
  return { data, loading, error, refresh };
}

export type ExportKind = 'plan' | 'guests' | 'seating' | 'budget';
export type ExportFormat = 'csv' | 'xlsx' | 'pdf';

/**
 * Download an export file with the auth header (never a token in the
 * URL). Retries once after a session refresh on 401, mirroring useApi.
 */
export function useExportDownload(projectId: string) {
  const auth = useAuthStore();
  const config = useRuntimeConfig();
  const downloading = ref<string | null>(null);

  async function download(kind: ExportKind, format: ExportFormat) {
    // Demo mode has no backend to render exports: hand back a small
    // labelled CSV built from the mock figures instead of failing.
    if (isDemoMode()) {
      downloading.value = `${kind}-${format}`;
      try {
        const rows = [
          'Wedding Hub — bản demo, dữ liệu mẫu',
          `Kế hoạch,Minh (demo) & Anh (demo)`,
          `Loại xuất,${kind}`,
          'Khách mời,86 hộ / 214 người / 156 người xác nhận (demo)',
          'Ngân sách dự toán,485000000 (demo)',
          'Đã ký,398000000 (demo)',
          'Đã trả,186000000 (demo)',
          'Còn nợ,212000000 (demo)',
        ];
        const blob = new Blob([`﻿${rows.join('\n')}`], {
          type: 'text/csv;charset=utf-8',
        });
        const objectUrl = URL.createObjectURL(blob);
        const link = document.createElement('a');
        link.href = objectUrl;
        link.download = `demo-${kind}.csv`;
        document.body.appendChild(link);
        link.click();
        link.remove();
        URL.revokeObjectURL(objectUrl);
      } finally {
        downloading.value = null;
      }
      return;
    }
    const apiBase = (config.public.apiBaseUrl as string).replace(/\/$/, '');
    const url = `${apiBase}/wedding-projects/${projectId}/exports/${kind}?format=${format}`;
    downloading.value = `${kind}-${format}`;
    try {
      let response = await fetch(url, {
        headers: auth.accessToken
          ? { Authorization: `Bearer ${auth.accessToken}` }
          : undefined,
      });
      if (response.status === 401 && (await auth.refresh())) {
        response = await fetch(url, {
          headers: { Authorization: `Bearer ${auth.accessToken}` },
        });
      }
      if (!response.ok) {
        throw new Error(
          response.status === 403
            ? 'Bạn không có quyền xuất dữ liệu này.'
            : 'Xuất file không thành công. Vui lòng thử lại.',
        );
      }
      const blob = await response.blob();
      const disposition = response.headers.get('content-disposition') ?? '';
      const match = disposition.match(/filename\*?=(?:UTF-8'')?"?([^";]+)"?/i);
      const filename = match?.[1]
        ? decodeURIComponent(match[1])
        : `${kind}.${format}`;
      const objectUrl = URL.createObjectURL(blob);
      const link = document.createElement('a');
      link.href = objectUrl;
      link.download = filename;
      document.body.appendChild(link);
      link.click();
      link.remove();
      URL.revokeObjectURL(objectUrl);
    } finally {
      downloading.value = null;
    }
  }

  return { download, downloading };
}
