<script setup lang="ts">
import type { FreelancerCard } from '~/types/marketplace';

// Freelancer directory (SSR): photographers, makeup artists, MCs and
// other independent wedding professionals, filterable by role/province.
const route = useRoute();
const api = useApi();
const config = useRuntimeConfig();
const siteUrl = (config.public.siteUrl as string).replace(/\/$/, '');

useSeoMeta({
  title: 'Nhân sự cưới tự do',
  description:
    'Tìm nhiếp ảnh gia, quay phim, trang điểm, MC, wedding planner và nhân sự cưới tự do theo vai trò và địa bàn trên Wedding Hub.',
  ogTitle: 'Nhân sự cưới tự do | Wedding Hub',
  ogDescription:
    'Hồ sơ nhân sự cưới tự do: kinh nghiệm, phong cách, giá tham khảo và đánh giá.',
  ogType: 'website',
  ogUrl: `${siteUrl}/nhan-su`,
  ogLocale: 'vi_VN',
});

const { provinces } = useReferenceData();
const provinceLabels = computed(() => labelMap(provinces.data.value));

const filters = reactive({
  q: typeof route.query.q === 'string' ? route.query.q : '',
  role: typeof route.query.role === 'string' ? route.query.role : '',
  province: typeof route.query.province === 'string' ? route.query.province : '',
});
const appliedKey = ref('');

const { data, pending, refresh } = await useAsyncData<{
  items: FreelancerCard[];
  error: string | null;
}>(
  'marketplace-freelancers',
  async () => {
    try {
      const payload = await api.get<{ items: FreelancerCard[] }>(
        '/marketplace/freelancers',
        {
          auth: false,
          query: {
            q: optionalText(filters.q),
            role: optionalText(filters.role),
            province: optionalText(filters.province),
          },
        },
      );
      return { items: payload.items ?? [], error: null };
    } catch (err) {
      return {
        items: [],
        error: errorMessage(err, 'Không tải được danh sách nhân sự.'),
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
      <span aria-current="page">Nhân sự tự do</span>
    </nav>
    <h1 class="mt-3 text-3xl font-bold sm:text-4xl">Nhân sự cưới tự do</h1>
    <p class="mt-2 max-w-2xl text-(--wh-text-muted)">
      Nhiếp ảnh gia, quay phim, trang điểm, MC và các chuyên gia độc lập cho
      ngày cưới của bạn.
    </p>

    <form
      class="mt-8 grid items-end gap-3 rounded-2xl border border-(--wh-border) bg-(--wh-surface-muted) p-4 sm:grid-cols-2 lg:grid-cols-4"
      aria-label="Lọc nhân sự"
      @submit.prevent="applyFilters"
    >
      <div class="lg:col-span-2">
        <label class="wh-label" for="freelancer-q">Tìm theo tên</label>
        <input id="freelancer-q" v-model="filters.q" type="search" class="wh-input" />
      </div>
      <div>
        <label class="wh-label" for="freelancer-role">Vai trò</label>
        <select id="freelancer-role" v-model="filters.role" class="wh-input">
          <option
            v-for="option in freelancerRoleOptions"
            :key="option.value"
            :value="option.value"
          >
            {{ option.label }}
          </option>
        </select>
      </div>
      <div>
        <label class="wh-label" for="freelancer-province">Tỉnh / thành</label>
        <select id="freelancer-province" v-model="filters.province" class="wh-input">
          <option value="">Mọi tỉnh thành</option>
          <option
            v-for="province in provinces.data.value ?? []"
            :key="province.code"
            :value="province.code"
          >
            {{ province.nameVi }}
          </option>
        </select>
      </div>
      <UButton type="submit" color="primary" icon="i-lucide-search" :loading="pending">
        Tìm nhân sự
      </UButton>
    </form>

    <div v-if="pending" class="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-3" aria-busy="true">
      <USkeleton v-for="n in 6" :key="n" class="h-64 w-full" />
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
      Chưa có nhân sự nào khớp bộ lọc. Hãy thử vai trò hoặc địa bàn khác.
    </p>
    <div v-else class="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
      <article
        v-for="person in data?.items ?? []"
        :key="person.id"
        class="flex h-full flex-col overflow-hidden rounded-2xl border border-(--wh-border) bg-(--wh-surface) transition hover:border-(--wh-brand) hover:shadow-sm"
      >
        <div class="relative">
          <NuxtLink :to="`/nhan-su/${person.slug}`" class="block">
            <img
              v-if="person.coverUrl"
              :src="person.coverUrl"
              :alt="`Ảnh của ${person.name}`"
              class="h-44 w-full object-cover"
              loading="lazy"
            />
            <span
              v-else
              class="flex h-44 w-full items-center justify-center bg-(--wh-brand-soft) text-(--wh-brand)"
              aria-hidden="true"
            >
              <UIcon name="i-lucide-user-round" class="size-10" />
            </span>
          </NuxtLink>
          <div class="absolute top-2 left-2 flex flex-wrap gap-1">
            <UBadge v-if="person.featured" color="warning" variant="solid">
              Quảng cáo
            </UBadge>
            <UBadge v-if="person.isDemo" color="neutral" variant="solid">
              Dữ liệu demo
            </UBadge>
          </div>
        </div>
        <div class="flex flex-1 flex-col p-4">
          <h2 class="flex flex-wrap items-center gap-2 font-semibold">
            <NuxtLink :to="`/nhan-su/${person.slug}`" class="hover:text-(--wh-brand)">
              {{ person.name }}
            </NuxtLink>
            <UBadge v-if="person.verified" color="success" variant="soft">
              Đã xác minh
            </UBadge>
          </h2>
          <p v-if="person.role" class="mt-0.5 text-sm font-medium text-(--wh-brand)">
            {{ freelancerRoleLabel(person.role) }}
            <template v-if="person.experienceYears">
              · {{ person.experienceYears }} năm kinh nghiệm
            </template>
          </p>
          <p v-if="person.intro" class="mt-1 line-clamp-2 text-sm text-(--wh-text-muted)">
            {{ person.intro }}
          </p>
          <p class="mt-2 flex items-center gap-1 text-sm">
            <UIcon name="i-lucide-star" class="size-4 text-(--wh-accent)" aria-hidden="true" />
            {{ ratingText(person.ratingAverage, person.ratingCount) }}
          </p>
          <p
            v-if="person.province"
            class="mt-1 flex items-center gap-1 text-sm text-(--wh-text-muted)"
          >
            <UIcon name="i-lucide-map-pin" class="size-4" aria-hidden="true" />
            {{ codeLabel(provinceLabels, person.province) }}
          </p>
          <ul
            v-if="(person.styles?.length ?? 0) > 0"
            class="mt-2 flex flex-wrap gap-1"
            aria-label="Phong cách"
          >
            <li
              v-for="style in person.styles"
              :key="style"
              class="rounded-full border border-(--wh-border) px-2 py-0.5 text-xs text-(--wh-text-muted)"
            >
              {{ styleLabel(style) }}
            </li>
          </ul>
          <p class="mt-auto pt-3 font-semibold text-(--wh-brand)">
            {{ priceFromText(person.priceFromVnd) }}
          </p>
        </div>
      </article>
    </div>
  </div>
</template>
