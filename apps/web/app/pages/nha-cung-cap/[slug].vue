<script setup lang="ts">
import type { VendorDetail } from '~/types/marketplace';

// Public vendor profile (SSR, SEO): portfolio, packages with
// includes/excludes/surcharges, coupons, reviews with vendor replies,
// favorite, RFQ and a report action. A dead API renders a not-found /
// retry state instead of crashing SSR.
const route = useRoute();
const slug = String(route.params.slug);
const api = useApi();
const demo = isDemoMode();
const auth = useAuthStore();
const toast = useToast();
const config = useRuntimeConfig();
const siteUrl = (config.public.siteUrl as string).replace(/\/$/, '');

const { data: vendor, pending, refresh } = await useAsyncData<VendorDetail | null>(
  `vendor-${slug}`,
  async () => {
    if (demo) return demoVendorDetail(slug);
    try {
      return await api.get<VendorDetail>(
        `/marketplace/vendors/${encodeURIComponent(slug)}`,
        { auth: false },
      );
    } catch {
      return null;
    }
  },
);

useSeoMeta({
  title: () =>
    vendor.value
      ? `${vendor.value.name} — nhà cung cấp dịch vụ cưới`
      : 'Nhà cung cấp dịch vụ cưới',
  description: () =>
    vendor.value?.intro ??
    vendor.value?.description ??
    'Hồ sơ nhà cung cấp dịch vụ cưới trên Wedding Hub: gói dịch vụ, giá, đánh giá và khu vực phục vụ.',
  ogTitle: () =>
    vendor.value ? `${vendor.value.name} | Wedding Hub` : 'Wedding Hub',
  ogDescription: () => vendor.value?.intro ?? undefined,
  ogType: 'website',
  ogUrl: `${siteUrl}/nha-cung-cap/${slug}`,
  ogLocale: 'vi_VN',
  ogImage: () => vendor.value?.coverUrl ?? undefined,
  robots: () => (vendor.value ? undefined : 'noindex'),
});

const { categories, provinces } = useReferenceData();
const categoryLabels = computed(() => labelMap(categories.data.value));
const provinceLabels = computed(() => labelMap(provinces.data.value));
const location = computed(() =>
  vendor.value
    ? [
        vendor.value.address,
        vendor.value.district,
        codeLabel(provinceLabels.value, vendor.value.province),
      ]
        .filter(Boolean)
        .join(', ')
    : '',
);

// --- Favorite ---------------------------------------------------------------
const { loadFavorites, isFavorite, toggleFavorite, busyOrganizationId } =
  useFavorites();
onMounted(loadFavorites);

function scrollToRfq() {
  document
    .getElementById('xin-bao-gia')
    ?.scrollIntoView({ behavior: 'smooth' });
}

// --- Report -------------------------------------------------------------------
const reportOpen = ref(false);
const reportReason = ref('');
const reportDetail = ref('');
const reportError = ref<string | null>(null);
const reporting = ref(false);
const reported = ref(false);

const reportReasons = [
  { label: 'Thông tin sai lệch / giá không đúng', value: 'misleading_info' },
  { label: 'Ảnh hoặc nội dung không phải của nhà cung cấp', value: 'stolen_content' },
  { label: 'Lừa đảo / yêu cầu chuyển tiền bất thường', value: 'scam' },
  { label: 'Nội dung không phù hợp', value: 'inappropriate' },
  { label: 'Lý do khác', value: 'other' },
];

async function submitReport() {
  reportError.value = null;
  if (demo) {
    toast.add({
      title: 'Bản demo: báo cáo không được gửi',
      description: 'Đây là hồ sơ mẫu; tính năng báo cáo cần máy chủ thật.',
      color: 'warning',
    });
    reportOpen.value = false;
    return;
  }
  if (!vendor.value) return;
  if (!auth.isSignedIn) {
    await navigateTo({
      path: '/dang-nhap',
      query: { redirect: route.fullPath },
    });
    return;
  }
  if (!reportReason.value) {
    reportError.value = 'Hãy chọn lý do báo cáo.';
    return;
  }
  reporting.value = true;
  try {
    await api.post('/reports', {
      targetType: 'vendor',
      targetId: vendor.value.organizationId,
      reason: reportReason.value,
      detail: optionalText(reportDetail.value),
    });
    reported.value = true;
    reportOpen.value = false;
    toast.add({
      title: 'Đã gửi báo cáo',
      description: 'Đội ngũ Wedding Hub sẽ kiểm tra hồ sơ này.',
      color: 'success',
    });
  } catch (err) {
    reportError.value = errorMessage(err, 'Gửi báo cáo không thành công.');
  } finally {
    reporting.value = false;
  }
}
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
      <span aria-current="page">{{ vendor?.name ?? 'Hồ sơ nhà cung cấp' }}</span>
    </nav>

    <div v-if="pending" class="mt-8 space-y-4" aria-busy="true">
      <USkeleton class="h-64 w-full" />
      <USkeleton class="h-32 w-full" />
    </div>

    <div
      v-else-if="!vendor"
      class="mt-10 rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-8 text-center"
    >
      <h1 class="text-2xl font-bold">Không tìm thấy nhà cung cấp</h1>
      <p class="mx-auto mt-2 max-w-md text-(--wh-text-muted)">
        Hồ sơ này không tồn tại, chưa được công khai, hoặc máy chủ đang tạm
        thời không phản hồi.
      </p>
      <div class="mt-5 flex flex-wrap justify-center gap-2">
        <UButton color="primary" @click="refresh()">Thử lại</UButton>
        <UButton to="/nha-cung-cap" color="neutral" variant="outline">
          Xem danh sách nhà cung cấp
        </UButton>
      </div>
    </div>

    <template v-else>
      <!-- Header -->
      <div class="relative mt-6">
        <img
          v-if="vendor.coverUrl"
          :src="vendor.coverUrl"
          :alt="`Ảnh bìa ${vendor.name}`"
          class="h-64 w-full rounded-2xl object-cover sm:h-80"
        />
        <div
          v-else
          class="flex h-48 w-full items-center justify-center rounded-2xl bg-(--wh-brand-soft) text-(--wh-brand)"
          aria-hidden="true"
        >
          <UIcon name="i-lucide-store" class="size-14" />
        </div>
        <div class="absolute top-3 left-3 flex flex-wrap gap-1.5">
          <UBadge v-if="vendor.featured" color="warning" variant="solid">
            Quảng cáo
          </UBadge>
          <UBadge v-if="vendor.isDemo" color="neutral" variant="solid">
            Dữ liệu demo
          </UBadge>
        </div>
      </div>

      <div class="mt-6 flex flex-wrap items-start gap-4">
        <div class="min-w-0 flex-1">
          <h1 class="flex flex-wrap items-center gap-2 text-3xl font-bold">
            {{ vendor.name }}
            <UBadge v-if="vendor.verified" color="success" variant="soft">
              <UIcon name="i-lucide-badge-check" class="size-4" aria-hidden="true" />
              Đã xác minh
            </UBadge>
          </h1>
          <p v-if="vendor.intro" class="mt-2 max-w-3xl text-(--wh-text-muted)">
            {{ vendor.intro }}
          </p>
          <div class="mt-3 flex flex-wrap gap-x-5 gap-y-1 text-sm">
            <span class="flex items-center gap-1">
              <UIcon name="i-lucide-star" class="size-4 text-(--wh-accent)" aria-hidden="true" />
              {{ ratingText(vendor.ratingAverage, vendor.ratingCount) }}
            </span>
            <span v-if="location" class="flex items-center gap-1 text-(--wh-text-muted)">
              <UIcon name="i-lucide-map-pin" class="size-4" aria-hidden="true" />
              {{ location }}
            </span>
            <span v-if="vendor.openingHours" class="flex items-center gap-1 text-(--wh-text-muted)">
              <UIcon name="i-lucide-clock" class="size-4" aria-hidden="true" />
              {{ vendor.openingHours }}
            </span>
          </div>
          <ul
            v-if="(vendor.categories?.length ?? 0) > 0"
            class="mt-3 flex flex-wrap gap-1.5"
            aria-label="Danh mục dịch vụ"
          >
            <li v-for="category in vendor.categories" :key="category">
              <NuxtLink
                :to="{
                  path: '/nha-cung-cap',
                  query: { category, province: vendor.province ?? undefined },
                }"
                class="inline-block rounded-full bg-(--wh-brand-soft) px-2.5 py-1 text-xs font-medium text-(--wh-brand) hover:underline"
              >
                {{ codeLabel(categoryLabels, category) }}
              </NuxtLink>
            </li>
          </ul>
          <ul
            v-if="(vendor.styles?.length ?? 0) > 0"
            class="mt-2 flex flex-wrap gap-1.5"
            aria-label="Phong cách"
          >
            <li
              v-for="style in vendor.styles"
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
            {{ priceFromText(vendor.priceFromVnd) }}
          </p>
          <UButton
            class="mt-3 w-full"
            :color="isFavorite(vendor.organizationId) ? 'primary' : 'neutral'"
            :variant="isFavorite(vendor.organizationId) ? 'solid' : 'outline'"
            icon="i-lucide-heart"
            :loading="busyOrganizationId === vendor.organizationId"
            :aria-pressed="isFavorite(vendor.organizationId)"
            @click="toggleFavorite(vendor)"
          >
            {{ isFavorite(vendor.organizationId) ? 'Đã lưu yêu thích' : 'Lưu yêu thích' }}
          </UButton>
          <UButton
            class="mt-2 w-full"
            color="primary"
            icon="i-lucide-file-text"
@click="scrollToRfq"
          >
            Xin báo giá
          </UButton>
        </div>
      </div>

      <UAlert
        v-if="vendor.isDemo"
        class="mt-6"
        color="neutral"
        variant="soft"
        icon="i-lucide-info"
        title="Đây là hồ sơ dữ liệu demo"
        description="Thông tin, giá và đánh giá trên hồ sơ này là dữ liệu mẫu để minh hoạ, không phải nhà cung cấp thật."
      />

      <div class="mt-10 grid items-start gap-10 lg:grid-cols-3">
        <div class="space-y-12 lg:col-span-2">
          <!-- About -->
          <section v-if="vendor.description" aria-labelledby="gioi-thieu-heading">
            <h2 id="gioi-thieu-heading" class="text-2xl font-bold">Giới thiệu</h2>
            <p class="mt-3 whitespace-pre-line text-(--wh-text-muted)">
              {{ vendor.description }}
            </p>
            <dl class="mt-4 grid gap-3 text-sm sm:grid-cols-2">
              <div v-if="(vendor.serviceAreas?.length ?? 0) > 0">
                <dt class="font-semibold">Khu vực phục vụ</dt>
                <dd class="mt-0.5 text-(--wh-text-muted)">
                  {{
                    vendor.serviceAreas
                      ?.map((area) => codeLabel(provinceLabels, area))
                      .join(', ')
                  }}
                </dd>
              </div>
              <div v-if="vendor.cancellationSummary">
                <dt class="font-semibold">Chính sách huỷ / đổi lịch</dt>
                <dd class="mt-0.5 whitespace-pre-line text-(--wh-text-muted)">
                  {{ vendor.cancellationSummary }}
                </dd>
              </div>
            </dl>
          </section>

          <!-- Portfolio -->
          <section
            v-if="(vendor.portfolio?.length ?? 0) > 0"
            aria-labelledby="portfolio-heading"
          >
            <h2 id="portfolio-heading" class="text-2xl font-bold">Hình ảnh thực tế</h2>
            <div class="mt-4 grid gap-3 sm:grid-cols-2">
              <figure
                v-for="(item, index) in vendor.portfolio"
                :key="`${item.url}-${index}`"
              >
                <img
                  :src="item.url"
                  :alt="item.caption ?? `Ảnh ${index + 1} của ${vendor.name}`"
                  class="h-56 w-full rounded-xl object-cover"
                  loading="lazy"
                />
                <figcaption
                  v-if="item.caption"
                  class="mt-1.5 text-sm text-(--wh-text-muted)"
                >
                  {{ item.caption }}
                </figcaption>
              </figure>
            </div>
          </section>

          <!-- Packages -->
          <section aria-labelledby="goi-heading">
            <h2 id="goi-heading" class="text-2xl font-bold">Gói dịch vụ</h2>
            <p
              v-if="(vendor.packages?.length ?? 0) === 0"
              class="mt-3 rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-5 text-(--wh-text-muted)"
            >
              Nhà cung cấp chưa công khai gói dịch vụ. Hãy gửi yêu cầu báo giá
              để nhận giá theo nhu cầu của bạn.
            </p>
            <div v-else class="mt-4 space-y-4">
              <article
                v-for="pkg in vendor.packages"
                :key="pkg.id"
                class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
              >
                <div class="flex flex-wrap items-start justify-between gap-2">
                  <h3 class="font-semibold">{{ pkg.name }}</h3>
                  <p class="font-bold text-(--wh-brand)">
                    {{ priceRangeText(pkg.priceFromVnd, pkg.priceToVnd, pkg.unit) }}
                  </p>
                </div>
                <p v-if="pkg.category" class="mt-0.5 text-sm text-(--wh-text-muted)">
                  {{ codeLabel(categoryLabels, pkg.category) }}
                </p>
                <p v-if="pkg.description" class="mt-2 text-sm text-(--wh-text-muted)">
                  {{ pkg.description }}
                </p>
                <div class="mt-3 grid gap-4 text-sm sm:grid-cols-2">
                  <div v-if="(pkg.includes?.length ?? 0) > 0">
                    <h4 class="font-semibold text-(--wh-status-success)">Bao gồm</h4>
                    <ul class="mt-1 space-y-1">
                      <li v-for="item in pkg.includes" :key="item" class="flex gap-1.5">
                        <UIcon name="i-lucide-check" class="mt-0.5 size-4 shrink-0 text-(--wh-status-success)" aria-hidden="true" />
                        {{ item }}
                      </li>
                    </ul>
                  </div>
                  <div v-if="(pkg.excludes?.length ?? 0) > 0">
                    <h4 class="font-semibold text-(--wh-status-danger)">Không bao gồm</h4>
                    <ul class="mt-1 space-y-1">
                      <li v-for="item in pkg.excludes" :key="item" class="flex gap-1.5">
                        <UIcon name="i-lucide-x" class="mt-0.5 size-4 shrink-0 text-(--wh-status-danger)" aria-hidden="true" />
                        {{ item }}
                      </li>
                    </ul>
                  </div>
                </div>
                <div v-if="(pkg.surcharges?.length ?? 0) > 0" class="mt-3 text-sm">
                  <h4 class="font-semibold text-(--wh-status-warning)">Phụ phí có thể phát sinh</h4>
                  <ul class="mt-1 list-disc space-y-0.5 pl-5 text-(--wh-text-muted)">
                    <li v-for="surcharge in pkg.surcharges" :key="surcharge.label">
                      {{ surcharge.label }}
                      <template v-if="surcharge.note">— {{ surcharge.note }}</template>
                    </li>
                  </ul>
                </div>
              </article>
            </div>
          </section>

          <!-- Reviews -->
          <section aria-labelledby="danh-gia-heading">
            <h2 id="danh-gia-heading" class="text-2xl font-bold">
              Đánh giá
              <span class="text-base font-normal text-(--wh-text-muted)">
                {{ ratingText(vendor.ratingAverage, vendor.ratingCount) }}
              </span>
            </h2>
            <p
              v-if="(vendor.reviews?.length ?? 0) === 0"
              class="mt-3 rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-5 text-(--wh-text-muted)"
            >
              Chưa có đánh giá nào cho nhà cung cấp này.
            </p>
            <ul v-else class="mt-4 space-y-4">
              <li
                v-for="review in vendor.reviews"
                :key="review.id"
                class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
              >
                <div class="flex flex-wrap items-center gap-2">
                  <span class="font-semibold">{{ review.authorName ?? 'Khách hàng' }}</span>
                  <span
                    class="flex items-center gap-0.5"
                    :aria-label="`Đánh giá ${review.rating} trên 5 sao`"
                  >
                    <UIcon
                      v-for="star in 5"
                      :key="star"
                      name="i-lucide-star"
                      class="size-4"
                      :class="
                        star <= Math.round(review.rating)
                          ? 'text-(--wh-accent)'
                          : 'text-(--wh-border)'
                      "
                      aria-hidden="true"
                    />
                  </span>
                  <span v-if="review.createdAt" class="text-sm text-(--wh-text-muted)">
                    {{ formatDate(review.createdAt) }}
                  </span>
                </div>
                <p v-if="review.body" class="mt-2 whitespace-pre-line">{{ review.body }}</p>
                <div
                  v-if="review.reply"
                  class="mt-3 rounded-xl bg-(--wh-surface-muted) p-3.5 text-sm"
                >
                  <p class="font-semibold">Phản hồi từ {{ vendor.name }}</p>
                  <p class="mt-1 whitespace-pre-line text-(--wh-text-muted)">
                    {{ review.reply }}
                  </p>
                </div>
              </li>
            </ul>
          </section>
        </div>

        <!-- Sidebar: coupons + RFQ + report -->
        <div class="space-y-6">
          <section
            v-if="(vendor.coupons?.length ?? 0) > 0"
            aria-labelledby="uu-dai-heading"
          >
            <h2 id="uu-dai-heading" class="text-xl font-bold">Ưu đãi hiện có</h2>
            <div class="mt-3 space-y-3">
              <MarketplaceCouponCard
                v-for="coupon in vendor.coupons"
                :key="coupon.code"
                :coupon="coupon"
              />
            </div>
          </section>

          <section
            id="xin-bao-gia"
            aria-labelledby="rfq-heading"
            class="scroll-mt-6 rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
          >
            <h2 id="rfq-heading" class="text-xl font-bold">Xin báo giá</h2>
            <div class="mt-4">
              <MarketplaceRfqForm
                :vendors="[
                  { organizationId: vendor.organizationId, name: vendor.name },
                ]"
                :default-category="vendor.categories?.[0] ?? ''"
                :default-province="vendor.province ?? ''"
              />
            </div>
          </section>

          <section aria-label="Báo cáo hồ sơ">
            <UAlert
              v-if="reported"
              color="success"
              variant="soft"
              icon="i-lucide-circle-check"
              title="Đã gửi báo cáo. Cảm ơn bạn đã giúp cộng đồng an toàn hơn."
            />
            <template v-else>
              <UButton
                color="neutral"
                variant="ghost"
                size="sm"
                icon="i-lucide-flag"
                @click="reportOpen = !reportOpen"
              >
                Báo cáo hồ sơ này
              </UButton>
              <form
                v-if="reportOpen"
                class="mt-3 space-y-3 rounded-2xl border border-(--wh-border) p-4"
                @submit.prevent="submitReport"
              >
                <div>
                  <label class="wh-label" for="report-reason">Lý do báo cáo *</label>
                  <select id="report-reason" v-model="reportReason" class="wh-input">
                    <option value="">Chọn lý do</option>
                    <option
                      v-for="reason in reportReasons"
                      :key="reason.value"
                      :value="reason.value"
                    >
                      {{ reason.label }}
                    </option>
                  </select>
                </div>
                <div>
                  <label class="wh-label" for="report-detail">Chi tiết thêm</label>
                  <textarea
                    id="report-detail"
                    v-model="reportDetail"
                    rows="3"
                    class="wh-input"
                    placeholder="Mô tả điều bạn thấy bất thường…"
                  />
                </div>
                <UAlert
                  v-if="reportError"
                  color="error"
                  variant="soft"
                  icon="i-lucide-circle-alert"
                  :title="reportError"
                  role="alert"
                />
                <UButton
                  type="submit"
                  color="error"
                  variant="soft"
                  :loading="reporting"
                  :disabled="reporting"
                >
                  Gửi báo cáo
                </UButton>
              </form>
            </template>
          </section>
        </div>
      </div>
    </template>
  </div>
</template>
