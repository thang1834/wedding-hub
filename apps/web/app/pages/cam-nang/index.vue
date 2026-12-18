<script setup lang="ts">
import type { GuideSummary } from '~/types/marketplace';

// Wedding guides index (SSR, SEO): filter by category / keyword.
const route = useRoute();
const api = useApi();
const demo = isDemoMode();
const config = useRuntimeConfig();
const siteUrl = (config.public.siteUrl as string).replace(/\/$/, '');

useSeoMeta({
  title: 'Cẩm nang cưới',
  description:
    'Cẩm nang chuẩn bị đám cưới: kinh nghiệm chọn nhà cung cấp, dự toán ngân sách, nghi lễ vùng miền và checklist cho cặp đôi Việt.',
  ogTitle: 'Cẩm nang cưới | Wedding Hub',
  ogDescription:
    'Kinh nghiệm thực tế để chuẩn bị đám cưới gọn gàng và đúng ngân sách.',
  ogType: 'website',
  ogUrl: `${siteUrl}/cam-nang`,
  ogLocale: 'vi_VN',
});

const { categories } = useReferenceData();
const categoryLabels = computed(() => labelMap(categories.data.value));

const filters = reactive({
  q: typeof route.query.q === 'string' ? route.query.q : '',
  category: typeof route.query.category === 'string' ? route.query.category : '',
});
const appliedKey = ref('');

const { data, pending, refresh } = await useAsyncData<{
  items: GuideSummary[];
  error: string | null;
}>(
  'marketplace-guides',
  async () => {
    if (demo) {
      return {
        items: demoGuideList({ q: filters.q, category: filters.category }),
        error: null,
      };
    }
    try {
      const payload = await api.get<{ items: GuideSummary[] }>(
        '/marketplace/guides',
        {
          auth: false,
          query: {
            q: optionalText(filters.q),
            category: optionalText(filters.category),
          },
        },
      );
      return { items: payload.items ?? [], error: null };
    } catch (err) {
      return {
        items: [],
        error: errorMessage(err, 'Không tải được danh sách cẩm nang.'),
      };
    }
  },
  { watch: [appliedKey] },
);

function applyFilters() {
  appliedKey.value = JSON.stringify(filters);
}
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6">
    <nav aria-label="Đường dẫn" class="text-sm text-(--wh-text-muted)">
      <NuxtLink to="/" class="hover:text-(--wh-brand)">Trang chủ</NuxtLink>
      <span aria-hidden="true"> / </span>
      <span aria-current="page">Cẩm nang cưới</span>
    </nav>
    <h1 class="mt-3 text-3xl font-bold sm:text-4xl">Cẩm nang cưới</h1>
    <p class="mt-2 max-w-2xl text-(--wh-text-muted)">
      Kinh nghiệm chọn nhà cung cấp, dự toán ngân sách và chuẩn bị nghi lễ —
      viết cho cặp đôi Việt, theo từng hạng mục dịch vụ.
    </p>

    <form
      class="mt-8 flex flex-wrap items-end gap-3 rounded-2xl border border-(--wh-border) bg-(--wh-surface-muted) p-4"
      aria-label="Lọc cẩm nang"
      @submit.prevent="applyFilters"
    >
      <div class="min-w-56 flex-1">
        <label class="wh-label" for="guide-q">Tìm bài viết</label>
        <input
          id="guide-q"
          v-model="filters.q"
          type="search"
          class="wh-input"
          placeholder="Ví dụ: chọn studio, ngân sách tiệc…"
        />
      </div>
      <div class="min-w-48">
        <label class="wh-label" for="guide-category">Hạng mục</label>
        <select id="guide-category" v-model="filters.category" class="wh-input">
          <option value="">Mọi hạng mục</option>
          <option
            v-for="category in categories.data.value ?? []"
            :key="category.code"
            :value="category.code"
          >
            {{ category.nameVi }}
          </option>
        </select>
      </div>
      <UButton type="submit" color="primary" icon="i-lucide-search" :loading="pending">
        Tìm kiếm
      </UButton>
    </form>

    <div v-if="pending" class="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-3" aria-busy="true">
      <USkeleton v-for="n in 6" :key="n" class="h-44 w-full" />
    </div>
    <UAlert
      v-else-if="data?.error"
      class="mt-8"
      color="error"
      variant="soft"
      icon="i-lucide-circle-alert"
      :title="data.error"
      role="alert"
      :actions="[{ label: 'Thử lại', onClick: () => refresh() }]"
    />
    <p
      v-else-if="(data?.items.length ?? 0) === 0"
      class="mt-8 rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-6 text-center text-(--wh-text-muted)"
    >
      Chưa có bài cẩm nang nào khớp tìm kiếm của bạn.
    </p>
    <div v-else class="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
      <article
        v-for="guide in data?.items ?? []"
        :key="guide.slug"
        class="flex h-full flex-col overflow-hidden rounded-2xl border border-(--wh-border) bg-(--wh-surface) transition hover:border-(--wh-brand) hover:shadow-sm"
      >
        <NuxtLink :to="`/cam-nang/${guide.slug}`" class="block">
          <img
            v-if="guide.coverUrl"
            :src="guide.coverUrl"
            :alt="`Ảnh bìa bài ${guide.title}`"
            class="h-40 w-full object-cover"
            loading="lazy"
          />
          <span
            v-else
            class="flex h-40 w-full items-center justify-center bg-(--wh-brand-soft) text-(--wh-brand)"
            aria-hidden="true"
          >
            <UIcon name="i-lucide-book-open" class="size-10" />
          </span>
        </NuxtLink>
        <div class="flex flex-1 flex-col p-5">
          <div class="flex flex-wrap gap-1.5">
            <UBadge v-if="guide.category" color="primary" variant="soft">
              {{ codeLabel(categoryLabels, guide.category) }}
            </UBadge>
            <UBadge v-if="guide.region" color="neutral" variant="soft">
              {{ regionLabel(guide.region) }}
            </UBadge>
            <UBadge v-if="guide.isDemo" color="neutral" variant="solid">
              Dữ liệu demo
            </UBadge>
          </div>
          <h2 class="mt-2 font-semibold">
            <NuxtLink :to="`/cam-nang/${guide.slug}`" class="hover:text-(--wh-brand)">
              {{ guide.title }}
            </NuxtLink>
          </h2>
          <p v-if="guide.excerpt" class="mt-1 line-clamp-3 text-sm text-(--wh-text-muted)">
            {{ guide.excerpt }}
          </p>
          <p v-if="guide.publishedAt" class="mt-auto pt-3 text-xs text-(--wh-text-muted)">
            {{ formatDate(guide.publishedAt) }}
          </p>
        </div>
      </article>
    </div>
  </div>
</template>
