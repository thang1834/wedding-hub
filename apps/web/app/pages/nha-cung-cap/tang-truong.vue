<script setup lang="ts">
import type {
  ApiKeyRecord,
  OrganizationSubscription,
  SponsoredPlacement,
  SubscriptionPlan,
  WebhookDelivery,
  WebhookEndpoint,
} from '~/types/growth';

// Vendor growth dashboard (GĐ5): subscription + usage limits (95),
// sponsored placements (96) and API keys / webhooks for integrations
// (102). The organisation comes from the signed-in user's memberships
// (/me), same as quan-ly.vue; this static route wins over [slug].
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Tăng trưởng nhà cung cấp', robots: 'noindex' });

const api = useApi();
const toast = useToast();
const {
  organizations,
  selectedOrganizationId,
  selectedOrganization,
  loading: orgsLoading,
  error: orgsError,
  load: loadOrganizations,
} = useMyOrganizations();

const orgId = computed(() => selectedOrganization.value?.organizationId ?? null);
const orgBase = computed(() =>
  orgId.value ? `/organizations/${orgId.value}` : '',
);
const busy = ref<string | null>(null);

async function runAction(
  key: string,
  action: () => Promise<unknown>,
  successTitle: string,
  fallback: string,
): Promise<boolean> {
  busy.value = key;
  try {
    await action();
    toast.add({ title: successTitle, color: 'success' });
    return true;
  } catch (err) {
    toast.add({ title: errorMessage(err, fallback), color: 'error' });
    return false;
  } finally {
    busy.value = null;
  }
}

// --- Subscription + plans -----------------------------------------------------
const subscription = ref<OrganizationSubscription | null>(null);
const subscriptionLoading = ref(false);
const subscriptionError = ref<unknown>(null);
const plans = ref<SubscriptionPlan[]>(fallbackSubscriptionPlans);
const plansFromApi = ref(false);

const currentPlanCode = computed(() => {
  const plan = subscription.value?.plan;
  if (plan && typeof plan === 'object') return plan.code;
  return subscription.value?.planCode ?? (typeof plan === 'string' ? plan : null);
});
const currentPlanName = computed(() => {
  const plan = subscription.value?.plan;
  if (plan && typeof plan === 'object') return plan.name;
  return (
    plans.value.find((item) => item.code === currentPlanCode.value)?.name ??
    currentPlanCode.value ??
    'Chưa đăng ký gói'
  );
});
const usageRows = computed(() =>
  planLimitRows(
    subscription.value?.limits ??
      plans.value.find((item) => item.code === currentPlanCode.value)?.limits,
    subscription.value?.usage,
  ),
);

function usagePercent(row: { limit: number | null; usage: number | null }) {
  if (row.limit === null || row.limit === 0 || row.usage === null) return null;
  return Math.min(100, Math.round((row.usage / row.limit) * 100));
}

async function loadSubscription() {
  if (!orgId.value) return;
  subscriptionLoading.value = true;
  subscriptionError.value = null;
  try {
    subscription.value = await api.get<OrganizationSubscription>(
      `${orgBase.value}/subscription`,
    );
  } catch (err) {
    subscription.value = null;
    if (!isNotFound(err)) subscriptionError.value = err;
  } finally {
    subscriptionLoading.value = false;
  }
}

async function loadPlans() {
  try {
    const payload = await api.get<
      SubscriptionPlan[] | { items: SubscriptionPlan[] }
    >('/subscription-plans', { auth: false });
    const items = growthItems(payload);
    if (items.length > 0) {
      plans.value = items;
      plansFromApi.value = true;
    }
  } catch {
    // Keep the labelled fallback plans; subscribing still posts planCode.
  }
}

async function subscribe(plan: SubscriptionPlan) {
  if (!orgId.value) return;
  const ok = await runAction(
    `subscribe-${plan.code}`,
    () =>
      api.post(`${orgBase.value}/subscription`, { planCode: plan.code }),
    `Đã đăng ký gói ${plan.name}`,
    'Đăng ký gói không thành công.',
  );
  if (ok) await loadSubscription();
}

// --- Sponsored placements -----------------------------------------------------
const placements = ref<SponsoredPlacement[]>([]);
const placementsLoading = ref(false);
const placementsError = ref<unknown>(null);
const placementForm = reactive({
  placement: 'search_top',
  title: '',
  startsAt: '',
  endsAt: '',
  budgetVnd: '' as string | number,
});
const placementOptions = [
  { label: 'Đầu kết quả tìm kiếm', value: 'search_top' },
  { label: 'Trang chủ', value: 'home' },
  { label: 'Trang danh mục', value: 'category' },
  { label: 'Hồ sơ nổi bật', value: 'featured_profile' },
];
const placementLabel = (value?: string) =>
  placementOptions.find((option) => option.value === value)?.label ??
  value ??
  '—';

async function loadPlacements() {
  if (!orgId.value) return;
  placementsLoading.value = true;
  placementsError.value = null;
  try {
    placements.value = growthItems(
      await api.get<
        SponsoredPlacement[] | { items: SponsoredPlacement[] }
      >(`${orgBase.value}/sponsored-placements`),
    );
  } catch (err) {
    placementsError.value = err;
    placements.value = [];
  } finally {
    placementsLoading.value = false;
  }
}

async function createPlacement() {
  if (!orgId.value) return;
  if (!placementForm.title.trim()) {
    toast.add({ title: 'Hãy nhập tiêu đề quảng cáo tài trợ', color: 'warning' });
    return;
  }
  const ok = await runAction(
    'placement-create',
    () =>
      api.post(`${orgBase.value}/sponsored-placements`, {
        placement: placementForm.placement,
        title: placementForm.title.trim(),
        startsAt: fromDateTimeInput(placementForm.startsAt),
        endsAt: fromDateTimeInput(placementForm.endsAt),
        budgetVnd: optionalNumber(placementForm.budgetVnd),
      }),
    'Đã tạo vị trí quảng cáo tài trợ',
    'Tạo quảng cáo tài trợ không thành công.',
  );
  if (ok) {
    placementForm.title = '';
    placementForm.budgetVnd = '';
    await loadPlacements();
  }
}

// --- API keys -----------------------------------------------------------------
const apiKeys = ref<ApiKeyRecord[]>([]);
const apiKeysLoading = ref(false);
const apiKeysError = ref<unknown>(null);
const apiKeyForm = reactive({ name: '', scopes: '' });
/** Full secret from the create response; shown once, never persisted. */
const revealedApiKey = ref<string | null>(null);

async function loadApiKeys() {
  if (!orgId.value) return;
  apiKeysLoading.value = true;
  apiKeysError.value = null;
  try {
    apiKeys.value = growthItems(
      await api.get<ApiKeyRecord[] | { items: ApiKeyRecord[] }>(
        `${orgBase.value}/api-keys`,
      ),
    );
  } catch (err) {
    apiKeysError.value = err;
    apiKeys.value = [];
  } finally {
    apiKeysLoading.value = false;
  }
}

async function createApiKey() {
  if (!orgId.value) return;
  busy.value = 'api-key-create';
  try {
    const created = await api.post<ApiKeyRecord>(`${orgBase.value}/api-keys`, {
      name: optionalText(apiKeyForm.name),
      label: optionalText(apiKeyForm.name),
      scopes: splitList(apiKeyForm.scopes),
    });
    revealedApiKey.value = created.apiKey ?? null;
    apiKeyForm.name = '';
    apiKeyForm.scopes = '';
    toast.add({ title: 'Đã tạo khóa API', color: 'success' });
    await loadApiKeys();
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Tạo khóa API không thành công.'),
      color: 'error',
    });
  } finally {
    busy.value = null;
  }
}

async function deleteApiKey(key: ApiKeyRecord) {
  if (!orgId.value) return;
  const ok = await runAction(
    `api-key-delete-${key.id}`,
    () =>
      api.request(`${orgBase.value}/api-keys/${key.id}`, {
        method: 'DELETE',
      }),
    'Đã thu hồi khóa API',
    'Thu hồi khóa API không thành công.',
  );
  if (ok) await loadApiKeys();
}

async function copyText(text: string, label: string) {
  try {
    await navigator.clipboard.writeText(text);
    toast.add({ title: `Đã sao chép ${label}`, color: 'success' });
  } catch {
    toast.add({
      title: 'Không sao chép tự động được, hãy chọn và sao chép thủ công',
      color: 'warning',
    });
  }
}

// --- Webhooks -----------------------------------------------------------------
const webhookEndpoints = ref<WebhookEndpoint[]>([]);
const webhooksLoading = ref(false);
const webhooksError = ref<unknown>(null);
const webhookDeliveries = ref<WebhookDelivery[]>([]);
const deliveriesError = ref<unknown>(null);
const webhookForm = reactive({ url: '', events: '' });

async function loadWebhooks() {
  if (!orgId.value) return;
  webhooksLoading.value = true;
  webhooksError.value = null;
  try {
    webhookEndpoints.value = growthItems(
      await api.get<WebhookEndpoint[] | { items: WebhookEndpoint[] }>(
        `${orgBase.value}/webhook-endpoints`,
      ),
    );
  } catch (err) {
    webhooksError.value = err;
    webhookEndpoints.value = [];
  } finally {
    webhooksLoading.value = false;
  }
}

async function loadDeliveries() {
  if (!orgId.value) return;
  deliveriesError.value = null;
  try {
    webhookDeliveries.value = growthItems(
      await api.get<WebhookDelivery[] | { items: WebhookDelivery[] }>(
        `${orgBase.value}/webhook-deliveries`,
      ),
    );
  } catch (err) {
    deliveriesError.value = err;
    webhookDeliveries.value = [];
  }
}

async function createWebhook() {
  if (!orgId.value) return;
  if (!webhookForm.url.trim()) {
    toast.add({ title: 'Hãy nhập URL nhận webhook', color: 'warning' });
    return;
  }
  const ok = await runAction(
    'webhook-create',
    () =>
      api.post(`${orgBase.value}/webhook-endpoints`, {
        url: webhookForm.url.trim(),
        events: splitList(webhookForm.events),
      }),
    'Đã đăng ký webhook',
    'Đăng ký webhook không thành công.',
  );
  if (ok) {
    webhookForm.url = '';
    webhookForm.events = '';
    await loadWebhooks();
  }
}

async function testWebhook(endpoint: WebhookEndpoint) {
  if (!orgId.value) return;
  const ok = await runAction(
    `webhook-test-${endpoint.id}`,
    () =>
      api.post(
        `${orgBase.value}/webhook-endpoints/${endpoint.id}/test`,
        {},
      ),
    'Đã gửi webhook thử',
    'Gửi webhook thử không thành công.',
  );
  if (ok) await loadDeliveries();
}

// --- Custom-domain storefront (#108) ---------------------------------------
// GET/PUT /organizations/{id}/storefront. DNS/TLS provisioning is not
// live yet on the backend, so statuses render exactly as returned
// (pending / not_provisioned) with the TXT verification step spelled out.
interface StorefrontConfig {
  customDomain?: string;
  brandColor?: string;
  logoUrl?: string;
  verificationToken?: string;
  dnsStatus?: string;
  tlsStatus?: string;
  note?: string;
  [key: string]: unknown;
}
const storefront = ref<StorefrontConfig | null>(null);
const storefrontLoading = ref(false);
const storefrontError = ref<unknown>(null);
const storefrontForm = reactive({ customDomain: '', brandColor: '#9f1239', logoUrl: '' });

async function loadStorefront() {
  if (!orgId.value) return;
  storefrontLoading.value = true;
  storefrontError.value = null;
  try {
    storefront.value = await api.get<StorefrontConfig>(
      `${orgBase.value}/storefront`,
    );
    storefrontForm.customDomain = storefront.value.customDomain ?? '';
    storefrontForm.brandColor = storefront.value.brandColor ?? '#9f1239';
    storefrontForm.logoUrl = storefront.value.logoUrl ?? '';
  } catch (err) {
    storefront.value = null;
    // 404 = chưa cấu hình tên miền, a normal empty state.
    if (!isNotFound(err)) storefrontError.value = err;
  } finally {
    storefrontLoading.value = false;
  }
}

async function saveStorefront() {
  if (!orgId.value) return;
  const ok = await runAction(
    'storefront-save',
    async () => {
      storefront.value = await api.request<StorefrontConfig>(
        `${orgBase.value}/storefront`,
        { method: 'PUT', body: { ...storefrontForm } },
      );
    },
    'Đã lưu cấu hình tên miền',
    'Lưu cấu hình tên miền không thành công.',
  );
  if (ok) await loadStorefront();
}

function storefrontStatusLabel(status?: string): string {
  const labels: Record<string, string> = {
    pending: 'Đang chờ xác minh DNS',
    verified: 'DNS đã xác minh',
    active: 'Đang hoạt động',
    not_provisioned: 'Chưa cấp chứng chỉ TLS',
    provisioned: 'TLS đã sẵn sàng',
  };
  return status ? (labels[status] ?? status) : 'Chưa có trạng thái';
}

async function loadAll() {
  await Promise.all([
    loadSubscription(),
    loadPlacements(),
    loadApiKeys(),
    loadWebhooks(),
    loadDeliveries(),
    loadStorefront(),
  ]);
}

watch(selectedOrganizationId, () => {
  revealedApiKey.value = null;
  loadAll();
});

onMounted(async () => {
  await loadOrganizations();
  loadPlans();
  loadAll();
});
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6">
    <nav aria-label="Đường dẫn" class="text-sm text-(--wh-text-muted)">
      <NuxtLink to="/nha-cung-cap/quan-ly" class="hover:text-(--wh-brand)">
        Quản lý gian hàng
      </NuxtLink>
      <span aria-hidden="true"> / </span>
      <span aria-current="page">Tăng trưởng</span>
    </nav>
    <h1 class="mt-3 text-3xl font-bold">Tăng trưởng nhà cung cấp</h1>
    <p class="mt-2 max-w-2xl text-(--wh-text-muted)">
      Gói thuê bao và mức sử dụng giới hạn, vị trí quảng cáo tài trợ, khóa
      API và webhook để tích hợp hệ thống của bạn với Wedding Hub.
    </p>

    <UAlert
      v-if="orgsError"
      class="mt-6"
      color="error"
      variant="soft"
      icon="i-lucide-circle-alert"
      :title="orgsError"
      role="alert"
    />
    <div v-if="orgsLoading" class="mt-8 space-y-4" aria-busy="true">
      <USkeleton class="h-24 w-full" />
      <USkeleton class="h-24 w-full" />
    </div>
    <div
      v-else-if="organizations.length === 0"
      class="mt-8 rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-6 text-center"
    >
      <p class="text-(--wh-text-muted)">
        Tài khoản của bạn chưa thuộc tổ chức nhà cung cấp nào. Hãy tạo tổ
        chức trước, sau đó quay lại đây để đăng ký gói và tích hợp.
      </p>
      <UButton to="/bang-dieu-khien" color="primary" class="mt-4">
        Tạo tổ chức nhà cung cấp
      </UButton>
    </div>

    <template v-else>
      <div class="mt-8 max-w-sm">
        <label class="wh-label" for="growth-org-select">Tổ chức</label>
        <select
          id="growth-org-select"
          v-model="selectedOrganizationId"
          class="wh-input"
        >
          <option
            v-for="org in organizations"
            :key="org.organizationId"
            :value="org.organizationId"
          >
            {{ org.name }}
          </option>
        </select>
      </div>

      <!-- Subscription -->
      <section aria-labelledby="subscription-heading" class="mt-10">
        <h2 id="subscription-heading" class="text-2xl font-bold">
          Gói thuê bao
        </h2>
        <div class="mt-4">
          <PlanningState
            :loading="subscriptionLoading"
            :error="subscriptionError"
            error-fallback="Không tải được gói thuê bao của tổ chức."
            @retry="loadSubscription"
          >
            <div class="wh-card">
              <div class="flex flex-wrap items-center gap-2">
                <span class="text-lg font-semibold">
                  Gói hiện tại: {{ currentPlanName }}
                </span>
                <UBadge v-if="subscription?.status" color="primary" variant="soft">
                  {{ growthStatusLabel(subscription.status) }}
                </UBadge>
                <UBadge color="warning" variant="soft">
                  {{ ASSUMED_PRICE_LABEL }}
                </UBadge>
              </div>
              <p class="mt-1 text-sm text-(--wh-text-muted)">
                <template v-if="subscription?.trialEndsAt">
                  Dùng thử đến {{ formatDate(subscription.trialEndsAt) }}.
                </template>
                <template v-if="subscription?.currentPeriodEnd">
                  Kỳ hiện tại đến
                  {{ formatDate(subscription.currentPeriodEnd) }}.
                </template>
                <template v-if="!subscription">
                  Tổ chức chưa đăng ký gói nào; chọn gói bên dưới để bắt đầu.
                </template>
              </p>

              <div class="mt-5 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                <div
                  v-for="row in usageRows"
                  :key="row.key"
                  class="rounded-xl bg-(--wh-surface-muted) px-4 py-3"
                >
                  <p class="text-sm text-(--wh-text-muted)">{{ row.label }}</p>
                  <p class="mt-1 font-semibold tabular-nums">
                    {{ row.usage ?? '—' }} / {{ limitText(row.limit) }}
                  </p>
                  <div
                    v-if="usagePercent(row) !== null"
                    class="mt-2 h-2 overflow-hidden rounded-full bg-(--wh-border)"
                    role="progressbar"
                    :aria-valuenow="usagePercent(row) ?? 0"
                    aria-valuemin="0"
                    aria-valuemax="100"
                    :aria-label="`Mức dùng ${row.label}`"
                  >
                    <div
                      class="h-full rounded-full"
                      :class="
                        (usagePercent(row) ?? 0) >= 90
                          ? 'bg-(--wh-status-danger)'
                          : 'bg-(--wh-brand)'
                      "
                      :style="{ width: `${usagePercent(row)}%` }"
                    />
                  </div>
                </div>
              </div>
            </div>
          </PlanningState>
        </div>

        <p v-if="!plansFromApi" class="mt-4 text-sm text-(--wh-text-muted)">
          Đang hiển thị gói mặc định ({{ ASSUMED_PRICE_LABEL }}) vì chưa tải
          được bảng giá trực tiếp.
        </p>
        <div class="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
          <article
            v-for="plan in plans"
            :key="plan.code"
            class="flex flex-col rounded-2xl border bg-(--wh-surface) p-5"
            :class="
              plan.code === currentPlanCode
                ? 'border-(--wh-brand)'
                : 'border-(--wh-border)'
            "
          >
            <div class="flex items-center gap-2">
              <h3 class="font-bold">{{ plan.name }}</h3>
              <UBadge
                v-if="plan.code === currentPlanCode"
                color="primary"
                variant="soft"
              >
                Đang dùng
              </UBadge>
            </div>
            <p class="mt-2">
              <span class="text-2xl font-bold tabular-nums">
                {{ plan.priceVnd === 0 ? '0 ₫' : formatMoney(plan.priceVnd) }}
              </span>
              <span class="text-sm text-(--wh-text-muted)">
                / {{ billingPeriodLabel(plan.billingPeriod) }}
              </span>
            </p>
            <UBadge color="warning" variant="soft" class="mt-1 self-start">
              {{ ASSUMED_PRICE_LABEL }}
            </UBadge>
            <ul class="mt-3 flex-1 space-y-1 text-sm text-(--wh-text-muted)">
              <li v-for="row in planLimitRows(plan.limits)" :key="row.key">
                {{ row.label }}: {{ limitText(row.limit) }}
              </li>
            </ul>
            <UButton
              color="primary"
              block
              class="mt-4"
              :disabled="plan.code === currentPlanCode || busy !== null"
              :loading="busy === `subscribe-${plan.code}`"
              @click="subscribe(plan)"
            >
              {{
                plan.code === currentPlanCode ? 'Gói hiện tại' : 'Chuyển gói này'
              }}
            </UButton>
          </article>
        </div>
        <p class="mt-3 text-sm text-(--wh-text-muted)">
          Xem chi tiết tại
          <NuxtLink to="/bang-gia" class="font-medium text-(--wh-brand) hover:underline">
            Bảng giá
          </NuxtLink>
          ({{ ASSUMED_PRICE_LABEL }}).
        </p>
      </section>

      <!-- Sponsored placements -->
      <section aria-labelledby="placements-heading" class="mt-12">
        <h2 id="placements-heading" class="text-2xl font-bold">
          Quảng cáo tài trợ
        </h2>
        <p class="mt-1 max-w-2xl text-sm text-(--wh-text-muted)">
          Vị trí nổi bật luôn gắn nhãn quảng cáo để cặp đôi nhận biết; ngân
          sách dưới đây là mức bạn dự kiến chi ({{ ASSUMED_PRICE_LABEL }} cho
          tới khi có bảng giá quảng cáo chính thức).
        </p>
        <div class="mt-4 grid gap-6 lg:grid-cols-2">
          <PlanningState
            :loading="placementsLoading"
            :error="placementsError"
            :empty="placements.length === 0"
            empty-text="Chưa có vị trí quảng cáo tài trợ nào."
            error-fallback="Không tải được quảng cáo tài trợ."
            @retry="loadPlacements"
          >
            <ul class="space-y-3">
              <li
                v-for="placement in placements"
                :key="placement.id"
                class="wh-card"
              >
                <div class="flex flex-wrap items-center gap-2">
                  <span class="font-semibold">
                    {{ placement.title ?? 'Quảng cáo tài trợ' }}
                  </span>
                  <UBadge color="warning" variant="soft">Quảng cáo</UBadge>
                  <UBadge v-if="placement.status" color="neutral" variant="soft">
                    {{ growthStatusLabel(placement.status) }}
                  </UBadge>
                </div>
                <p class="mt-1 text-sm text-(--wh-text-muted)">
                  {{ placementLabel(placement.placement) }} ·
                  {{ formatDate(placement.startsAt) }} –
                  {{ formatDate(placement.endsAt) }}
                  <template v-if="placement.budgetVnd">
                    · ngân sách {{ formatMoney(placement.budgetVnd) }}
                  </template>
                </p>
              </li>
            </ul>
          </PlanningState>

          <form class="wh-card space-y-4 self-start" @submit.prevent="createPlacement">
            <h3 class="font-bold">Tạo quảng cáo tài trợ</h3>
            <div>
              <label class="wh-label" for="placement-kind">Vị trí</label>
              <select
                id="placement-kind"
                v-model="placementForm.placement"
                class="wh-input"
              >
                <option
                  v-for="option in placementOptions"
                  :key="option.value"
                  :value="option.value"
                >
                  {{ option.label }}
                </option>
              </select>
            </div>
            <div>
              <label class="wh-label" for="placement-title">Tiêu đề *</label>
              <input
                id="placement-title"
                v-model="placementForm.title"
                class="wh-input"
                type="text"
                placeholder="Ví dụ: Ưu đãi mùa cưới 2027"
              />
            </div>
            <div class="grid gap-3 sm:grid-cols-2">
              <div>
                <label class="wh-label" for="placement-start">Bắt đầu</label>
                <input
                  id="placement-start"
                  v-model="placementForm.startsAt"
                  class="wh-input"
                  type="datetime-local"
                />
              </div>
              <div>
                <label class="wh-label" for="placement-end">Kết thúc</label>
                <input
                  id="placement-end"
                  v-model="placementForm.endsAt"
                  class="wh-input"
                  type="datetime-local"
                />
              </div>
            </div>
            <div>
              <label class="wh-label" for="placement-budget">
                Ngân sách dự kiến (₫)
              </label>
              <input
                id="placement-budget"
                v-model="placementForm.budgetVnd"
                class="wh-input"
                type="number"
                min="0"
                inputmode="numeric"
              />
            </div>
            <UButton
              type="submit"
              color="primary"
              :loading="busy === 'placement-create'"
              :disabled="busy !== null"
            >
              Tạo quảng cáo
            </UButton>
          </form>
        </div>
      </section>

      <!-- Custom domain -->
      <section aria-labelledby="storefront-heading" class="mt-12">
        <h2 id="storefront-heading" class="text-2xl font-bold">
          Tên miền riêng cho gian hàng
        </h2>
        <p class="mt-1 max-w-2xl text-(--wh-text-muted)">
          Gắn tên miền của studio/nhà hàng vào gian hàng Wedding Hub. Sau khi
          lưu, thêm bản ghi TXT xác minh tại nhà cung cấp DNS của bạn; trạng
          thái DNS/TLS bên dưới là trạng thái thật máy chủ trả về — hạ tầng
          xác minh tự động và cấp TLS chưa chạy nên tên miền chưa phục vụ
          khách truy cập cho tới khi được kích hoạt.
        </p>
        <div class="wh-card mt-4">
          <PlanningState
            :loading="storefrontLoading"
            :error="storefrontError"
            error-fallback="Không tải được cấu hình tên miền."
            @retry="loadStorefront"
          >
            <div v-if="storefront" class="flex flex-wrap items-center gap-2">
              <span class="font-semibold">
                {{ storefront.customDomain || 'Chưa gắn tên miền' }}
              </span>
              <UBadge color="neutral" variant="soft">
                DNS: {{ storefrontStatusLabel(storefront.dnsStatus) }}
              </UBadge>
              <UBadge color="neutral" variant="soft">
                TLS: {{ storefrontStatusLabel(storefront.tlsStatus) }}
              </UBadge>
            </div>
            <p v-else class="text-sm text-(--wh-text-muted)">
              Tổ chức chưa cấu hình tên miền riêng.
            </p>
            <div
              v-if="storefront?.verificationToken"
              class="mt-3 rounded-lg bg-(--wh-surface-muted) p-3 text-sm"
            >
              <p class="font-medium">Bước xác minh DNS</p>
              <p class="mt-1 text-(--wh-text-muted)">
                Thêm bản ghi TXT tại tên miền của bạn với nội dung:
              </p>
              <code class="mt-1 block overflow-x-auto break-all">
                {{ storefront.verificationToken }}
              </code>
              <p v-if="storefront.note" class="mt-1 text-(--wh-text-muted)">
                {{ storefront.note }}
              </p>
            </div>
            <form
              class="mt-4 grid gap-3 sm:grid-cols-3"
              @submit.prevent="saveStorefront"
            >
              <div>
                <label class="wh-label" for="storefront-domain">Tên miền</label>
                <input
                  id="storefront-domain"
                  v-model="storefrontForm.customDomain"
                  class="wh-input"
                  type="text"
                  placeholder="cuoi.studio-cua-ban.vn"
                  autocomplete="off"
                />
              </div>
              <div>
                <label class="wh-label" for="storefront-color">Màu thương hiệu</label>
                <input
                  id="storefront-color"
                  v-model="storefrontForm.brandColor"
                  class="wh-input"
                  type="color"
                />
              </div>
              <div>
                <label class="wh-label" for="storefront-logo">URL logo</label>
                <input
                  id="storefront-logo"
                  v-model="storefrontForm.logoUrl"
                  class="wh-input"
                  type="url"
                  placeholder="https://…/logo.png"
                />
              </div>
              <UButton
                type="submit"
                color="primary"
                class="self-end"
                :loading="busy === 'storefront-save'"
                :disabled="busy !== null"
              >
                Lưu cấu hình tên miền
              </UButton>
            </form>
          </PlanningState>
        </div>
      </section>

      <!-- API keys + webhooks -->
      <section aria-labelledby="integrations-heading" class="mt-12">
        <h2 id="integrations-heading" class="text-2xl font-bold">
          Tích hợp API &amp; webhook
        </h2>
        <UAlert
          class="mt-4"
          color="neutral"
          variant="soft"
          icon="i-lucide-plug-zap"
          title="Kết nối hệ thống của bạn"
          description="Dùng khóa API để đọc lead/đặt lịch từ CRM hoặc phần mềm kế toán, và webhook ký chữ ký để nhận sự kiện đặt lịch, thanh toán theo thời gian thực. Đồng bộ lịch (Google Calendar), CRM và kế toán bên thứ ba sẽ dùng chính các khóa/webhook này; Wedding Hub chưa lưu mật khẩu hệ thống ngoài của bạn."
        />

        <div class="mt-6 grid gap-6 lg:grid-cols-2">
          <div class="wh-card self-start">
            <h3 class="font-bold">Khóa API</h3>
            <UAlert
              v-if="revealedApiKey"
              class="mt-3"
              color="warning"
              variant="soft"
              icon="i-lucide-key-round"
              title="Khóa API mới — chỉ hiển thị một lần"
              description="Hãy sao chép và lưu ở nơi an toàn ngay bây giờ. Wedding Hub sẽ không hiển thị lại khóa đầy đủ."
            >
              <template #actions>
                <code class="block w-full overflow-x-auto rounded-lg bg-(--wh-surface-muted) px-3 py-2 text-sm break-all">
                  {{ revealedApiKey }}
                </code>
                <UButton
                  size="sm"
                  color="primary"
                  variant="soft"
                  icon="i-lucide-copy"
                  @click="copyText(revealedApiKey, 'khóa API')"
                >
                  Sao chép khóa
                </UButton>
                <UButton
                  size="sm"
                  color="neutral"
                  variant="ghost"
                  @click="revealedApiKey = null"
                >
                  Đã lưu, ẩn khóa
                </UButton>
              </template>
            </UAlert>

            <div class="mt-4">
              <PlanningState
                :loading="apiKeysLoading"
                :error="apiKeysError"
                :empty="apiKeys.length === 0"
                empty-text="Chưa có khóa API nào."
                error-fallback="Không tải được khóa API."
                @retry="loadApiKeys"
              >
                <ul class="divide-y divide-(--wh-border)">
                  <li
                    v-for="key in apiKeys"
                    :key="key.id"
                    class="flex flex-wrap items-center gap-2 py-3"
                  >
                    <div class="min-w-0">
                      <p class="font-medium">
                        {{ key.name ?? key.label ?? 'Khóa API' }}
                      </p>
                      <p class="text-sm text-(--wh-text-muted)">
                        <code v-if="key.prefix">{{ key.prefix }}…</code>
                        <template v-if="(key.scopes?.length ?? 0) > 0">
                          · {{ key.scopes?.join(', ') }}
                        </template>
                        <template v-if="key.createdAt">
                          · tạo {{ formatDate(key.createdAt) }}
                        </template>
                      </p>
                    </div>
                    <UButton
                      size="sm"
                      color="error"
                      variant="soft"
                      class="ml-auto"
                      :loading="busy === `api-key-delete-${key.id}`"
                      :disabled="busy !== null"
                      @click="deleteApiKey(key)"
                    >
                      Thu hồi
                    </UButton>
                  </li>
                </ul>
              </PlanningState>
            </div>

            <form class="mt-4 space-y-3" @submit.prevent="createApiKey">
              <div>
                <label class="wh-label" for="api-key-name">Tên khóa</label>
                <input
                  id="api-key-name"
                  v-model="apiKeyForm.name"
                  class="wh-input"
                  type="text"
                  placeholder="Ví dụ: CRM nội bộ"
                />
              </div>
              <div>
                <label class="wh-label" for="api-key-scopes">
                  Phạm vi (cách nhau bằng dấu phẩy)
                </label>
                <input
                  id="api-key-scopes"
                  v-model="apiKeyForm.scopes"
                  class="wh-input"
                  type="text"
                  placeholder="leads:read, bookings:read"
                />
              </div>
              <UButton
                type="submit"
                color="primary"
                :loading="busy === 'api-key-create'"
                :disabled="busy !== null"
              >
                Tạo khóa API
              </UButton>
            </form>
          </div>

          <div class="wh-card self-start">
            <h3 class="font-bold">Webhook</h3>
            <div class="mt-4">
              <PlanningState
                :loading="webhooksLoading"
                :error="webhooksError"
                :empty="webhookEndpoints.length === 0"
                empty-text="Chưa đăng ký webhook nào."
                error-fallback="Không tải được webhook."
                @retry="loadWebhooks"
              >
                <ul class="divide-y divide-(--wh-border)">
                  <li
                    v-for="endpoint in webhookEndpoints"
                    :key="endpoint.id"
                    class="flex flex-wrap items-center gap-2 py-3"
                  >
                    <div class="min-w-0">
                      <p class="font-medium break-all">{{ endpoint.url }}</p>
                      <p class="text-sm text-(--wh-text-muted)">
                        <template v-if="(endpoint.events?.length ?? 0) > 0">
                          {{ endpoint.events?.join(', ') }}
                        </template>
                        <template v-if="endpoint.status">
                          · {{ growthStatusLabel(endpoint.status) }}
                        </template>
                      </p>
                    </div>
                    <UButton
                      size="sm"
                      color="neutral"
                      variant="outline"
                      class="ml-auto"
                      :loading="busy === `webhook-test-${endpoint.id}`"
                      :disabled="busy !== null"
                      @click="testWebhook(endpoint)"
                    >
                      Gửi thử
                    </UButton>
                  </li>
                </ul>
              </PlanningState>
            </div>

            <form class="mt-4 space-y-3" @submit.prevent="createWebhook">
              <div>
                <label class="wh-label" for="webhook-url">URL nhận webhook *</label>
                <input
                  id="webhook-url"
                  v-model="webhookForm.url"
                  class="wh-input"
                  type="url"
                  placeholder="https://crm.example.com/webhooks/wedding-hub"
                />
              </div>
              <div>
                <label class="wh-label" for="webhook-events">
                  Sự kiện (cách nhau bằng dấu phẩy)
                </label>
                <input
                  id="webhook-events"
                  v-model="webhookForm.events"
                  class="wh-input"
                  type="text"
                  placeholder="booking.created, payment.received"
                />
              </div>
              <UButton
                type="submit"
                color="primary"
                :loading="busy === 'webhook-create'"
                :disabled="busy !== null"
              >
                Đăng ký webhook
              </UButton>
            </form>

            <h4 class="mt-6 font-semibold">Lượt gửi gần đây</h4>
            <UAlert
              v-if="deliveriesError"
              class="mt-3"
              color="error"
              variant="soft"
              :title="errorMessage(deliveriesError, 'Không tải được lượt gửi webhook.')"
              role="alert"
              :actions="[{ label: 'Thử lại', onClick: loadDeliveries }]"
            />
            <ul
              v-else-if="webhookDeliveries.length > 0"
              class="mt-2 divide-y divide-(--wh-border) text-sm"
            >
              <li
                v-for="delivery in webhookDeliveries.slice(0, 10)"
                :key="delivery.id"
                class="flex flex-wrap items-center gap-2 py-2"
              >
                <span class="font-medium">
                  {{ delivery.eventType ?? 'Sự kiện webhook' }}
                </span>
                <UBadge
                  :color="delivery.status === 'failed' ? 'error' : 'neutral'"
                  variant="soft"
                >
                  {{ growthStatusLabel(delivery.status) }}
                  <template v-if="delivery.statusCode">
                    · HTTP {{ delivery.statusCode }}
                  </template>
                </UBadge>
                <span class="ml-auto text-(--wh-text-muted)">
                  {{ formatDateTime(delivery.attemptedAt ?? delivery.createdAt) }}
                </span>
              </li>
            </ul>
            <p v-else class="mt-2 text-sm text-(--wh-text-muted)">
              Chưa có lượt gửi webhook nào.
            </p>
          </div>
        </div>
      </section>
    </template>
  </div>
</template>
