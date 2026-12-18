<script setup lang="ts">
import type { FreelancerDetail } from '~/types/marketplace';

// Freelancer profile (SSR, SEO). RFQ/favorite need an organisation id;
// when the API does not expose one the page says so instead of sending a
// request that cannot be routed.
const route = useRoute();
const slug = String(route.params.slug);
const api = useApi();
const config = useRuntimeConfig();
const siteUrl = (config.public.siteUrl as string).replace(/\/$/, '');

const { data: person, pending, refresh } = await useAsyncData<FreelancerDetail | null>(
  `freelancer-${slug}`,
  async () => {
    try {
      return await api.get<FreelancerDetail>(
        `/marketplace/freelancers/${encodeURIComponent(slug)}`,
        { auth: false },
      );
    } catch {
      return null;
    }
  },
);

useSeoMeta({
  title: () =>
    person.value
      ? `${person.value.name} — ${freelancerRoleLabel(person.value.role) || 'nhân sự cưới'}`
      : 'Nhân sự cưới tự do',
  description: () =>
    person.value?.intro ??
    person.value?.description ??
    'Hồ sơ nhân sự cưới tự do trên Wedding Hub.',
  ogTitle: () => (person.value ? `${person.value.name} | Wedding Hub` : 'Wedding Hub'),
  ogDescription: () => person.value?.intro ?? undefined,
  ogType: 'profile',
  ogUrl: `${siteUrl}/nhan-su/${slug}`,
  ogLocale: 'vi_VN',
  ogImage: () => person.value?.coverUrl ?? undefined,
  robots: () => (person.value ? undefined : 'noindex'),
});

const { provinces } = useReferenceData();
const provinceLabels = computed(() => labelMap(provinces.data.value));

const { loadFavorites, isFavorite, toggleFavorite, busyOrganizationId } =
  useFavorites();
onMounted(loadFavorites);
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6">
    <nav aria-label="Đường dẫn" class="text-sm text-(--wh-text-muted)">
      <NuxtLink to="/" class="hover:text-(--wh-brand)">Trang chủ</NuxtLink>
      <span aria-hidden="true"> / </span>
      <NuxtLink to="/nhan-su" class="hover:text-(--wh-brand)">Nhân sự tự do</NuxtLink>
      <span aria-hidden="true"> / </span>
      <span aria-current="page">{{ person?.name ?? 'Hồ sơ nhân sự' }}</span>
    </nav>

    <div v-if="pending" class="mt-8 space-y-4" aria-busy="true">
      <USkeleton class="h-64 w-full" />
      <USkeleton class="h-32 w-full" />
    </div>

    <div
      v-else-if="!person"
      class="mt-10 rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-8 text-center"
    >
      <h1 class="text-2xl font-bold">Không tìm thấy hồ sơ nhân sự</h1>
      <p class="mx-auto mt-2 max-w-md text-(--wh-text-muted)">
        Hồ sơ này không tồn tại, chưa được công khai, hoặc máy chủ đang tạm
        thời không phản hồi.
      </p>
      <div class="mt-5 flex flex-wrap justify-center gap-2">
        <UButton color="primary" @click="refresh()">Thử lại</UButton>
        <UButton to="/nhan-su" color="neutral" variant="outline">
          Xem danh sách nhân sự
        </UButton>
      </div>
    </div>

    <template v-else>
      <div class="relative mt-6">
        <img
          v-if="person.coverUrl"
          :src="person.coverUrl"
          :alt="`Ảnh của ${person.name}`"
          class="h-64 w-full rounded-2xl object-cover sm:h-80"
        />
        <div
          v-else
          class="flex h-48 w-full items-center justify-center rounded-2xl bg-(--wh-brand-soft) text-(--wh-brand)"
          aria-hidden="true"
        >
          <UIcon name="i-lucide-user-round" class="size-14" />
        </div>
        <div class="absolute top-3 left-3 flex flex-wrap gap-1.5">
          <UBadge v-if="person.featured" color="warning" variant="solid">
            Quảng cáo
          </UBadge>
          <UBadge v-if="person.isDemo" color="neutral" variant="solid">
            Dữ liệu demo
          </UBadge>
        </div>
      </div>

      <div class="mt-6 flex flex-wrap items-start gap-4">
        <div class="min-w-0 flex-1">
          <h1 class="flex flex-wrap items-center gap-2 text-3xl font-bold">
            {{ person.name }}
            <UBadge v-if="person.verified" color="success" variant="soft">
              <UIcon name="i-lucide-badge-check" class="size-4" aria-hidden="true" />
              Đã xác minh
            </UBadge>
          </h1>
          <p v-if="person.role" class="mt-1 font-medium text-(--wh-brand)">
            {{ freelancerRoleLabel(person.role) }}
            <template v-if="person.experienceYears">
              · {{ person.experienceYears }} năm kinh nghiệm
            </template>
          </p>
          <p v-if="person.intro" class="mt-2 max-w-3xl text-(--wh-text-muted)">
            {{ person.intro }}
          </p>
          <div class="mt-3 flex flex-wrap gap-x-5 gap-y-1 text-sm">
            <span class="flex items-center gap-1">
              <UIcon name="i-lucide-star" class="size-4 text-(--wh-accent)" aria-hidden="true" />
              {{ ratingText(person.ratingAverage, person.ratingCount) }}
            </span>
            <span v-if="person.province" class="flex items-center gap-1 text-(--wh-text-muted)">
              <UIcon name="i-lucide-map-pin" class="size-4" aria-hidden="true" />
              {{ codeLabel(provinceLabels, person.province) }}
            </span>
          </div>
          <ul
            v-if="(person.styles?.length ?? 0) > 0"
            class="mt-3 flex flex-wrap gap-1.5"
            aria-label="Phong cách"
          >
            <li
              v-for="style in person.styles"
              :key="style"
              class="rounded-full border border-(--wh-border) px-2.5 py-1 text-xs text-(--wh-text-muted)"
            >
              {{ styleLabel(style) }}
            </li>
          </ul>
        </div>
        <div class="rounded-2xl border border-(--wh-border) bg-(--wh-surface-muted) p-4">
          <p class="text-sm text-(--wh-text-muted)">Giá tham khảo</p>
          <p class="text-xl font-bold text-(--wh-brand)">
            {{ priceFromText(person.priceFromVnd) }}
          </p>
          <UButton
            v-if="person.organizationId"
            class="mt-3 w-full"
            :color="isFavorite(person.organizationId) ? 'primary' : 'neutral'"
            :variant="isFavorite(person.organizationId) ? 'solid' : 'outline'"
            icon="i-lucide-heart"
            :loading="busyOrganizationId === person.organizationId"
            :aria-pressed="isFavorite(person.organizationId)"
            @click="
              toggleFavorite({
                organizationId: person.organizationId,
                name: person.name,
              })
            "
          >
            {{ isFavorite(person.organizationId) ? 'Đã lưu yêu thích' : 'Lưu yêu thích' }}
          </UButton>
        </div>
      </div>

      <UAlert
        v-if="person.isDemo"
        class="mt-6"
        color="neutral"
        variant="soft"
        icon="i-lucide-info"
        title="Đây là hồ sơ dữ liệu demo"
        description="Thông tin và giá trên hồ sơ này là dữ liệu mẫu để minh hoạ, không phải nhân sự thật."
      />

      <div class="mt-10 grid items-start gap-10 lg:grid-cols-3">
        <div class="space-y-12 lg:col-span-2">
          <section v-if="person.description" aria-labelledby="gioi-thieu-heading">
            <h2 id="gioi-thieu-heading" class="text-2xl font-bold">Giới thiệu</h2>
            <p class="mt-3 whitespace-pre-line text-(--wh-text-muted)">
              {{ person.description }}
            </p>
            <p
              v-if="(person.serviceAreas?.length ?? 0) > 0"
              class="mt-4 text-sm"
            >
              <span class="font-semibold">Khu vực phục vụ:</span>
              {{
                person.serviceAreas
                  ?.map((area) => codeLabel(provinceLabels, area))
                  .join(', ')
              }}
            </p>
          </section>

          <section
            v-if="(person.portfolio?.length ?? 0) > 0"
            aria-labelledby="portfolio-heading"
          >
            <h2 id="portfolio-heading" class="text-2xl font-bold">Tác phẩm</h2>
            <div class="mt-4 grid gap-3 sm:grid-cols-2">
              <figure
                v-for="(item, index) in person.portfolio"
                :key="`${item.url}-${index}`"
              >
                <img
                  :src="item.url"
                  :alt="item.caption ?? `Ảnh ${index + 1} của ${person.name}`"
                  class="h-56 w-full rounded-xl object-cover"
                  loading="lazy"
                />
                <figcaption v-if="item.caption" class="mt-1.5 text-sm text-(--wh-text-muted)">
                  {{ item.caption }}
                </figcaption>
              </figure>
            </div>
          </section>

          <section v-if="(person.packages?.length ?? 0) > 0" aria-labelledby="goi-heading">
            <h2 id="goi-heading" class="text-2xl font-bold">Gói dịch vụ</h2>
            <div class="mt-4 space-y-4">
              <article
                v-for="pkg in person.packages"
                :key="pkg.id"
                class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
              >
                <div class="flex flex-wrap items-start justify-between gap-2">
                  <h3 class="font-semibold">{{ pkg.name }}</h3>
                  <p class="font-bold text-(--wh-brand)">
                    {{ priceRangeText(pkg.priceFromVnd, pkg.priceToVnd, pkg.unit) }}
                  </p>
                </div>
                <ul v-if="(pkg.includes?.length ?? 0) > 0" class="mt-2 space-y-1 text-sm">
                  <li v-for="item in pkg.includes" :key="item" class="flex gap-1.5">
                    <UIcon name="i-lucide-check" class="mt-0.5 size-4 shrink-0 text-(--wh-status-success)" aria-hidden="true" />
                    {{ item }}
                  </li>
                </ul>
              </article>
            </div>
          </section>

          <section v-if="(person.reviews?.length ?? 0) > 0" aria-labelledby="danh-gia-heading">
            <h2 id="danh-gia-heading" class="text-2xl font-bold">Đánh giá</h2>
            <ul class="mt-4 space-y-4">
              <li
                v-for="review in person.reviews"
                :key="review.id"
                class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
              >
                <p class="font-semibold">
                  {{ review.authorName ?? 'Khách hàng' }}
                  <span class="ml-2 font-normal text-(--wh-text-muted)">
                    {{ review.rating }}/5 sao
                  </span>
                </p>
                <p v-if="review.body" class="mt-2 whitespace-pre-line">{{ review.body }}</p>
                <div v-if="review.reply" class="mt-3 rounded-xl bg-(--wh-surface-muted) p-3.5 text-sm">
                  <p class="font-semibold">Phản hồi từ {{ person.name }}</p>
                  <p class="mt-1 whitespace-pre-line text-(--wh-text-muted)">{{ review.reply }}</p>
                </div>
              </li>
            </ul>
          </section>
        </div>

        <section
          aria-labelledby="rfq-heading"
          class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
        >
          <h2 id="rfq-heading" class="text-xl font-bold">Xin báo giá</h2>
          <div v-if="person.organizationId" class="mt-4">
            <MarketplaceRfqForm
              :vendors="[
                { organizationId: person.organizationId, name: person.name },
              ]"
              default-category="freelancer"
              :default-province="person.province ?? ''"
            />
          </div>
          <p v-else class="mt-3 text-sm text-(--wh-text-muted)">
            Hồ sơ này chưa mở nhận yêu cầu báo giá trực tuyến. Bạn có thể xem
            thêm nhân sự khác cùng vai trò trong danh sách.
          </p>
        </section>
      </div>
    </template>
  </div>
</template>
