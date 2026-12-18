<script setup lang="ts">
import type { CategoryProvinceLanding } from '~/types/marketplace';

// SEO landing per category + province (SSR): vendor listings plus related
// guides. Names resolve through reference data so the H1/meta read in
// Vietnamese even when the API is unreachable.
const route = useRoute();
const categorySlug = String(route.params.category);
const provinceSlug = String(route.params.province);
const api = useApi();
const config = useRuntimeConfig();
const siteUrl = (config.public.siteUrl as string).replace(/\/$/, '');

const { categories, provinces } = useReferenceData();
const categoryLabels = computed(() => labelMap(categories.data.value));
const provinceLabels = computed(() => labelMap(provinces.data.value));
const categoryName = computed(() =>
  codeLabel(categoryLabels.value, categorySlug),
);
const provinceName = computed(() =>
  codeLabel(provinceLabels.value, provinceSlug),
);

const { data, pending, refresh } = await useAsyncData<CategoryProvinceLanding | null>(
  `landing-${categorySlug}-${provinceSlug}`,
  async () => {
    try {
      return await api.get<CategoryProvinceLanding>(
        `/marketplace/categories/${encodeURIComponent(categorySlug)}/provinces/${encodeURIComponent(provinceSlug)}`,
        { auth: false },
      );
    } catch {
      return null;
    }
  },
);

const vendors = computed(() => data.value?.vendors ?? []);
const guides = computed(() => data.value?.guides ?? []);

useSeoMeta({
  title: () => `${categoryName.value} tại ${provinceName.value}`,
  description: () =>
    `Danh sách ${categoryName.value.toLowerCase()} tại ${provinceName.value}: giá tham khảo, đánh giá, gói dịch vụ và khu vực phục vụ trên Wedding Hub.`,
  ogTitle: () =>
    `${categoryName.value} tại ${provinceName.value} | Wedding Hub`,
  ogDescription: () =>
    `Tìm ${categoryName.value.toLowerCase()} uy tín tại ${provinceName.value} và gửi yêu cầu báo giá miễn phí.`,
  ogType: 'website',
  ogUrl: `${siteUrl}/kham-pha/${categorySlug}/${provinceSlug}`,
  ogLocale: 'vi_VN',
});

// Cross-links to sibling landings help couples (and crawlers) move around.
const otherProvinces = computed(() =>
  (provinces.data.value ?? []).filter((province) => province.code !== provinceSlug),
);
const otherCategories = computed(() =>
  (categories.data.value ?? []).filter((category) => category.code !== categorySlug),
);
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6">
    <nav aria-label="Đường dẫn" class="text-sm text-(--wh-text-muted)">
      <NuxtLink to="/" class="hover:text-(--wh-brand)">Trang chủ</NuxtLink>
      <span aria-hidden="true"> / </span>
      <NuxtLink to="/nha-cung-cap" class="hover:text-(--wh-brand)">
        Nhà cung cấp
      </NuxtLink>
      <span aria-hidden="true"> / </span>
      <span aria-current="page">{{ categoryName }} tại {{ provinceName }}</span>
    </nav>

    <h1 class="mt-3 text-3xl font-bold sm:text-4xl">
      {{ categoryName }} tại {{ provinceName }}
    </h1>
    <p class="mt-2 max-w-2xl text-(--wh-text-muted)">
      Các nhà cung cấp {{ categoryName.toLowerCase() }} đang phục vụ tại
      {{ provinceName }}. Xem gói dịch vụ, giá tham khảo và đánh giá, rồi gửi
      yêu cầu báo giá theo ngày cưới của bạn.
    </p>
    <div class="mt-4 flex flex-wrap gap-2">
      <UButton
        :to="{
          path: '/nha-cung-cap',
          query: { category: categorySlug, province: provinceSlug },
        }"
        color="primary"
      >
        Lọc thêm theo ngân sách và ngày
      </UButton>
    </div>

    <section aria-labelledby="nha-cung-cap-heading" class="mt-10">
      <h2 id="nha-cung-cap-heading" class="sr-only">
        Nhà cung cấp {{ categoryName }} tại {{ provinceName }}
      </h2>
      <div v-if="pending" class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3" aria-busy="true">
        <USkeleton v-for="n in 6" :key="n" class="h-72 w-full" />
      </div>
      <div
        v-else-if="!data"
        class="rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-6 text-center"
      >
        <p class="text-(--wh-text-muted)">
          Chưa tải được danh sách nhà cung cấp cho địa bàn này.
        </p>
        <UButton class="mt-4" color="primary" @click="refresh()">Thử lại</UButton>
      </div>
      <p
        v-else-if="vendors.length === 0"
        class="rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-6 text-center text-(--wh-text-muted)"
      >
        Chưa có nhà cung cấp {{ categoryName.toLowerCase() }} nào công khai hồ
        sơ tại {{ provinceName }}. Hãy thử tìm ở tỉnh thành lân cận hoặc xem
        toàn bộ danh sách nhà cung cấp.
      </p>
      <div v-else class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <MarketplaceVendorCard
          v-for="vendor in vendors"
          :key="vendor.id"
          :vendor="vendor"
          :category-labels="categoryLabels"
          :province-labels="provinceLabels"
        />
      </div>
    </section>

    <section v-if="guides.length > 0" aria-labelledby="cam-nang-heading" class="mt-14">
      <h2 id="cam-nang-heading" class="text-2xl font-bold">
        Cẩm nang {{ categoryName.toLowerCase() }}
      </h2>
      <div class="mt-5 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <article
          v-for="guide in guides"
          :key="guide.slug"
          class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5 transition hover:border-(--wh-brand)"
        >
          <h3 class="font-semibold">
            <NuxtLink :to="`/cam-nang/${guide.slug}`" class="hover:text-(--wh-brand)">
              {{ guide.title }}
            </NuxtLink>
          </h3>
          <p v-if="guide.excerpt" class="mt-1 line-clamp-3 text-sm text-(--wh-text-muted)">
            {{ guide.excerpt }}
          </p>
        </article>
      </div>
    </section>

    <section aria-labelledby="kham-pha-them-heading" class="mt-14">
      <h2 id="kham-pha-them-heading" class="text-2xl font-bold">Khám phá thêm</h2>
      <h3 class="mt-5 font-semibold">
        {{ categoryName }} ở tỉnh thành khác
      </h3>
      <ul class="mt-2 flex flex-wrap gap-2">
        <li v-for="province in otherProvinces" :key="province.code">
          <NuxtLink
            :to="`/kham-pha/${categorySlug}/${province.code}`"
            class="inline-block rounded-full border border-(--wh-border) bg-(--wh-surface-muted) px-3 py-1 text-sm hover:border-(--wh-brand) hover:text-(--wh-brand)"
          >
            {{ province.nameVi }}
          </NuxtLink>
        </li>
      </ul>
      <h3 class="mt-6 font-semibold">Dịch vụ khác tại {{ provinceName }}</h3>
      <ul class="mt-2 flex flex-wrap gap-2">
        <li v-for="category in otherCategories" :key="category.code">
          <NuxtLink
            :to="`/kham-pha/${category.code}/${provinceSlug}`"
            class="inline-block rounded-full border border-(--wh-border) bg-(--wh-surface-muted) px-3 py-1 text-sm hover:border-(--wh-brand) hover:text-(--wh-brand)"
          >
            {{ category.nameVi }}
          </NuxtLink>
        </li>
      </ul>
    </section>
  </div>
</template>
