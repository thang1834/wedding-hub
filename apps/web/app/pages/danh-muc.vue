<script setup lang="ts">
// Public category + province index (SSR, SEO). Vendor listings per
// category arrive with the marketplace phase; this page lists the
// taxonomy itself, honestly, with no placeholder vendors.
const config = useRuntimeConfig();
const siteUrl = (config.public.siteUrl as string).replace(/\/$/, '');

useSeoMeta({
  title: 'Danh mục dịch vụ cưới',
  description:
    'Danh mục dịch vụ cưới trên Wedding Hub: studio ảnh cưới, váy cưới, trang điểm, nhà hàng tiệc cưới, tráp lễ vật, xe hoa và các tỉnh/thành đang phục vụ.',
  ogTitle: 'Danh mục dịch vụ cưới | Wedding Hub',
  ogDescription:
    'Khám phá các nhóm dịch vụ cưới và địa bàn phục vụ trên Wedding Hub.',
  ogType: 'website',
  ogUrl: `${siteUrl}/danh-muc`,
  ogLocale: 'vi_VN',
});

const { categories, provinces } = useReferenceData();
await Promise.all([categories, provinces]);

const sortedCategories = computed(() =>
  [...(categories.data.value ?? [])].sort((a, b) => a.sortOrder - b.sortOrder),
);
const topCategories = computed(() =>
  sortedCategories.value.filter((category) => !category.parentCode),
);
const childrenOf = (code: string) =>
  sortedCategories.value.filter((category) => category.parentCode === code);
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-12 sm:px-6">
    <nav aria-label="Đường dẫn" class="text-sm text-(--wh-text-muted)">
      <NuxtLink to="/" class="hover:text-(--wh-brand)">Trang chủ</NuxtLink>
      <span aria-hidden="true"> / </span>
      <span aria-current="page">Danh mục dịch vụ</span>
    </nav>

    <h1 class="mt-3 text-3xl font-bold sm:text-4xl">Danh mục dịch vụ cưới</h1>
    <p class="mt-2 max-w-2xl text-(--wh-text-muted)">
      Các nhóm dịch vụ cưới trên Wedding Hub. Hồ sơ nhà cung cấp theo từng
      danh mục và địa bàn sẽ mở ở giai đoạn marketplace; hiện tại bạn có thể
      tạo tài khoản để chuẩn bị hồ sơ của mình.
    </p>

    <section aria-labelledby="danh-muc-heading" class="mt-10">
      <h2 id="danh-muc-heading" class="sr-only">Nhóm dịch vụ</h2>
      <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <div v-for="category in topCategories" :key="category.code">
          <CategoryCard :category="category" />
          <ul
            v-if="childrenOf(category.code).length > 0"
            class="mt-2 space-y-1 pl-4 text-sm text-(--wh-text-muted)"
          >
            <li v-for="child in childrenOf(category.code)" :key="child.code">
              {{ child.nameVi }}
            </li>
          </ul>
        </div>
      </div>
      <p v-if="topCategories.length === 0" class="text-(--wh-text-muted)">
        Chưa có danh mục nào. Vui lòng quay lại sau.
      </p>
    </section>

    <section aria-labelledby="dia-ban-heading" class="mt-14">
      <h2 id="dia-ban-heading" class="text-2xl font-bold">Địa bàn phục vụ</h2>
      <p class="mt-1 text-(--wh-text-muted)">
        Tỉnh/thành đang có trong danh mục địa bàn của hệ thống:
      </p>
      <ul class="mt-5 flex flex-wrap gap-2" aria-label="Danh sách tỉnh thành">
        <li
          v-for="province in provinces.data.value ?? []"
          :key="province.code"
          class="rounded-full border border-(--wh-border) bg-(--wh-surface-muted) px-3 py-1 text-sm"
        >
          {{ province.nameVi }}
        </li>
      </ul>
    </section>

    <section class="mt-14 rounded-2xl bg-(--wh-brand-soft) p-6 sm:p-8">
      <h2 class="text-xl font-bold">Bạn là nhà cung cấp dịch vụ cưới?</h2>
      <p class="mt-1 max-w-2xl text-(--wh-text-muted)">
        Tạo tài khoản và tổ chức của bạn ngay từ giai đoạn nền tảng để sẵn
        sàng mở gian hàng khi marketplace ra mắt.
      </p>
      <UButton to="/dang-ky" color="primary" size="lg" class="mt-4">
        Tạo tài khoản
      </UButton>
    </section>
  </div>
</template>
