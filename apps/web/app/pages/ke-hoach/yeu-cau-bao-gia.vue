<script setup lang="ts">
import type {
  CouponValidation,
  Quote,
  QuoteRequest,
  QuoteRequestDetail,
} from '~/types/marketplace';

// My quote requests (GĐ2): list per wedding project, detail with lead
// statuses, side-by-side quote comparison, cancel, message threads and
// a coupon checker. Auth-guarded SPA like the rest of /ke-hoach.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Yêu cầu báo giá của tôi', robots: 'noindex' });

const api = useApi();
const toast = useToast();
const bookingApi = useBookingApi();
const { categories, provinces } = useReferenceData();
const categoryLabels = computed(() => labelMap(categories.data.value));
const provinceLabels = computed(() => labelMap(provinces.data.value));
const {
  projects,
  selectedProjectId,
  selectedProject,
  loading: projectsLoading,
  error: projectsError,
  load: loadProjects,
} = useMyProjects();

const requests = ref<QuoteRequest[]>([]);
const requestsLoading = ref(true);
const requestsError = ref<unknown>(null);
const selectedRequestId = ref<string | null>(null);
const detail = ref<QuoteRequestDetail | null>(null);
const comparisonQuotes = ref<Quote[]>([]);
const detailLoading = ref(false);
const detailError = ref<unknown>(null);
const cancelling = ref(false);

async function loadRequests() {
  requestsLoading.value = true;
  requestsError.value = null;
  try {
    await loadProjects();
    const project = selectedProject.value;
    if (!project) {
      requests.value = [];
      return;
    }
    const payload = await api.get<QuoteRequest[] | { items: QuoteRequest[] }>(
      '/quote-requests',
      { query: { weddingProjectId: project.id } },
    );
    requests.value = Array.isArray(payload) ? payload : (payload.items ?? []);
    if (
      selectedRequestId.value &&
      !requests.value.some((request) => request.id === selectedRequestId.value)
    ) {
      selectedRequestId.value = null;
      detail.value = null;
      comparisonQuotes.value = [];
    }
  } catch (err) {
    requestsError.value = err;
  } finally {
    requestsLoading.value = false;
  }
}

async function selectRequest(requestId: string) {
  selectedRequestId.value = requestId;
  detailLoading.value = true;
  detailError.value = null;
  try {
    const [detailPayload, comparison] = await Promise.all([
      api.get<QuoteRequestDetail | QuoteRequest>(`/quote-requests/${requestId}`),
      api
        .get<{ quotes: Quote[] }>(`/quote-requests/${requestId}/comparison`)
        .catch(() => null),
    ]);
    detail.value =
      'request' in detailPayload
        ? detailPayload
        : {
            request: detailPayload,
            leads: detailPayload.leads ?? [],
            quotes: detailPayload.quotes ?? [],
          };
    comparisonQuotes.value =
      comparison?.quotes ?? detail.value.quotes ?? [];
  } catch (err) {
    detailError.value = err;
    detail.value = null;
    comparisonQuotes.value = [];
  } finally {
    detailLoading.value = false;
  }
}

const selectedRequest = computed(
  () =>
    detail.value?.request ??
    requests.value.find((request) => request.id === selectedRequestId.value) ??
    null,
);
const detailLeads = computed(
  () => detail.value?.leads ?? selectedRequest.value?.leads ?? [],
);
const canCancel = computed(() => {
  const status = selectedRequest.value?.status;
  return Boolean(status) && !['cancelled', 'canceled', 'closed', 'expired', 'booked'].includes(status!);
});

async function cancelRequest() {
  if (!selectedRequestId.value) return;
  cancelling.value = true;
  try {
    await api.post(`/quote-requests/${selectedRequestId.value}/cancel`);
    toast.add({ title: 'Đã huỷ yêu cầu báo giá', color: 'success' });
    await loadRequests();
    if (selectedRequestId.value) await selectRequest(selectedRequestId.value);
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Huỷ yêu cầu báo giá không thành công.'),
      color: 'error',
    });
  } finally {
    cancelling.value = false;
  }
}

// --- Accept a quote & book (GĐ3) -------------------------------------------
// Approving the quote then creating the booking; money goes straight
// from the couple to the vendor (the platform never holds it) and the
// deposit split on the payment schedule is an assumed default.
const bookingQuote = ref<Quote | null>(null);
const bookingForm = reactive({
  startsAt: '',
  endsAt: '',
  location: '',
  couponCode: '',
});
const bookingSubmitting = ref(false);
const approvedQuoteIds = ref<Set<string>>(new Set());

function openBookingForm(quote: Quote) {
  bookingQuote.value = quote;
  const eventDate = selectedRequest.value?.eventDate;
  bookingForm.startsAt = eventDate
    ? toDateTimeInput(`${toDateInput(eventDate)}T09:00:00`)
    : '';
  bookingForm.endsAt = eventDate
    ? toDateTimeInput(`${toDateInput(eventDate)}T17:00:00`)
    : '';
  bookingForm.location = selectedRequest.value?.venue ?? '';
  bookingForm.couponCode = '';
}

async function submitBooking() {
  const quote = bookingQuote.value;
  const projectId =
    selectedRequest.value?.weddingProjectId ?? selectedProject.value?.id;
  const startsAt = fromDateTimeInput(bookingForm.startsAt);
  const endsAt = fromDateTimeInput(bookingForm.endsAt);
  if (!quote || !projectId || !startsAt || !endsAt) {
    toast.add({
      title: 'Hãy chọn báo giá và nhập thời gian bắt đầu / kết thúc',
      color: 'warning',
    });
    return;
  }
  bookingSubmitting.value = true;
  try {
    const alreadyApproved =
      approvedQuoteIds.value.has(quote.id) ||
      ['accepted', 'approved'].includes(quote.status ?? '');
    if (!alreadyApproved) {
      await bookingApi.approveQuote(quote.id);
      approvedQuoteIds.value = new Set([...approvedQuoteIds.value, quote.id]);
    }
    const booking = await bookingApi.createBooking({
      quoteId: quote.id,
      weddingProjectId: projectId,
      startsAt,
      endsAt,
      location: optionalText(bookingForm.location),
      couponCode: optionalText(bookingForm.couponCode),
    });
    toast.add({ title: 'Đã chấp nhận báo giá và tạo đặt lịch', color: 'success' });
    await navigateTo(`/dat-lich/${booking.id}`);
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Đặt lịch không thành công.'),
      color: 'error',
    });
  } finally {
    bookingSubmitting.value = false;
  }
}

watch(selectedProjectId, () => {
  selectedRequestId.value = null;
  detail.value = null;
  comparisonQuotes.value = [];
  bookingQuote.value = null;
  loadRequests();
});
onMounted(loadRequests);

// --- Coupon checker ---------------------------------------------------------
const couponForm = reactive({
  code: '',
  organizationId: '',
  category: '',
  province: '',
  eventDate: '',
  amountVnd: '' as string | number,
});
const couponResult = ref<CouponValidation | null>(null);
const couponError = ref<string | null>(null);
const checkingCoupon = ref(false);

async function checkCoupon() {
  couponError.value = null;
  couponResult.value = null;
  if (!couponForm.code.trim()) {
    couponError.value = 'Hãy nhập mã ưu đãi cần kiểm tra.';
    return;
  }
  checkingCoupon.value = true;
  try {
    couponResult.value = await api.get<CouponValidation>('/coupons/validate', {
      query: {
        code: couponForm.code.trim(),
        organizationId: optionalText(couponForm.organizationId),
        category: optionalText(couponForm.category),
        province: optionalText(couponForm.province),
        eventDate: optionalText(couponForm.eventDate),
        amountVnd: optionalNumber(couponForm.amountVnd),
      },
    });
  } catch (err) {
    couponError.value = errorMessage(err, 'Không kiểm tra được mã ưu đãi.');
  } finally {
    checkingCoupon.value = false;
  }
}
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6">
    <nav aria-label="Đường dẫn" class="text-sm text-(--wh-text-muted)">
      <NuxtLink to="/ke-hoach" class="hover:text-(--wh-brand)">Kế hoạch cưới</NuxtLink>
      <span aria-hidden="true"> / </span>
      <span aria-current="page">Yêu cầu báo giá</span>
    </nav>
    <h1 class="mt-3 text-3xl font-bold">Yêu cầu báo giá của tôi</h1>
    <p class="mt-2 max-w-2xl text-(--wh-text-muted)">
      Theo dõi các yêu cầu đã gửi, so sánh báo giá chi tiết (kèm VAT và hạn
      hiệu lực) và nhắn tin với nhà cung cấp.
    </p>
    <div class="mt-4 flex flex-wrap gap-2">
      <UButton to="/nha-cung-cap" color="primary" icon="i-lucide-search">
        Tìm thêm nhà cung cấp
      </UButton>
      <UButton to="/ke-hoach/yeu-thich" color="neutral" variant="outline" icon="i-lucide-heart">
        Danh sách yêu thích
      </UButton>
    </div>

    <UAlert
      v-if="projectsError"
      class="mt-6"
      color="error"
      variant="soft"
      icon="i-lucide-circle-alert"
      :title="projectsError"
      role="alert"
    />
    <div
      v-else-if="!projectsLoading && projects.length === 0"
      class="mt-8 rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-6 text-center"
    >
      <p class="text-(--wh-text-muted)">
        Bạn chưa có kế hoạch cưới nào. Yêu cầu báo giá gắn với một kế hoạch
        cưới cụ thể.
      </p>
      <UButton to="/ke-hoach" color="primary" class="mt-4">Tạo kế hoạch cưới</UButton>
    </div>

    <template v-else>
      <div class="mt-8 max-w-sm">
        <label class="wh-label" for="rfq-project-select">Kế hoạch cưới</label>
        <select id="rfq-project-select" v-model="selectedProjectId" class="wh-input">
          <option v-for="project in projects" :key="project.id" :value="project.id">
            {{ project.title }}
          </option>
        </select>
      </div>

      <div class="mt-6 grid items-start gap-6 lg:grid-cols-5">
        <!-- Request list -->
        <section aria-labelledby="danh-sach-rfq-heading" class="lg:col-span-2">
          <h2 id="danh-sach-rfq-heading" class="text-xl font-bold">Yêu cầu đã gửi</h2>
          <div class="mt-4">
            <PlanningState
              :loading="requestsLoading"
              :error="requestsError"
              :empty="requests.length === 0"
              empty-text="Kế hoạch này chưa có yêu cầu báo giá nào. Hãy chọn nhà cung cấp và gửi yêu cầu đầu tiên."
              error-fallback="Không tải được yêu cầu báo giá."
              @retry="loadRequests"
            >
              <ul class="space-y-3">
                <li v-for="request in requests" :key="request.id">
                  <button
                    type="button"
                    class="w-full rounded-2xl border p-4 text-left transition"
                    :class="
                      request.id === selectedRequestId
                        ? 'border-(--wh-brand) bg-(--wh-brand-soft)'
                        : 'border-(--wh-border) bg-(--wh-surface) hover:border-(--wh-brand)'
                    "
                    :aria-current="request.id === selectedRequestId ? 'true' : undefined"
                    @click="selectRequest(request.id)"
                  >
                    <span class="flex flex-wrap items-center gap-2">
                      <span class="font-semibold">
                        {{ codeLabel(categoryLabels, request.category) || 'Yêu cầu báo giá' }}
                      </span>
                      <UBadge color="primary" variant="soft">
                        {{ quoteRequestStatusLabel(request.status) }}
                      </UBadge>
                    </span>
                    <span class="mt-1 block text-sm text-(--wh-text-muted)">
                      <template v-if="request.eventDate">
                        Ngày tổ chức {{ formatDate(request.eventDate) }}
                      </template>
                      <template v-if="request.province">
                        · {{ codeLabel(provinceLabels, request.province) }}
                      </template>
                    </span>
                    <span class="mt-1 block text-sm text-(--wh-text-muted)">
                      Đã gửi tới {{ request.leads?.length ?? 0 }} nhà cung cấp
                      <template v-if="request.createdAt">
                        · {{ formatDateTime(request.createdAt) }}
                      </template>
                    </span>
                  </button>
                </li>
              </ul>
            </PlanningState>
          </div>
        </section>

        <!-- Detail + comparison -->
        <section aria-labelledby="chi-tiet-rfq-heading" class="lg:col-span-3">
          <h2 id="chi-tiet-rfq-heading" class="text-xl font-bold">Chi tiết &amp; so sánh báo giá</h2>
          <div class="mt-4">
            <PlanningState
              :loading="detailLoading"
              :error="detailError"
              error-fallback="Không tải được chi tiết yêu cầu báo giá."
              @retry="selectedRequestId && selectRequest(selectedRequestId)"
            >
              <div
                v-if="!selectedRequest"
                class="rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-6 text-center text-(--wh-text-muted)"
              >
                Chọn một yêu cầu ở danh sách bên trái để xem báo giá nhận được.
              </div>
              <div v-else class="space-y-6">
                <article class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5">
                  <div class="flex flex-wrap items-center gap-2">
                    <h3 class="font-semibold">
                      {{ codeLabel(categoryLabels, selectedRequest.category) || 'Yêu cầu báo giá' }}
                    </h3>
                    <UBadge color="primary" variant="soft">
                      {{ quoteRequestStatusLabel(selectedRequest.status) }}
                    </UBadge>
                    <UButton
                      v-if="canCancel"
                      class="ml-auto"
                      color="error"
                      variant="soft"
                      size="sm"
                      :loading="cancelling"
                      :disabled="cancelling"
                      @click="cancelRequest"
                    >
                      Huỷ yêu cầu
                    </UButton>
                  </div>
                  <dl class="mt-3 grid gap-2 text-sm sm:grid-cols-2">
                    <div v-if="selectedRequest.eventDate">
                      <dt class="text-(--wh-text-muted)">Ngày tổ chức</dt>
                      <dd class="font-medium">{{ formatDate(selectedRequest.eventDate) }}</dd>
                    </div>
                    <div v-if="selectedRequest.province">
                      <dt class="text-(--wh-text-muted)">Tỉnh / thành</dt>
                      <dd class="font-medium">
                        {{ codeLabel(provinceLabels, selectedRequest.province) }}
                      </dd>
                    </div>
                    <div v-if="selectedRequest.venue">
                      <dt class="text-(--wh-text-muted)">Địa điểm</dt>
                      <dd class="font-medium">{{ selectedRequest.venue }}</dd>
                    </div>
                    <div v-if="selectedRequest.guestCount">
                      <dt class="text-(--wh-text-muted)">Số khách dự kiến</dt>
                      <dd class="font-medium">{{ selectedRequest.guestCount }}</dd>
                    </div>
                    <div
                      v-if="selectedRequest.budgetMinVnd || selectedRequest.budgetMaxVnd"
                    >
                      <dt class="text-(--wh-text-muted)">Ngân sách</dt>
                      <dd class="font-medium">
                        {{ priceRangeText(selectedRequest.budgetMinVnd, selectedRequest.budgetMaxVnd) }}
                      </dd>
                    </div>
                  </dl>
                  <p v-if="selectedRequest.needs" class="mt-3 whitespace-pre-line text-sm">
                    <span class="font-medium">Nhu cầu:</span> {{ selectedRequest.needs }}
                  </p>

                  <h4 class="mt-5 font-semibold">Trạng thái từng nhà cung cấp</h4>
                  <ul v-if="detailLeads.length > 0" class="mt-2 space-y-2 text-sm">
                    <li
                      v-for="lead in detailLeads"
                      :key="lead.id"
                      class="flex flex-wrap items-center gap-2 rounded-xl bg-(--wh-surface-muted) px-3 py-2"
                    >
                      <span class="min-w-0 flex-1 font-medium">
                        {{ lead.vendorName ?? 'Nhà cung cấp' }}
                      </span>
                      <UBadge color="neutral" variant="soft">
                        {{ leadStatusLabel(lead.status) }}
                      </UBadge>
                    </li>
                  </ul>
                  <p v-else class="mt-2 text-sm text-(--wh-text-muted)">
                    Chưa có thông tin nhà cung cấp nhận yêu cầu.
                  </p>
                </article>

                <article class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5">
                  <h3 class="font-semibold">So sánh báo giá nhận được</h3>
                  <p
                    v-if="comparisonQuotes.length === 0"
                    class="mt-2 text-sm text-(--wh-text-muted)"
                  >
                    Chưa có báo giá nào. Khi nhà cung cấp phản hồi, báo giá chi
                    tiết sẽ hiện ở đây để bạn so sánh từng hạng mục, VAT và
                    tổng cộng.
                  </p>
                  <div v-else class="mt-4">
                    <MarketplaceQuoteCompare :quotes="comparisonQuotes" />
                    <p class="mt-3 text-xs text-(--wh-text-muted)">
                      Tổng cộng là số tiền cuối cùng phải trả: báo giá “VAT
                      tính thêm” đã cộng VAT vào tổng, báo giá “đã gồm VAT”
                      thì VAT nằm trong giá hạng mục.
                    </p>
                    <ul class="mt-4 space-y-2">
                      <li
                        v-for="quote in comparisonQuotes"
                        :key="quote.id"
                        class="flex flex-wrap items-center gap-2 rounded-xl bg-(--wh-surface-muted) px-3 py-2"
                      >
                        <span class="min-w-0 flex-1 font-medium">
                          {{ quote.vendorName ?? 'Nhà cung cấp' }}
                          <span class="text-(--wh-text-muted)">
                            · {{ formatMoney(quote.totalVnd) }}
                          </span>
                        </span>
                        <UButton
                          size="sm"
                          color="primary"
                          icon="i-lucide-calendar-check"
                          @click="openBookingForm(quote)"
                        >
                          Chấp nhận báo giá &amp; đặt lịch
                        </UButton>
                      </li>
                    </ul>
                    <form
                      v-if="bookingQuote"
                      class="mt-4 grid gap-3 rounded-xl border border-(--wh-border) p-4 sm:grid-cols-2"
                      @submit.prevent="submitBooking"
                    >
                      <h4 class="font-semibold sm:col-span-2">
                        Đặt lịch với {{ bookingQuote.vendorName ?? 'nhà cung cấp' }}
                        ({{ formatMoney(bookingQuote.totalVnd) }})
                      </h4>
                      <p class="text-sm text-(--wh-text-muted) sm:col-span-2">
                        {{ MONEY_MODEL_NOTE }} Tỉ lệ đặt cọc trên lịch thanh
                        toán là {{ ASSUMED_DEFAULTS_LABEL }}.
                      </p>
                      <div>
                        <label class="wh-label" for="booking-starts-at">Bắt đầu *</label>
                        <input
                          id="booking-starts-at"
                          v-model="bookingForm.startsAt"
                          type="datetime-local"
                          class="wh-input"
                        />
                      </div>
                      <div>
                        <label class="wh-label" for="booking-ends-at">Kết thúc *</label>
                        <input
                          id="booking-ends-at"
                          v-model="bookingForm.endsAt"
                          type="datetime-local"
                          class="wh-input"
                        />
                      </div>
                      <div>
                        <label class="wh-label" for="booking-location">Địa điểm</label>
                        <input
                          id="booking-location"
                          v-model="bookingForm.location"
                          type="text"
                          class="wh-input"
                        />
                      </div>
                      <div>
                        <label class="wh-label" for="booking-coupon">Mã ưu đãi (nếu có)</label>
                        <input
                          id="booking-coupon"
                          v-model="bookingForm.couponCode"
                          type="text"
                          class="wh-input"
                        />
                      </div>
                      <div class="flex flex-wrap gap-2 sm:col-span-2">
                        <UButton
                          type="submit"
                          color="primary"
                          icon="i-lucide-calendar-check"
                          :loading="bookingSubmitting"
                          :disabled="bookingSubmitting"
                        >
                          Chấp nhận báo giá &amp; đặt lịch
                        </UButton>
                        <UButton
                          type="button"
                          color="neutral"
                          variant="ghost"
                          @click="bookingQuote = null"
                        >
                          Huỷ
                        </UButton>
                      </div>
                    </form>
                  </div>
                </article>
              </div>
            </PlanningState>
          </div>
        </section>
      </div>

      <!-- Messages -->
      <section aria-labelledby="tin-nhan-heading" class="mt-14">
        <h2 id="tin-nhan-heading" class="text-2xl font-bold">Tin nhắn với nhà cung cấp</h2>
        <p class="mt-1 text-(--wh-text-muted)">
          Mỗi yêu cầu báo giá mở một cuộc trò chuyện riêng với từng nhà cung cấp.
        </p>
        <div class="mt-5">
          <MarketplaceMessageThreads perspective="couple" />
        </div>
      </section>

      <!-- Coupon checker -->
      <section
        aria-labelledby="kiem-tra-ma-heading"
        class="mt-14 rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5 sm:p-6"
      >
        <h2 id="kiem-tra-ma-heading" class="text-2xl font-bold">Kiểm tra mã ưu đãi</h2>
        <p class="mt-1 text-(--wh-text-muted)">
          Nhập mã và thông tin đơn dự kiến để biết mã còn dùng được không và
          được giảm bao nhiêu.
        </p>
        <form
          class="mt-5 grid gap-3 sm:grid-cols-2 lg:grid-cols-3"
          @submit.prevent="checkCoupon"
        >
          <div>
            <label class="wh-label" for="coupon-code">Mã ưu đãi *</label>
            <input id="coupon-code" v-model="couponForm.code" type="text" class="wh-input" placeholder="Ví dụ: CUOI2026" />
          </div>
          <div>
            <label class="wh-label" for="coupon-amount">Giá trị đơn dự kiến (₫)</label>
            <input id="coupon-amount" v-model="couponForm.amountVnd" type="number" min="0" inputmode="numeric" class="wh-input" />
          </div>
          <div>
            <label class="wh-label" for="coupon-date">Ngày tổ chức</label>
            <input id="coupon-date" v-model="couponForm.eventDate" type="date" class="wh-input" />
          </div>
          <div>
            <label class="wh-label" for="coupon-category">Hạng mục</label>
            <select id="coupon-category" v-model="couponForm.category" class="wh-input">
              <option value="">Mọi hạng mục</option>
              <option
                v-for="category in categories.data.value ?? []"
                :key="category.code"
                :value="category.code"
              >
                {{ category.nameVi }}
              </option>
            </select>
          </div>
          <div>
            <label class="wh-label" for="coupon-province">Tỉnh / thành</label>
            <select id="coupon-province" v-model="couponForm.province" class="wh-input">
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
          <div class="flex items-end">
            <UButton type="submit" color="primary" :loading="checkingCoupon" :disabled="checkingCoupon">
              Kiểm tra mã
            </UButton>
          </div>
        </form>
        <UAlert
          v-if="couponError"
          class="mt-4"
          color="error"
          variant="soft"
          icon="i-lucide-circle-alert"
          :title="couponError"
          role="alert"
        />
        <UAlert
          v-else-if="couponResult"
          class="mt-4"
          :color="couponResult.valid ? 'success' : 'warning'"
          variant="soft"
          :icon="couponResult.valid ? 'i-lucide-circle-check' : 'i-lucide-circle-alert'"
          :title="
            couponResult.valid
              ? `Mã dùng được${couponResult.discountVnd ? ` — giảm ${formatMoney(couponResult.discountVnd)}` : ''}`
              : 'Mã không dùng được cho đơn này'
          "
          :description="couponResult.reason ?? undefined"
        />
      </section>
    </template>
  </div>
</template>
