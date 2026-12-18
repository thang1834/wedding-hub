<script setup lang="ts">
import type { VendorCard } from '~/types/marketplace';

/** Public shortlist items are vendor cards carrying the couple's note. */
type ShortlistItem = VendorCard & {
  note?: string | null;
  favoriteId?: string;
};

// Public read-only shortlist shared by a couple (SSR). No account needed;
// the token in the link is the only credential, so the page is noindex.
const route = useRoute();
const token = String(route.params.token);
const api = useApi();

useSeoMeta({
  title: 'Danh sách nhà cung cấp được chia sẻ',
  description:
    'Danh sách rút gọn nhà cung cấp dịch vụ cưới được cặp đôi chia sẻ trên Wedding Hub.',
  robots: 'noindex, nofollow',
});

const { categories, provinces } = useReferenceData();
const categoryLabels = computed(() => labelMap(categories.data.value));
const provinceLabels = computed(() => labelMap(provinces.data.value));

const { data, pending, refresh } = await useAsyncData<{
  items: ShortlistItem[];
  error: string | null;
}>(
  `shortlist-${token}`,
  async () => {
    try {
      const payload = await api.get<ShortlistItem[] | { items: ShortlistItem[] }>(
        `/public/shortlists/${encodeURIComponent(token)}`,
        { auth: false },
      );
      return {
        items: Array.isArray(payload) ? payload : (payload.items ?? []),
        error: null,
      };
    } catch (err) {
      return {
        items: [],
        error: errorMessage(
          err,
          'Liên kết chia sẻ không còn hiệu lực hoặc máy chủ đang tạm thời không phản hồi.',
        ),
      };
    }
  },
);
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6">
    <h1 class="text-3xl font-bold">Danh sách nhà cung cấp được chia sẻ</h1>
    <p class="mt-2 max-w-2xl text-(--wh-text-muted)">
      Cặp đôi đã chia sẻ danh sách rút gọn này với bạn. Bấm vào từng nhà cung
      cấp để xem gói dịch vụ, giá và đánh giá chi tiết.
    </p>

    <div v-if="pending" class="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-3" aria-busy="true">
      <USkeleton v-for="n in 3" :key="n" class="h-72 w-full" />
    </div>
    <div
      v-else-if="data?.error"
      class="mt-8 rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-8 text-center"
    >
      <p class="text-(--wh-text-muted)">{{ data.error }}</p>
      <UButton class="mt-4" color="primary" @click="refresh()">Thử lại</UButton>
    </div>
    <p
      v-else-if="(data?.items.length ?? 0) === 0"
      class="mt-8 rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-6 text-center text-(--wh-text-muted)"
    >
      Danh sách được chia sẻ hiện chưa có nhà cung cấp nào.
    </p>
    <div v-else class="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
      <div v-for="item in data?.items ?? []" :key="item.favoriteId ?? item.id" class="space-y-2">
        <MarketplaceVendorCard
          :vendor="item"
          :category-labels="categoryLabels"
          :province-labels="provinceLabels"
        />
        <p
          v-if="item.note"
          class="rounded-xl bg-(--wh-accent-soft) px-3 py-2 text-sm"
        >
          <span class="font-medium">Ghi chú của cặp đôi:</span> {{ item.note }}
        </p>
      </div>
    </div>

    <section class="mt-14 rounded-2xl bg-(--wh-brand-soft) p-6 sm:p-8">
      <h2 class="text-xl font-bold">Bạn cũng đang chuẩn bị đám cưới?</h2>
      <p class="mt-1 max-w-2xl text-(--wh-text-muted)">
        Tạo kế hoạch cưới miễn phí, lưu nhà cung cấp yêu thích và gửi yêu cầu
        báo giá tới nhiều nơi cùng lúc.
      </p>
      <div class="mt-4 flex flex-wrap gap-2">
        <UButton to="/dang-ky" color="primary" size="lg">Tạo tài khoản</UButton>
        <UButton to="/nha-cung-cap" color="neutral" variant="outline" size="lg">
          Xem nhà cung cấp
        </UButton>
      </div>
    </section>
  </div>
</template>
