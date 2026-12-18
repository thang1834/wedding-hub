<script setup lang="ts">
import type { GuideDetail } from '~/types/marketplace';

// Guide article (SSR, SEO). The body is plain text from the API and is
// rendered as paragraphs — never as raw HTML — so guide content cannot
// inject markup into the page.
const route = useRoute();
const slug = String(route.params.slug);
const api = useApi();
const demo = isDemoMode();
const config = useRuntimeConfig();
const siteUrl = (config.public.siteUrl as string).replace(/\/$/, '');

const { data: guide, pending, refresh } = await useAsyncData<GuideDetail | null>(
  `guide-${slug}`,
  async () => {
    if (demo) return demoGuideDetail(slug);
    try {
      return await api.get<GuideDetail>(
        `/marketplace/guides/${encodeURIComponent(slug)}`,
        { auth: false },
      );
    } catch {
      return null;
    }
  },
);

useSeoMeta({
  title: () => guide.value?.title ?? 'Cẩm nang cưới',
  description: () =>
    guide.value?.excerpt ?? 'Cẩm nang chuẩn bị đám cưới trên Wedding Hub.',
  ogTitle: () =>
    guide.value ? `${guide.value.title} | Wedding Hub` : 'Cẩm nang cưới',
  ogDescription: () => guide.value?.excerpt ?? undefined,
  ogType: 'article',
  ogUrl: `${siteUrl}/cam-nang/${slug}`,
  ogLocale: 'vi_VN',
  ogImage: () => guide.value?.coverUrl ?? undefined,
  articlePublishedTime: () => guide.value?.publishedAt ?? undefined,
  robots: () => (guide.value ? undefined : 'noindex'),
});

const { categories } = useReferenceData();
const categoryLabels = computed(() => labelMap(categories.data.value));

const paragraphs = computed(() =>
  (guide.value?.body ?? '')
    .split(/\n{2,}/)
    .map((paragraph) => paragraph.trim())
    .filter(Boolean),
);
</script>

<template>
  <div class="mx-auto w-full max-w-3xl px-4 py-10 sm:px-6">
    <nav aria-label="Đường dẫn" class="text-sm text-(--wh-text-muted)">
      <NuxtLink to="/" class="hover:text-(--wh-brand)">Trang chủ</NuxtLink>
      <span aria-hidden="true"> / </span>
      <NuxtLink to="/cam-nang" class="hover:text-(--wh-brand)">Cẩm nang cưới</NuxtLink>
      <span aria-hidden="true"> / </span>
      <span aria-current="page">{{ guide?.title ?? 'Bài viết' }}</span>
    </nav>

    <div v-if="pending" class="mt-8 space-y-4" aria-busy="true">
      <USkeleton class="h-10 w-3/4" />
      <USkeleton class="h-64 w-full" />
    </div>

    <div
      v-else-if="!guide"
      class="mt-10 rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-8 text-center"
    >
      <h1 class="text-2xl font-bold">Không tìm thấy bài viết</h1>
      <p class="mx-auto mt-2 max-w-md text-(--wh-text-muted)">
        Bài cẩm nang này không tồn tại, chưa được xuất bản, hoặc máy chủ đang
        tạm thời không phản hồi.
      </p>
      <div class="mt-5 flex flex-wrap justify-center gap-2">
        <UButton color="primary" @click="refresh()">Thử lại</UButton>
        <UButton to="/cam-nang" color="neutral" variant="outline">
          Xem cẩm nang khác
        </UButton>
      </div>
    </div>

    <article v-else class="mt-6">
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
        <UBadge v-for="tag in guide.tags ?? []" :key="tag" color="neutral" variant="outline">
          {{ tag }}
        </UBadge>
      </div>
      <h1 class="mt-3 text-3xl font-bold leading-tight sm:text-4xl">
        {{ guide.title }}
      </h1>
      <p v-if="guide.excerpt" class="mt-3 text-lg text-(--wh-text-muted)">
        {{ guide.excerpt }}
      </p>
      <p v-if="guide.publishedAt" class="mt-3 text-sm text-(--wh-text-muted)">
        Xuất bản {{ formatDate(guide.publishedAt) }}
      </p>
      <img
        v-if="guide.coverUrl"
        :src="guide.coverUrl"
        :alt="`Ảnh bìa bài ${guide.title}`"
        class="mt-6 h-72 w-full rounded-2xl object-cover"
      />
      <div class="mt-8 space-y-4 leading-relaxed">
        <p v-for="(paragraph, index) in paragraphs" :key="index" class="whitespace-pre-line">
          {{ paragraph }}
        </p>
        <p v-if="paragraphs.length === 0" class="text-(--wh-text-muted)">
          Nội dung bài viết đang được cập nhật.
        </p>
      </div>

      <section class="mt-12 rounded-2xl bg-(--wh-brand-soft) p-6">
        <h2 class="text-xl font-bold">Tìm nhà cung cấp cho hạng mục này</h2>
        <p class="mt-1 text-(--wh-text-muted)">
          So sánh nhà cung cấp, xem giá và gửi yêu cầu báo giá miễn phí.
        </p>
        <UButton
          :to="{
            path: '/nha-cung-cap',
            query: guide.category ? { category: guide.category } : undefined,
          }"
          color="primary"
          size="lg"
          class="mt-4"
        >
          Xem nhà cung cấp
        </UButton>
      </section>
    </article>
  </div>
</template>
