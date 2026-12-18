<script setup lang="ts">
import type { Favorite } from '~/types/marketplace';

// Favorites / shortlist (GĐ2): saved vendors per wedding project, notes,
// side-by-side comparison, shareable read-only link and RFQ hand-off.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Nhà cung cấp yêu thích', robots: 'noindex' });

const api = useApi();
const toast = useToast();
const config = useRuntimeConfig();
const siteUrl = (config.public.siteUrl as string).replace(/\/$/, '');
const { categories, provinces } = useReferenceData();
const categoryLabels = computed(() => labelMap(categories.data.value));
const provinceLabels = computed(() => labelMap(provinces.data.value));
const {
  projects,
  selectedProjectId,
  selectedProject,
  loading: projectsLoading,
  error: projectsError,
  load: loadProjects,
} = useMyProjects();

const favorites = ref<Favorite[]>([]);
const loading = ref(true);
const loadError = ref<unknown>(null);
const removingId = ref<string | null>(null);
const compareIds = ref<Set<string>>(new Set());
const shareUrl = ref<string | null>(null);
const sharing = ref(false);
const shareError = ref<string | null>(null);

async function loadFavorites() {
  loading.value = true;
  loadError.value = null;
  try {
    await loadProjects();
    const project = selectedProject.value;
    if (!project) {
      favorites.value = [];
      return;
    }
    const payload = await api.get<Favorite[] | { items: Favorite[] }>(
      `/wedding-projects/${project.id}/favorites`,
    );
    favorites.value = Array.isArray(payload) ? payload : (payload.items ?? []);
    compareIds.value = new Set(
      [...compareIds.value].filter((id) =>
        favorites.value.some((favorite) => favorite.id === id),
      ),
    );
  } catch (err) {
    loadError.value = err;
  } finally {
    loading.value = false;
  }
}

watch(selectedProjectId, () => {
  shareUrl.value = null;
  loadFavorites();
});
onMounted(loadFavorites);

async function removeFavorite(favorite: Favorite) {
  const project = selectedProject.value;
  if (!project) return;
  removingId.value = favorite.id;
  try {
    await api.request(`/wedding-projects/${project.id}/favorites/${favorite.id}`, {
      method: 'DELETE',
    });
    favorites.value = favorites.value.filter((item) => item.id !== favorite.id);
    toast.add({
      title: `Đã bỏ "${favorite.vendor?.name ?? 'nhà cung cấp'}" khỏi yêu thích`,
      color: 'success',
    });
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Không bỏ được khỏi danh sách yêu thích.'),
      color: 'error',
    });
  } finally {
    removingId.value = null;
  }
}

function toggleCompare(favoriteId: string) {
  const next = new Set(compareIds.value);
  if (next.has(favoriteId)) next.delete(favoriteId);
  else next.add(favoriteId);
  compareIds.value = next;
}

const compared = computed(() =>
  favorites.value.filter(
    (favorite) => compareIds.value.has(favorite.id) && favorite.vendor,
  ),
);
const rfqVendors = computed(() =>
  compared.value
    .map((favorite) => favorite.vendor!)
    .map((vendor) => ({ organizationId: vendor.organizationId, name: vendor.name })),
);

async function createShareLink() {
  const project = selectedProject.value;
  if (!project) return;
  sharing.value = true;
  shareError.value = null;
  try {
    const result = await api.post<{ token: string; path?: string }>(
      `/wedding-projects/${project.id}/favorites/share`,
    );
    const path = result.path ?? `/shortlist/${result.token}`;
    shareUrl.value = path.startsWith('http') ? path : `${siteUrl}${path}`;
    toast.add({ title: 'Đã tạo liên kết chia sẻ', color: 'success' });
  } catch (err) {
    shareError.value = errorMessage(err, 'Không tạo được liên kết chia sẻ.');
  } finally {
    sharing.value = false;
  }
}

async function copyShareLink() {
  if (!shareUrl.value) return;
  try {
    await navigator.clipboard.writeText(shareUrl.value);
    toast.add({ title: 'Đã sao chép liên kết chia sẻ', color: 'success' });
  } catch {
    toast.add({
      title: 'Không sao chép tự động được',
      description: 'Hãy chọn và sao chép liên kết thủ công.',
      color: 'warning',
    });
  }
}
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6">
    <nav aria-label="Đường dẫn" class="text-sm text-(--wh-text-muted)">
      <NuxtLink to="/ke-hoach" class="hover:text-(--wh-brand)">Kế hoạch cưới</NuxtLink>
      <span aria-hidden="true"> / </span>
      <span aria-current="page">Nhà cung cấp yêu thích</span>
    </nav>
    <h1 class="mt-3 text-3xl font-bold">Nhà cung cấp yêu thích</h1>
    <p class="mt-2 max-w-2xl text-(--wh-text-muted)">
      Danh sách rút gọn của kế hoạch cưới: so sánh các nhà cung cấp cạnh nhau,
      chia sẻ cho hai nhà cùng xem, hoặc gửi yêu cầu báo giá chung.
    </p>
    <div class="mt-4 flex flex-wrap gap-2">
      <UButton to="/nha-cung-cap" color="primary" icon="i-lucide-search">
        Tìm thêm nhà cung cấp
      </UButton>
      <UButton to="/ke-hoach/yeu-cau-bao-gia" color="neutral" variant="outline" icon="i-lucide-file-text">
        Yêu cầu báo giá của tôi
      </UButton>
    </div>

    <UAlert
      v-if="projectsError"
      class="mt-6"
      color="error"
      variant="soft"
      icon="i-lucide-circle-alert"
      :title="projectsError"
      role="alert"
    />
    <div
      v-else-if="!projectsLoading && projects.length === 0"
      class="mt-8 rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-6 text-center"
    >
      <p class="text-(--wh-text-muted)">
        Bạn chưa có kế hoạch cưới nào. Danh sách yêu thích gắn với một kế
        hoạch cưới cụ thể.
      </p>
      <UButton to="/ke-hoach" color="primary" class="mt-4">Tạo kế hoạch cưới</UButton>
    </div>

    <template v-else>
      <div class="mt-8 flex flex-wrap items-end gap-3">
        <div class="w-full max-w-sm">
          <label class="wh-label" for="favorite-project-select">Kế hoạch cưới</label>
          <select id="favorite-project-select" v-model="selectedProjectId" class="wh-input">
            <option v-for="project in projects" :key="project.id" :value="project.id">
              {{ project.title }}
            </option>
          </select>
        </div>
        <UButton
          color="neutral"
          variant="outline"
          icon="i-lucide-share-2"
          :loading="sharing"
          :disabled="sharing || favorites.length === 0"
          @click="createShareLink"
        >
          Tạo liên kết chia sẻ
        </UButton>
      </div>

      <UAlert
        v-if="shareError"
        class="mt-4"
        color="error"
        variant="soft"
        icon="i-lucide-circle-alert"
        :title="shareError"
        role="alert"
      />
      <div
        v-if="shareUrl"
        class="mt-4 flex flex-wrap items-center gap-2 rounded-2xl border border-(--wh-border) bg-(--wh-surface-muted) p-4"
      >
        <p class="w-full text-sm text-(--wh-text-muted)">
          Ai có liên kết này đều xem được danh sách rút gọn (chỉ xem, không sửa
          được). Hãy chỉ gửi cho người thân.
        </p>
        <input
          :value="shareUrl"
          readonly
          class="wh-input min-w-64 flex-1"
          aria-label="Liên kết chia sẻ danh sách yêu thích"
          @focus="($event.target as HTMLInputElement).select()"
        />
        <UButton color="primary" icon="i-lucide-copy" @click="copyShareLink">
          Sao chép
        </UButton>
      </div>

      <div class="mt-8">
        <PlanningState
          :loading="loading"
          :error="loadError"
          :empty="favorites.length === 0"
          empty-text="Chưa có nhà cung cấp yêu thích nào trong kế hoạch này. Bấm biểu tượng trái tim ở danh sách nhà cung cấp để lưu lại."
          error-fallback="Không tải được danh sách yêu thích."
          @retry="loadFavorites"
        >
          <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
            <div v-for="favorite in favorites" :key="favorite.id" class="space-y-2">
              <MarketplaceVendorCard
                v-if="favorite.vendor"
                :vendor="favorite.vendor"
                :category-labels="categoryLabels"
                :province-labels="provinceLabels"
              >
                <template #actions>
                  <div class="mt-3 flex flex-wrap items-center gap-2">
                    <label class="flex cursor-pointer items-center gap-2 text-sm font-medium">
                      <input
                        type="checkbox"
                        class="size-4 accent-(--wh-brand)"
                        :checked="compareIds.has(favorite.id)"
                        @change="toggleCompare(favorite.id)"
                      />
                      So sánh / xin báo giá
                    </label>
                    <UButton
                      class="ml-auto"
                      color="error"
                      variant="ghost"
                      size="sm"
                      icon="i-lucide-trash-2"
                      :loading="removingId === favorite.id"
                      @click="removeFavorite(favorite)"
                    >
                      Bỏ lưu
                    </UButton>
                  </div>
                </template>
              </MarketplaceVendorCard>
              <article
                v-else
                class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-4"
              >
                <p class="font-medium">Nhà cung cấp đã lưu</p>
                <p class="mt-1 text-sm text-(--wh-text-muted)">
                  Hồ sơ nhà cung cấp hiện không còn công khai.
                </p>
                <UButton
                  class="mt-3"
                  color="error"
                  variant="ghost"
                  size="sm"
                  icon="i-lucide-trash-2"
                  :loading="removingId === favorite.id"
                  @click="removeFavorite(favorite)"
                >
                  Bỏ lưu
                </UButton>
              </article>
              <p
                v-if="favorite.note"
                class="rounded-xl bg-(--wh-accent-soft) px-3 py-2 text-sm"
              >
                <span class="font-medium">Ghi chú:</span> {{ favorite.note }}
              </p>
            </div>
          </div>
        </PlanningState>
      </div>

      <!-- Side-by-side comparison -->
      <section v-if="compared.length >= 2" aria-labelledby="so-sanh-heading" class="mt-14">
        <h2 id="so-sanh-heading" class="text-2xl font-bold">So sánh nhà cung cấp đã chọn</h2>
        <div class="mt-5 overflow-x-auto rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-2">
          <table class="wh-table min-w-[640px]">
            <thead>
              <tr>
                <th scope="col" class="w-40">Tiêu chí</th>
                <th v-for="favorite in compared" :key="favorite.id" scope="col">
                  <NuxtLink
                    :to="`/nha-cung-cap/${favorite.vendor!.slug}`"
                    class="text-base font-bold text-(--wh-text) hover:text-(--wh-brand)"
                  >
                    {{ favorite.vendor!.name }}
                  </NuxtLink>
                  <span class="mt-1 flex flex-wrap gap-1">
                    <UBadge v-if="favorite.vendor!.featured" color="warning" variant="soft">
                      Quảng cáo
                    </UBadge>
                    <UBadge v-if="favorite.vendor!.isDemo" color="neutral" variant="soft">
                      Dữ liệu demo
                    </UBadge>
                    <UBadge v-if="favorite.vendor!.verified" color="success" variant="soft">
                      Đã xác minh
                    </UBadge>
                  </span>
                </th>
              </tr>
            </thead>
            <tbody>
              <tr>
                <th scope="row">Giá từ</th>
                <td
                  v-for="favorite in compared"
                  :key="favorite.id"
                  class="num font-semibold text-(--wh-brand)"
                >
                  {{ priceFromText(favorite.vendor!.priceFromVnd) }}
                </td>
              </tr>
              <tr>
                <th scope="row">Đánh giá</th>
                <td v-for="favorite in compared" :key="favorite.id">
                  {{ ratingText(favorite.vendor!.ratingAverage, favorite.vendor!.ratingCount) }}
                </td>
              </tr>
              <tr>
                <th scope="row">Địa bàn</th>
                <td v-for="favorite in compared" :key="favorite.id">
                  {{
                    [
                      favorite.vendor!.district,
                      codeLabel(provinceLabels, favorite.vendor!.province),
                    ]
                      .filter(Boolean)
                      .join(', ') || '—'
                  }}
                </td>
              </tr>
              <tr>
                <th scope="row">Danh mục</th>
                <td v-for="favorite in compared" :key="favorite.id">
                  {{
                    (favorite.vendor!.categories ?? [])
                      .map((category) => codeLabel(categoryLabels, category))
                      .join(', ') || '—'
                  }}
                </td>
              </tr>
              <tr>
                <th scope="row">Phong cách</th>
                <td v-for="favorite in compared" :key="favorite.id">
                  {{
                    (favorite.vendor!.styles ?? []).map(styleLabel).join(', ') ||
                    '—'
                  }}
                </td>
              </tr>
              <tr>
                <th scope="row">Khu vực phục vụ</th>
                <td v-for="favorite in compared" :key="favorite.id">
                  {{
                    (favorite.vendor!.serviceAreas ?? [])
                      .map((area) => codeLabel(provinceLabels, area))
                      .join(', ') || '—'
                  }}
                </td>
              </tr>
              <tr>
                <th scope="row">Ghi chú của bạn</th>
                <td v-for="favorite in compared" :key="favorite.id">
                  {{ favorite.note || '—' }}
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </section>
      <p
        v-else-if="favorites.length >= 2"
        class="mt-10 text-sm text-(--wh-text-muted)"
      >
        Tích chọn từ hai nhà cung cấp trở lên để so sánh cạnh nhau và gửi yêu
        cầu báo giá chung.
      </p>

      <!-- RFQ for compared/selected -->
      <section
        v-if="rfqVendors.length > 0"
        aria-labelledby="rfq-yeu-thich-heading"
        class="mt-14 rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5 sm:p-6"
      >
        <h2 id="rfq-yeu-thich-heading" class="text-2xl font-bold">
          Xin báo giá từ nhà cung cấp đã chọn
        </h2>
        <div class="mt-4">
          <MarketplaceRfqForm :vendors="rfqVendors" />
        </div>
      </section>
    </template>
  </div>
</template>
