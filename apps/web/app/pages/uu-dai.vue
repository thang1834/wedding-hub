<script setup lang="ts">
import type {
  ConciergeRequest,
  LoyaltyAccount,
  PartnerOffer,
  PlatformCampaign,
} from '~/types/growth';

// Rewards & partner offers (GĐ5): loyalty points, concierge requests,
// partner offers (honeymoon/insurance/lodging/gift), platform campaigns,
// plus account data export / deletion request / push opt-in.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Ưu đãi & điểm thưởng', robots: 'noindex' });

const api = useApi();
const toast = useToast();
const busy = ref<string | null>(null);
const { projects, selectedProjectId, selectedProject, load: loadProjects } =
  useMyProjects();

// --- Loyalty ------------------------------------------------------------------
const loyalty = ref<LoyaltyAccount | null>(null);
const loyaltyLoading = ref(true);
const loyaltyError = ref<unknown>(null);
const redeemForm = reactive({ points: '' as string | number });

const expiringText = computed(() => {
  const expiring = loyalty.value?.expiring;
  if (expiring === null || expiring === undefined) return null;
  if (typeof expiring === 'number') {
    return expiring > 0 ? `${expiring} điểm sắp hết hạn` : null;
  }
  if (!expiring.points) return null;
  return `${expiring.points} điểm hết hạn ${formatDate(expiring.expiresAt)}`;
});

async function loadLoyalty() {
  loyaltyLoading.value = true;
  loyaltyError.value = null;
  try {
    loyalty.value = await api.get<LoyaltyAccount>('/me/loyalty');
  } catch (err) {
    loyaltyError.value = err;
    loyalty.value = null;
  } finally {
    loyaltyLoading.value = false;
  }
}

async function redeemPoints() {
  const points = optionalNumber(redeemForm.points);
  if (!points || points <= 0) {
    toast.add({ title: 'Hãy nhập số điểm muốn đổi', color: 'warning' });
    return;
  }
  busy.value = 'redeem';
  try {
    await api.post('/me/loyalty/redeem', { points });
    redeemForm.points = '';
    toast.add({ title: `Đã đổi ${points} điểm thưởng`, color: 'success' });
    await loadLoyalty();
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Đổi điểm không thành công.'),
      color: 'error',
    });
  } finally {
    busy.value = null;
  }
}

// --- Concierge ----------------------------------------------------------------
const conciergeRequests = ref<ConciergeRequest[]>([]);
const conciergeLoading = ref(true);
const conciergeError = ref<unknown>(null);
const conciergeForm = reactive({ topic: '', detail: '' });

async function loadConcierge() {
  conciergeLoading.value = true;
  conciergeError.value = null;
  try {
    conciergeRequests.value = growthItems(
      await api.get<ConciergeRequest[] | { items: ConciergeRequest[] }>(
        '/me/concierge/requests',
      ),
    );
  } catch (err) {
    conciergeError.value = err;
    conciergeRequests.value = [];
  } finally {
    conciergeLoading.value = false;
  }
}

async function createConciergeRequest() {
  if (!conciergeForm.topic.trim()) {
    toast.add({ title: 'Hãy nhập chủ đề cần hỗ trợ', color: 'warning' });
    return;
  }
  busy.value = 'concierge-create';
  try {
    await api.post('/concierge/requests', {
      projectId: selectedProject.value?.id,
      topic: conciergeForm.topic.trim(),
      detail: optionalText(conciergeForm.detail),
    });
    conciergeForm.topic = '';
    conciergeForm.detail = '';
    toast.add({
      title: 'Đã gửi yêu cầu hỗ trợ tới đội ngũ Wedding Hub',
      color: 'success',
    });
    await loadConcierge();
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Gửi yêu cầu hỗ trợ không thành công.'),
      color: 'error',
    });
  } finally {
    busy.value = null;
  }
}

// --- Partner offers + campaigns -----------------------------------------------
const offerKinds = [
  { label: 'Tất cả', value: '' },
  { label: 'Tuần trăng mật', value: 'honeymoon' },
  { label: 'Bảo hiểm', value: 'insurance' },
  { label: 'Lưu trú', value: 'lodging' },
  { label: 'Quà tặng', value: 'gift' },
] as const;
const offerKind = ref<string>('');
const offers = ref<PartnerOffer[]>([]);
const offersLoading = ref(true);
const offersError = ref<unknown>(null);
const offerKindLabel = (kind?: string) =>
  offerKinds.find((item) => item.value === kind)?.label ?? kind ?? 'Ưu đãi';

async function loadOffers() {
  offersLoading.value = true;
  offersError.value = null;
  try {
    offers.value = growthItems(
      await api.get<PartnerOffer[] | { items: PartnerOffer[] }>(
        '/partner-offers',
        { query: offerKind.value ? { kind: offerKind.value } : undefined },
      ),
    );
  } catch (err) {
    offersError.value = err;
    offers.value = [];
  } finally {
    offersLoading.value = false;
  }
}

watch(offerKind, loadOffers);

const campaigns = ref<PlatformCampaign[]>([]);
const campaignsError = ref<unknown>(null);

async function loadCampaigns() {
  campaignsError.value = null;
  try {
    campaigns.value = growthItems(
      await api.get<PlatformCampaign[] | { items: PlatformCampaign[] }>(
        '/platform-campaigns',
      ),
    );
  } catch (err) {
    campaignsError.value = err;
    campaigns.value = [];
  }
}

// --- Account data: export, deletion, push -------------------------------------
async function exportMyData() {
  busy.value = 'data-export';
  try {
    const data = await api.get('/me/data-export');
    const blob = new Blob([JSON.stringify(data, null, 2)], {
      type: 'application/json',
    });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = 'wedding-hub-du-lieu-cua-toi.json';
    link.click();
    URL.revokeObjectURL(url);
    toast.add({ title: 'Đã tải xuống dữ liệu của bạn', color: 'success' });
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Xuất dữ liệu không thành công.'),
      color: 'error',
    });
  } finally {
    busy.value = null;
  }
}

const deletionArmed = ref(false);
const deletionRequested = ref(false);

async function requestAccountDeletion() {
  if (!deletionArmed.value) {
    deletionArmed.value = true;
    return;
  }
  busy.value = 'account-deletion';
  try {
    await api.post('/me/account-deletion-request', {});
    deletionRequested.value = true;
    deletionArmed.value = false;
    toast.add({
      title: 'Đã ghi nhận yêu cầu xóa tài khoản',
      description: 'Đội ngũ Wedding Hub sẽ liên hệ xác nhận trước khi xóa.',
      color: 'success',
    });
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Gửi yêu cầu xóa tài khoản không thành công.'),
      color: 'error',
    });
  } finally {
    busy.value = null;
  }
}

const pushState = ref<'idle' | 'enabled' | 'unsupported' | 'denied' | 'no-vapid'>('idle');

/** VAPID public key from the API when the backend publishes one. */
async function fetchVapidPublicKey(): Promise<string | null> {
  for (const path of [
    '/push/vapid-public-key',
    '/me/push-subscriptions/vapid-public-key',
  ]) {
    try {
      const payload = await api.get<{
        publicKey?: string;
        vapidPublicKey?: string;
      }>(path, { auth: false });
      const key = payload.publicKey ?? payload.vapidPublicKey;
      if (key) return key;
    } catch {
      // Endpoint not published yet; try the next known shape.
    }
  }
  return null;
}

function urlBase64ToUint8Array(base64: string): Uint8Array<ArrayBuffer> {
  const padding = '='.repeat((4 - (base64.length % 4)) % 4);
  const normalized = (base64 + padding).replace(/-/g, '+').replace(/_/g, '/');
  const raw = atob(normalized);
  const bytes = new Uint8Array(new ArrayBuffer(raw.length));
  for (let i = 0; i < raw.length; i++) bytes[i] = raw.charCodeAt(i);
  return bytes;
}

// --- Notification preferences -------------------------------------------------
// GET/PATCH /me/notification-preferences: the backend stores a channel ×
// category matrix; these two toggles map to channels.email / channels.in_app.
const notifPrefs = reactive({ emailEnabled: true, inAppEnabled: true });
const notifPrefsSaved = ref(false);

interface NotificationPreferencesPayload {
  channels?: { email?: boolean; in_app?: boolean };
}

function applyNotificationPreferences(
  payload: NotificationPreferencesPayload,
) {
  if (typeof payload.channels?.email === 'boolean') {
    notifPrefs.emailEnabled = payload.channels.email;
  }
  if (typeof payload.channels?.in_app === 'boolean') {
    notifPrefs.inAppEnabled = payload.channels.in_app;
  }
}

async function loadNotificationPreferences() {
  try {
    applyNotificationPreferences(
      await api.get<NotificationPreferencesPayload>(
        '/me/notification-preferences',
      ),
    );
  } catch {
    // Keep backend defaults (both on) if the read fails.
  }
}

async function saveNotificationPreferences() {
  busy.value = 'notif-prefs';
  notifPrefsSaved.value = false;
  try {
    const saved = await api.request<NotificationPreferencesPayload>(
      '/me/notification-preferences',
      {
        method: 'PATCH',
        body: { ...notifPrefs },
      },
    );
    applyNotificationPreferences(saved);
    notifPrefsSaved.value = true;
    toast.add({ title: 'Đã lưu tuỳ chọn thông báo', color: 'success' });
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Lưu tuỳ chọn thông báo không thành công.'),
      color: 'error',
    });
  } finally {
    busy.value = null;
  }
}

async function enablePushNotifications() {
  if (
    !('serviceWorker' in navigator) ||
    !('PushManager' in window) ||
    !('Notification' in window)
  ) {
    pushState.value = 'unsupported';
    return;
  }
  busy.value = 'push';
  try {
    const permission = await Notification.requestPermission();
    if (permission !== 'granted') {
      pushState.value = 'denied';
      return;
    }
    const registration = await navigator.serviceWorker.ready;
    let subscription = await registration.pushManager.getSubscription();
    if (!subscription) {
      // Subscribing needs the server VAPID public key. Ask the API for
      // it; until the backend publishes one this stays a clear,
      // non-broken state instead of an error.
      const vapidPublicKey = await fetchVapidPublicKey();
      if (!vapidPublicKey) {
        pushState.value = 'no-vapid';
        toast.add({
          title: 'Đã cấp quyền thông báo',
          description:
            'Máy chủ chưa công bố khóa đẩy (VAPID) nên chưa đăng ký được thiết bị này.',
          color: 'warning',
        });
        return;
      }
      subscription = await registration.pushManager.subscribe({
        userVisibleOnly: true,
        applicationServerKey: urlBase64ToUint8Array(vapidPublicKey),
      });
    }
    const json = subscription.toJSON();
    await api.post('/me/push-subscriptions', {
      endpoint: json.endpoint,
      keys: json.keys,
      userAgent: navigator.userAgent,
    });
    pushState.value = 'enabled';
    toast.add({ title: 'Đã bật thông báo đẩy trên thiết bị này', color: 'success' });
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Bật thông báo đẩy không thành công.'),
      color: 'error',
    });
  } finally {
    busy.value = null;
  }
}

onMounted(() => {
  loadProjects();
  loadLoyalty();
  loadConcierge();
  loadOffers();
  loadCampaigns();
  loadNotificationPreferences();
});
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6">
    <div class="flex flex-wrap items-start justify-between gap-4">
      <div>
        <h1 class="text-3xl font-bold">Ưu đãi &amp; điểm thưởng</h1>
        <p class="mt-2 max-w-2xl text-(--wh-text-muted)">
          Điểm thưởng của bạn, hỗ trợ concierge từ đội ngũ Wedding Hub và
          ưu đãi từ đối tác trăng mật, bảo hiểm, lưu trú, quà tặng.
        </p>
      </div>
      <PwaInstallButton />
    </div>

    <div class="mt-8 grid gap-6 lg:grid-cols-2">
      <!-- Loyalty -->
      <section aria-labelledby="loyalty-heading" class="wh-card self-start">
        <h2 id="loyalty-heading" class="text-xl font-bold">Điểm thưởng</h2>
        <div class="mt-4">
          <PlanningState
            :loading="loyaltyLoading"
            :error="loyaltyError"
            error-fallback="Không tải được điểm thưởng của bạn."
            @retry="loadLoyalty"
          >
            <div class="flex flex-wrap items-center gap-3">
              <span class="text-4xl font-bold tabular-nums">
                {{ loyalty?.points ?? 0 }}
              </span>
              <span class="text-(--wh-text-muted)">điểm</span>
              <UBadge v-if="loyalty?.tier" color="primary" variant="soft">
                Hạng {{ loyalty.tier }}
              </UBadge>
              <UBadge v-if="expiringText" color="warning" variant="soft">
                {{ expiringText }}
              </UBadge>
            </div>
            <form
              class="mt-5 flex flex-wrap items-end gap-3"
              @submit.prevent="redeemPoints"
            >
              <div class="min-w-44">
                <label class="wh-label" for="redeem-points">Số điểm muốn đổi</label>
                <input
                  id="redeem-points"
                  v-model="redeemForm.points"
                  class="wh-input"
                  type="number"
                  min="1"
                  inputmode="numeric"
                />
              </div>
              <UButton
                type="submit"
                color="primary"
                :loading="busy === 'redeem'"
                :disabled="busy !== null"
              >
                Đổi điểm
              </UButton>
            </form>
            <p class="mt-3 text-sm text-(--wh-text-muted)">
              Tỷ lệ quy đổi điểm hiện là mặc định giả định — chờ chốt; điểm
              đổi sẽ được ghi nhận theo chính sách tại thời điểm đổi.
            </p>
          </PlanningState>
        </div>
      </section>

      <!-- Concierge -->
      <section aria-labelledby="concierge-heading" class="wh-card self-start">
        <h2 id="concierge-heading" class="text-xl font-bold">
          Hỗ trợ concierge
        </h2>
        <p class="mt-1 text-sm text-(--wh-text-muted)">
          Cần người thật hỗ trợ tìm nhà cung cấp, thương lượng hay xử lý
          việc phát sinh? Gửi yêu cầu, đội ngũ Wedding Hub sẽ liên hệ lại.
        </p>
        <form class="mt-4 space-y-3" @submit.prevent="createConciergeRequest">
          <div v-if="projects.length > 1">
            <label class="wh-label" for="concierge-project">Kế hoạch cưới</label>
            <select
              id="concierge-project"
              v-model="selectedProjectId"
              class="wh-input"
            >
              <option
                v-for="project in projects"
                :key="project.id"
                :value="project.id"
              >
                {{ project.title || `${project.groomName} & ${project.brideName}` }}
              </option>
            </select>
          </div>
          <div>
            <label class="wh-label" for="concierge-topic">Chủ đề *</label>
            <input
              id="concierge-topic"
              v-model="conciergeForm.topic"
              class="wh-input"
              type="text"
              placeholder="Ví dụ: Tìm ban nhạc cho tiệc tối"
            />
          </div>
          <div>
            <label class="wh-label" for="concierge-detail">Chi tiết</label>
            <textarea
              id="concierge-detail"
              v-model="conciergeForm.detail"
              class="wh-input"
              rows="3"
              placeholder="Ngày cưới, địa điểm, ngân sách dự kiến…"
            />
          </div>
          <UButton
            type="submit"
            color="primary"
            :loading="busy === 'concierge-create'"
            :disabled="busy !== null"
          >
            Gửi yêu cầu hỗ trợ
          </UButton>
        </form>

        <div class="mt-6">
          <h3 class="font-semibold">Yêu cầu của tôi</h3>
          <PlanningState
            :loading="conciergeLoading"
            :error="conciergeError"
            :empty="conciergeRequests.length === 0"
            empty-text="Bạn chưa gửi yêu cầu concierge nào."
            error-fallback="Không tải được yêu cầu concierge."
            @retry="loadConcierge"
          >
            <ul class="mt-3 space-y-3">
              <li
                v-for="request in conciergeRequests"
                :key="request.id"
                class="rounded-xl bg-(--wh-surface-muted) px-4 py-3"
              >
                <div class="flex flex-wrap items-center gap-2">
                  <span class="font-medium">{{ request.topic ?? 'Yêu cầu hỗ trợ' }}</span>
                  <UBadge v-if="request.status" color="neutral" variant="soft">
                    {{ growthStatusLabel(request.status) }}
                  </UBadge>
                  <span class="ml-auto text-sm text-(--wh-text-muted)">
                    {{ formatDateTime(request.createdAt) }}
                  </span>
                </div>
                <p v-if="request.detail" class="mt-1 text-sm text-(--wh-text-muted)">
                  {{ request.detail }}
                </p>
              </li>
            </ul>
          </PlanningState>
        </div>
      </section>
    </div>

    <!-- Partner offers -->
    <section aria-labelledby="offers-heading" class="mt-12">
      <h2 id="offers-heading" class="text-2xl font-bold">Ưu đãi đối tác</h2>
      <div class="mt-4 flex flex-wrap gap-2" role="tablist" aria-label="Loại ưu đãi">
        <button
          v-for="kind in offerKinds"
          :key="kind.value"
          type="button"
          role="tab"
          :aria-selected="offerKind === kind.value"
          class="rounded-full border px-4 py-1.5 text-sm font-medium"
          :class="
            offerKind === kind.value
              ? 'border-(--wh-brand) bg-(--wh-brand-soft) text-(--wh-brand)'
              : 'border-(--wh-border) text-(--wh-text-muted)'
          "
          @click="offerKind = kind.value"
        >
          {{ kind.label }}
        </button>
      </div>
      <UAlert
        class="mt-4"
        color="neutral"
        variant="soft"
        icon="i-lucide-shield-info"
        title="Về ưu đãi bảo hiểm"
        description="Bảo hiểm chỉ do đối tác được cấp phép cung cấp; Wedding Hub chỉ giới thiệu, không bán bảo hiểm, không thu phí bảo hiểm và không chịu trách nhiệm bồi thường. Hãy đọc kỹ điều khoản của đối tác trước khi đăng ký."
      />
      <div class="mt-4">
        <PlanningState
          :loading="offersLoading"
          :error="offersError"
          :empty="offers.length === 0"
          empty-text="Chưa có ưu đãi đối tác nào trong mục này."
          error-fallback="Không tải được ưu đãi đối tác."
          @retry="loadOffers"
        >
          <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
            <article
              v-for="offer in offers"
              :key="offer.id"
              class="flex flex-col rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
            >
              <UBadge color="primary" variant="soft" class="self-start">
                {{ offerKindLabel(offer.kind) }}
              </UBadge>
              <h3 class="mt-3 font-bold">
                {{ offer.title ?? offer.name ?? 'Ưu đãi đối tác' }}
              </h3>
              <p v-if="offer.partnerName" class="text-sm text-(--wh-text-muted)">
                {{ offer.partnerName }}
              </p>
              <p v-if="offer.description" class="mt-2 flex-1 text-sm">
                {{ offer.description }}
              </p>
              <p v-if="offer.discountText" class="mt-2 font-semibold text-(--wh-brand)">
                {{ offer.discountText }}
              </p>
              <p v-if="offer.validUntil" class="mt-1 text-sm text-(--wh-text-muted)">
                Đến {{ formatDate(offer.validUntil) }}
              </p>
              <p
                v-if="offer.kind === 'insurance'"
                class="mt-2 rounded-lg bg-(--wh-surface-muted) p-2 text-xs text-(--wh-text-muted)"
              >
                Sản phẩm bảo hiểm do đối tác được cấp phép cung cấp; Wedding
                Hub chỉ giới thiệu, không bán bảo hiểm.
              </p>
              <UButton
                v-if="offer.url"
                :to="offer.url"
                target="_blank"
                rel="noopener noreferrer"
                color="primary"
                variant="soft"
                block
                class="mt-4"
              >
                Xem ưu đãi
              </UButton>
            </article>
          </div>
        </PlanningState>
      </div>
    </section>

    <!-- Platform campaigns -->
    <section
      v-if="campaigns.length > 0 || campaignsError"
      aria-labelledby="campaigns-heading"
      class="mt-12"
    >
      <h2 id="campaigns-heading" class="text-2xl font-bold">
        Chiến dịch toàn nền tảng
      </h2>
      <UAlert
        v-if="campaignsError"
        class="mt-4"
        color="error"
        variant="soft"
        :title="errorMessage(campaignsError, 'Không tải được chiến dịch.')"
        role="alert"
        :actions="[{ label: 'Thử lại', onClick: loadCampaigns }]"
      />
      <div v-else class="mt-4 grid gap-4 sm:grid-cols-2">
        <article
          v-for="campaign in campaigns"
          :key="campaign.id"
          class="wh-card"
        >
          <div class="flex flex-wrap items-center gap-2">
            <h3 class="font-semibold">
              {{ campaign.title ?? campaign.name ?? 'Chiến dịch' }}
            </h3>
            <UBadge v-if="campaign.status" color="primary" variant="soft">
              {{ growthStatusLabel(campaign.status) }}
            </UBadge>
          </div>
          <p v-if="campaign.description" class="mt-1 text-sm text-(--wh-text-muted)">
            {{ campaign.description }}
          </p>
          <p
            v-if="campaign.startsAt || campaign.endsAt"
            class="mt-2 text-sm text-(--wh-text-muted)"
          >
            {{ formatDate(campaign.startsAt) }} – {{ formatDate(campaign.endsAt) }}
          </p>
        </article>
      </div>
    </section>

    <!-- Account data -->
    <section aria-labelledby="account-data-heading" class="mt-12">
      <h2 id="account-data-heading" class="text-2xl font-bold">
        Dữ liệu &amp; thông báo
      </h2>
      <div class="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <div class="wh-card">
          <h3 class="font-semibold">Xuất dữ liệu của tôi</h3>
          <p class="mt-1 text-sm text-(--wh-text-muted)">
            Tải xuống bản sao dữ liệu tài khoản và kế hoạch cưới dạng JSON.
          </p>
          <UButton
            color="neutral"
            variant="outline"
            icon="i-lucide-download"
            class="mt-3"
            :loading="busy === 'data-export'"
            :disabled="busy !== null"
            @click="exportMyData"
          >
            Tải dữ liệu
          </UButton>
        </div>
        <div class="wh-card">
          <h3 class="font-semibold">Thông báo đẩy</h3>
          <p class="mt-1 text-sm text-(--wh-text-muted)">
            Nhận thông báo đặt lịch và xác nhận tham dự ngay trên thiết bị
            này.
          </p>
          <UButton
            color="neutral"
            variant="outline"
            icon="i-lucide-bell-ring"
            class="mt-3"
            :loading="busy === 'push'"
            :disabled="busy !== null || pushState === 'enabled'"
            @click="enablePushNotifications"
          >
            {{ pushState === 'enabled' ? 'Đã bật thông báo' : 'Bật thông báo đẩy' }}
          </UButton>
          <p v-if="pushState === 'unsupported'" class="mt-2 text-sm text-(--wh-text-muted)">
            Trình duyệt này chưa hỗ trợ thông báo đẩy.
          </p>
          <p v-else-if="pushState === 'denied'" class="mt-2 text-sm text-(--wh-text-muted)">
            Bạn đã từ chối quyền thông báo; hãy cấp lại trong cài đặt trình
            duyệt nếu muốn bật.
          </p>
          <p v-else-if="pushState === 'no-vapid'" class="mt-2 text-sm text-(--wh-text-muted)">
            Đã cấp quyền, nhưng máy chủ chưa công bố khóa đẩy (VAPID) nên
            thiết bị chưa được đăng ký nhận thông báo.
          </p>
        </div>
        <div class="wh-card">
          <h3 class="font-semibold">Tuỳ chọn thông báo</h3>
          <p class="mt-1 text-sm text-(--wh-text-muted)">
            Chọn kênh nhận thông báo đặt lịch, xác nhận tham dự và nhắc việc.
            Lựa chọn được lưu trên máy chủ và áp dụng cho email, thông báo
            trong ứng dụng và thông báo đẩy.
          </p>
          <div class="mt-3 space-y-2">
            <label class="flex items-center gap-2 text-sm">
              <input
                v-model="notifPrefs.inAppEnabled"
                type="checkbox"
                class="size-4 accent-(--wh-brand)"
              />
              Thông báo trong ứng dụng
            </label>
            <label class="flex items-center gap-2 text-sm">
              <input
                v-model="notifPrefs.emailEnabled"
                type="checkbox"
                class="size-4 accent-(--wh-brand)"
              />
              Thông báo qua email
            </label>
          </div>
          <UButton
            color="neutral"
            variant="outline"
            icon="i-lucide-bell"
            class="mt-3"
            :loading="busy === 'notif-prefs'"
            :disabled="busy !== null"
            @click="saveNotificationPreferences"
          >
            Lưu tuỳ chọn
          </UButton>
          <p v-if="notifPrefsSaved" class="mt-2 text-sm text-(--wh-text-muted)" role="status">
            Đã lưu tuỳ chọn thông báo của bạn.
          </p>
        </div>
        <div class="wh-card">
          <h3 class="font-semibold">Xóa tài khoản</h3>
          <p class="mt-1 text-sm text-(--wh-text-muted)">
            Gửi yêu cầu xóa tài khoản và dữ liệu liên quan. Đội ngũ Wedding
            Hub sẽ xác nhận với bạn trước khi xóa.
          </p>
          <UAlert
            v-if="deletionRequested"
            class="mt-3"
            color="success"
            variant="soft"
            title="Đã ghi nhận yêu cầu xóa tài khoản."
            role="status"
          />
          <template v-else>
            <UButton
              color="error"
              :variant="deletionArmed ? 'solid' : 'soft'"
              icon="i-lucide-trash-2"
              class="mt-3"
              :loading="busy === 'account-deletion'"
              :disabled="busy !== null"
              @click="requestAccountDeletion"
            >
              {{
                deletionArmed
                  ? 'Chắc chắn gửi yêu cầu xóa?'
                  : 'Yêu cầu xóa tài khoản'
              }}
            </UButton>
            <UButton
              v-if="deletionArmed"
              color="neutral"
              variant="ghost"
              class="mt-3"
              @click="deletionArmed = false"
            >
              Hủy
            </UButton>
          </template>
        </div>
      </div>
    </section>
  </div>
</template>
