<script setup lang="ts">
import type { PlatformCampaign, SubscriptionPlan } from '~/types/growth';

// Public pricing (GĐ5, feature 95): subscription plans for vendor
// organisations. Prices are assumed defaults until the business chốt
// pricing, so every price carries the assumed-price label; when the
// API is unreachable the same labelled fallback plans render instead
// of an empty page.
useSeoMeta({
  title: 'Bảng giá gói nhà cung cấp',
  description:
    'Các gói thuê bao cho studio, nhà hàng và ekip cưới trên Wedding Hub: giới hạn chi nhánh, nhân sự, tin đăng và lead mỗi tháng.',
});

const api = useApi();
const auth = useAuthStore();
const demo = isDemoMode();

const { data: plansData } = await useAsyncData(
  'subscription-plans',
  async () => {
    if (demo) return null;
    try {
      const payload = await api.get<
        SubscriptionPlan[] | { items: SubscriptionPlan[] }
      >('/subscription-plans', { auth: false });
      const items = growthItems(payload);
      return items.length > 0 ? items : null;
    } catch {
      return null;
    }
  },
);

const plans = computed<SubscriptionPlan[]>(
  () => plansData.value ?? fallbackSubscriptionPlans,
);
const usingFallback = computed(() => plansData.value === null);

const { data: campaigns } = await useAsyncData(
  'platform-campaigns',
  async () => {
    if (demo) return [] as PlatformCampaign[];
    try {
      const payload = await api.get<
        PlatformCampaign[] | { items: PlatformCampaign[] }
      >('/platform-campaigns', { auth: false });
      return growthItems(payload);
    } catch {
      return [] as PlatformCampaign[];
    }
  },
);

const subscribeTo = computed(() =>
  auth.isSignedIn
    ? '/nha-cung-cap/tang-truong'
    : '/dang-nhap?redirect=/nha-cung-cap/tang-truong',
);
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6">
    <div class="flex flex-wrap items-start justify-between gap-4">
      <div>
        <h1 class="text-3xl font-bold">Bảng giá gói nhà cung cấp</h1>
        <p class="mt-2 max-w-2xl text-(--wh-text-muted)">
          Gói thuê bao cho studio, nhà hàng, ekip trang điểm và planner:
          giới hạn chi nhánh, nhân sự, tin đăng và số lead mỗi tháng áp
          dụng thật theo gói tổ chức của bạn.
        </p>
      </div>
      <PwaInstallButton />
    </div>

    <UAlert
      class="mt-6"
      color="warning"
      variant="soft"
      icon="i-lucide-badge-info"
      :title="`Mọi mức giá dưới đây là ${ASSUMED_PRICE_LABEL}`"
      description="Wedding Hub chưa chốt giá bán chính thức. Giá và giới hạn có thể thay đổi khi ra mắt; tổ chức đang dùng thử sẽ được thông báo trước khi áp dụng giá thật."
    />
    <p v-if="usingFallback" class="mt-3 text-sm text-(--wh-text-muted)">
      Chưa tải được bảng giá trực tiếp từ máy chủ nên đang hiển thị gói
      mặc định ({{ ASSUMED_PRICE_LABEL }}).
    </p>

    <div class="mt-8 grid gap-5 sm:grid-cols-2 lg:grid-cols-4">
      <article
        v-for="plan in plans"
        :key="plan.code"
        class="flex flex-col rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-6"
      >
        <h2 class="text-lg font-bold">{{ plan.name }}</h2>
        <p class="mt-3">
          <span class="text-3xl font-bold tabular-nums">
            {{ plan.priceVnd === 0 ? '0 ₫' : formatMoney(plan.priceVnd) }}
          </span>
          <span class="text-sm text-(--wh-text-muted)">
            / {{ billingPeriodLabel(plan.billingPeriod) }}
          </span>
        </p>
        <UBadge color="warning" variant="soft" class="mt-2 self-start">
          {{ ASSUMED_PRICE_LABEL }}
        </UBadge>

        <ul class="mt-5 space-y-2 text-sm">
          <li
            v-for="row in planLimitRows(plan.limits)"
            :key="row.key"
            class="flex items-center justify-between gap-3"
          >
            <span class="text-(--wh-text-muted)">{{ row.label }}</span>
            <span class="font-semibold tabular-nums">
              {{ limitText(row.limit) }}
            </span>
          </li>
        </ul>

        <ul
          v-if="(plan.features?.length ?? 0) > 0"
          class="mt-5 flex-1 space-y-2 text-sm"
        >
          <li
            v-for="feature in plan.features"
            :key="feature"
            class="flex gap-2"
          >
            <UIcon
              name="i-lucide-check"
              class="mt-0.5 size-4 shrink-0 text-(--wh-brand)"
              aria-hidden="true"
            />
            <span>{{ feature }}</span>
          </li>
        </ul>

        <UButton :to="subscribeTo" color="primary" block class="mt-6">
          {{ plan.priceVnd === 0 ? 'Bắt đầu miễn phí' : 'Đăng ký gói này' }}
        </UButton>
      </article>
    </div>

    <p class="mt-6 text-sm text-(--wh-text-muted)">
      Đã có tổ chức? Vào
      <NuxtLink
        to="/nha-cung-cap/tang-truong"
        class="font-medium text-(--wh-brand) hover:underline"
      >
        Tăng trưởng nhà cung cấp
      </NuxtLink>
      để xem gói hiện tại, mức sử dụng giới hạn và đổi gói. Cặp đôi lập kế
      hoạch cưới không cần gói thuê bao.
    </p>

    <section
      v-if="(campaigns?.length ?? 0) > 0"
      aria-labelledby="campaigns-heading"
      class="mt-12"
    >
      <h2 id="campaigns-heading" class="text-2xl font-bold">
        Chiến dịch toàn nền tảng
      </h2>
      <div class="mt-4 grid gap-4 sm:grid-cols-2">
        <article
          v-for="campaign in campaigns"
          :key="campaign.id"
          class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
        >
          <div class="flex flex-wrap items-center gap-2">
            <h3 class="font-semibold">
              {{ campaign.title ?? campaign.name ?? 'Chiến dịch' }}
            </h3>
            <UBadge v-if="campaign.status" color="primary" variant="soft">
              {{ growthStatusLabel(campaign.status) }}
            </UBadge>
          </div>
          <p
            v-if="campaign.description"
            class="mt-1 text-sm text-(--wh-text-muted)"
          >
            {{ campaign.description }}
          </p>
          <p
            v-if="campaign.startsAt || campaign.endsAt"
            class="mt-2 text-sm text-(--wh-text-muted)"
          >
            {{ formatDate(campaign.startsAt) }} –
            {{ formatDate(campaign.endsAt) }}
          </p>
        </article>
      </div>
    </section>
  </div>
</template>
