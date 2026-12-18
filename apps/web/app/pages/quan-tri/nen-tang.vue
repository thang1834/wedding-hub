<script setup lang="ts">
import type { FeatureFlag, FraudSignal } from '~/types/growth';

// Platform admin (GĐ5): executive report, fraud-signal decisions
// (feature 112), feature flags and anonymised market analytics (104).
// The backend enforces platform-admin permission; a 403 renders as an
// honest permission state via PlanningState.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Quản trị nền tảng', robots: 'noindex' });

const api = useApi();
const toast = useToast();
const busy = ref<string | null>(null);

const reportLabels: Record<string, string> = {
  totalUsers: 'Tổng người dùng',
  couples: 'Cặp đôi',
  organizations: 'Tổ chức nhà cung cấp',
  vendors: 'Nhà cung cấp',
  bookings: 'Đặt lịch',
  leads: 'Lead yêu cầu báo giá',
  revenueVnd: 'Doanh thu nền tảng',
  subscriptionRevenueVnd: 'Doanh thu gói thuê bao',
  gmvVnd: 'Tổng giá trị giao dịch (GMV)',
  activeSubscriptions: 'Gói thuê bao đang hoạt động',
  disputes: 'Tranh chấp',
  openDisputes: 'Tranh chấp đang mở',
  period: 'Kỳ báo cáo',
  generatedAt: 'Thời điểm tạo báo cáo',
  byCategory: 'Theo danh mục',
  byProvince: 'Theo tỉnh/thành',
  byStatus: 'Theo trạng thái',
  averageBookingValueVnd: 'Giá trị đặt lịch trung bình',
  conversionRate: 'Tỷ lệ chuyển đổi',
};

// --- Executive report ---------------------------------------------------------
const executiveReport = ref<unknown>(null);
const executiveLoading = ref(true);
const executiveError = ref<unknown>(null);
const executiveRows = computed(() =>
  growthStatRows(executiveReport.value, reportLabels),
);

async function loadExecutiveReport() {
  executiveLoading.value = true;
  executiveError.value = null;
  try {
    executiveReport.value = await api.get('/admin/executive-report');
  } catch (err) {
    executiveError.value = err;
    executiveReport.value = null;
  } finally {
    executiveLoading.value = false;
  }
}

// --- Fraud signals ------------------------------------------------------------
const fraudSignals = ref<FraudSignal[]>([]);
const fraudLoading = ref(true);
const fraudError = ref<unknown>(null);

async function loadFraudSignals() {
  fraudLoading.value = true;
  fraudError.value = null;
  try {
    fraudSignals.value = growthItems(
      await api.get<FraudSignal[] | { items: FraudSignal[] }>(
        '/admin/fraud-signals',
      ),
    );
  } catch (err) {
    fraudError.value = err;
    fraudSignals.value = [];
  } finally {
    fraudLoading.value = false;
  }
}

async function decideFraudSignal(
  signal: FraudSignal,
  decision: 'confirmed' | 'dismissed',
) {
  busy.value = `fraud-${signal.id}-${decision}`;
  try {
    await api.post(`/admin/fraud-signals/${signal.id}/decide`, { decision });
    toast.add({
      title:
        decision === 'confirmed'
          ? 'Đã xác nhận tín hiệu gian lận'
          : 'Đã bỏ qua tín hiệu gian lận',
      color: 'success',
    });
    await loadFraudSignals();
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Xử lý tín hiệu gian lận không thành công.'),
      color: 'error',
    });
  } finally {
    busy.value = null;
  }
}

const severityLabel = (severity?: string) =>
  ({ high: 'Cao', medium: 'Trung bình', low: 'Thấp' })[severity ?? ''] ??
  severity ??
  null;

// --- Feature flags ------------------------------------------------------------
const featureFlags = ref<FeatureFlag[]>([]);
const flagsLoading = ref(true);
const flagsError = ref<unknown>(null);

async function loadFeatureFlags() {
  flagsLoading.value = true;
  flagsError.value = null;
  try {
    featureFlags.value = normalizeFeatureFlags(
      await api.get('/admin/feature-flags'),
    );
  } catch (err) {
    flagsError.value = err;
    featureFlags.value = [];
  } finally {
    flagsLoading.value = false;
  }
}

async function toggleFeatureFlag(flag: FeatureFlag) {
  const next = !flag.enabled;
  busy.value = `flag-${flag.key}`;
  try {
    await api.request('/admin/feature-flags', {
      method: 'PUT',
      body: { key: flag.key, enabled: next },
    });
    flag.enabled = next;
    toast.add({
      title: `Đã ${next ? 'bật' : 'tắt'} tính năng ${flag.key}`,
      color: 'success',
    });
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Cập nhật cờ tính năng không thành công.'),
      color: 'error',
    });
    await loadFeatureFlags();
  } finally {
    busy.value = null;
  }
}

// --- Market analytics ---------------------------------------------------------
const marketAnalytics = ref<unknown>(null);
const marketLoading = ref(true);
const marketError = ref<unknown>(null);
const marketRows = computed(() =>
  growthStatRows(marketAnalytics.value, reportLabels),
);

async function loadMarketAnalytics() {
  marketLoading.value = true;
  marketError.value = null;
  try {
    marketAnalytics.value = await api.get('/admin/market-analytics');
  } catch (err) {
    marketError.value = err;
    marketAnalytics.value = null;
  } finally {
    marketLoading.value = false;
  }
}

onMounted(() => {
  loadExecutiveReport();
  loadFraudSignals();
  loadFeatureFlags();
  loadMarketAnalytics();
});
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6">
    <nav aria-label="Đường dẫn" class="text-sm text-(--wh-text-muted)">
      <NuxtLink to="/bang-dieu-khien" class="hover:text-(--wh-brand)">
        Bảng điều khiển
      </NuxtLink>
      <span aria-hidden="true"> / </span>
      <NuxtLink to="/quan-tri/tranh-chap" class="hover:text-(--wh-brand)">
        Tranh chấp
      </NuxtLink>
      <span aria-hidden="true"> / </span>
      <span aria-current="page">Quản trị nền tảng</span>
    </nav>
    <h1 class="mt-3 text-3xl font-bold">Quản trị nền tảng</h1>
    <p class="mt-2 max-w-2xl text-(--wh-text-muted)">
      Báo cáo điều hành, tín hiệu gian lận, cờ tính năng và phân tích thị
      trường ẩn danh. Mục này chỉ dành cho quản trị nền tảng.
    </p>

    <!-- Executive report -->
    <section aria-labelledby="executive-heading" class="mt-10">
      <h2 id="executive-heading" class="text-2xl font-bold">Báo cáo điều hành</h2>
      <div class="mt-4">
        <PlanningState
          :loading="executiveLoading"
          :error="executiveError"
          :empty="executiveRows.length === 0"
          empty-text="Báo cáo điều hành chưa có số liệu."
          error-fallback="Không tải được báo cáo điều hành. Mục này dành cho quản trị nền tảng."
          @retry="loadExecutiveReport"
        >
          <dl class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
            <div
              v-for="row in executiveRows"
              :key="row.label"
              class="wh-card"
            >
              <dt class="text-sm text-(--wh-text-muted)">{{ row.label }}</dt>
              <dd class="mt-1 text-xl font-bold tabular-nums">{{ row.value }}</dd>
            </div>
          </dl>
        </PlanningState>
      </div>
    </section>

    <!-- Fraud signals -->
    <section aria-labelledby="fraud-heading" class="mt-12">
      <h2 id="fraud-heading" class="text-2xl font-bold">
        Tín hiệu gian lận
        <UBadge v-if="fraudSignals.length > 0" color="warning" variant="soft">
          {{ fraudSignals.length }}
        </UBadge>
      </h2>
      <p class="mt-1 max-w-2xl text-sm text-(--wh-text-muted)">
        Tín hiệu bất thường về mã ưu đãi, đánh giá và lead. Xác nhận khi đã
        kiểm chứng là gian lận; bỏ qua khi là hoạt động bình thường.
      </p>
      <div class="mt-4">
        <PlanningState
          :loading="fraudLoading"
          :error="fraudError"
          :empty="fraudSignals.length === 0"
          empty-text="Không có tín hiệu gian lận nào đang chờ xử lý."
          error-fallback="Không tải được tín hiệu gian lận. Mục này dành cho quản trị nền tảng."
          @retry="loadFraudSignals"
        >
          <ul class="space-y-4">
            <li
              v-for="signal in fraudSignals"
              :key="signal.id"
              class="wh-card"
            >
              <div class="flex flex-wrap items-center gap-2">
                <h3 class="font-semibold">
                  {{ signal.title ?? signal.kind ?? signal.type ?? 'Tín hiệu gian lận' }}
                </h3>
                <UBadge
                  v-if="severityLabel(signal.severity)"
                  :color="signal.severity === 'high' ? 'error' : 'warning'"
                  variant="soft"
                >
                  Mức độ: {{ severityLabel(signal.severity) }}
                </UBadge>
                <UBadge v-if="signal.status" color="neutral" variant="soft">
                  {{ growthStatusLabel(signal.status) }}
                </UBadge>
                <span class="ml-auto text-sm text-(--wh-text-muted)">
                  {{ formatDateTime(signal.createdAt) }}
                </span>
              </div>
              <p v-if="signal.description" class="mt-1 text-sm">
                {{ signal.description }}
              </p>
              <p
                v-if="signal.subjectType || signal.subjectId"
                class="mt-1 text-sm text-(--wh-text-muted)"
              >
                Đối tượng: {{ signal.subjectType ?? '—' }}
                <code v-if="signal.subjectId">{{ signal.subjectId }}</code>
              </p>
              <div
                v-if="signal.status !== 'confirmed' && signal.status !== 'dismissed'"
                class="mt-3 flex flex-wrap gap-2"
              >
                <UButton
                  size="sm"
                  color="error"
                  variant="soft"
                  icon="i-lucide-shield-alert"
                  :loading="busy === `fraud-${signal.id}-confirmed`"
                  :disabled="busy !== null"
                  @click="decideFraudSignal(signal, 'confirmed')"
                >
                  Xác nhận gian lận
                </UButton>
                <UButton
                  size="sm"
                  color="neutral"
                  variant="outline"
                  :loading="busy === `fraud-${signal.id}-dismissed`"
                  :disabled="busy !== null"
                  @click="decideFraudSignal(signal, 'dismissed')"
                >
                  Bỏ qua (bình thường)
                </UButton>
              </div>
            </li>
          </ul>
        </PlanningState>
      </div>
    </section>

    <div class="mt-12 grid gap-6 lg:grid-cols-2">
      <!-- Feature flags -->
      <section aria-labelledby="flags-heading" class="wh-card self-start">
        <h2 id="flags-heading" class="text-xl font-bold">Cờ tính năng</h2>
        <p class="mt-1 text-sm text-(--wh-text-muted)">
          Bật/tắt tính năng toàn nền tảng. Thay đổi áp dụng ngay cho người
          dùng; hãy cân nhắc trước khi tắt tính năng đang có người dùng.
        </p>
        <div class="mt-4">
          <PlanningState
            :loading="flagsLoading"
            :error="flagsError"
            :empty="featureFlags.length === 0"
            empty-text="Chưa có cờ tính năng nào."
            error-fallback="Không tải được cờ tính năng. Mục này dành cho quản trị nền tảng."
            @retry="loadFeatureFlags"
          >
            <ul class="divide-y divide-(--wh-border)">
              <li
                v-for="flag in featureFlags"
                :key="flag.key"
                class="flex flex-wrap items-center gap-3 py-3"
              >
                <div class="min-w-0 flex-1">
                  <code class="font-medium">{{ flag.key }}</code>
                  <p v-if="flag.description" class="text-sm text-(--wh-text-muted)">
                    {{ flag.description }}
                  </p>
                </div>
                <UBadge
                  :color="flag.enabled ? 'success' : 'neutral'"
                  variant="soft"
                >
                  {{ flag.enabled ? 'Đang bật' : 'Đang tắt' }}
                </UBadge>
                <UButton
                  size="sm"
                  :color="flag.enabled ? 'neutral' : 'primary'"
                  :variant="flag.enabled ? 'outline' : 'solid'"
                  :loading="busy === `flag-${flag.key}`"
                  :disabled="busy !== null"
                  @click="toggleFeatureFlag(flag)"
                >
                  {{ flag.enabled ? 'Tắt' : 'Bật' }}
                </UButton>
              </li>
            </ul>
          </PlanningState>
        </div>
      </section>

      <!-- Market analytics -->
      <section aria-labelledby="market-heading" class="wh-card self-start">
        <h2 id="market-heading" class="text-xl font-bold">
          Phân tích thị trường
        </h2>
        <p class="mt-1 text-sm text-(--wh-text-muted)">
          Số liệu tổng hợp ẩn danh về nhu cầu và nguồn cung trên nền tảng,
          không chứa thông tin cá nhân của cặp đôi hay nhà cung cấp.
        </p>
        <div class="mt-4">
          <PlanningState
            :loading="marketLoading"
            :error="marketError"
            :empty="marketRows.length === 0"
            empty-text="Chưa có số liệu phân tích thị trường."
            error-fallback="Không tải được phân tích thị trường. Mục này dành cho quản trị nền tảng."
            @retry="loadMarketAnalytics"
          >
            <dl class="grid gap-3 sm:grid-cols-2">
              <div
                v-for="row in marketRows"
                :key="row.label"
                class="rounded-xl bg-(--wh-surface-muted) px-4 py-3"
              >
                <dt class="text-sm text-(--wh-text-muted)">{{ row.label }}</dt>
                <dd class="mt-1 font-semibold tabular-nums">{{ row.value }}</dd>
              </div>
            </dl>
          </PlanningState>
        </div>
      </section>
    </div>
  </div>
</template>
