<script setup lang="ts">
import QRCode from 'qrcode';
import type {
  BookingContract,
  BookingDetail,
  CancelRequestResult,
  Dispute,
  OnsiteExtra,
  Receivable,
  VietQrInfo,
} from '~/types/booking';

// Booking detail (GĐ3): status timeline, hold countdown, e-contract
// with OTP signing, payment schedule with per-receivable VietQR,
// cancel / reschedule requests, disputes, onsite extras and review.
// Money goes straight from the couple to the vendor — the platform
// never holds it; refund tiers etc. are assumed defaults until the
// business decides and are labelled as such.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Chi tiết đặt lịch', robots: 'noindex' });

const route = useRoute();
const toast = useToast();
const auth = useAuthStore();
const bookingApi = useBookingApi();
const bookingId = computed(() => String(route.params.id ?? ''));

const booking = ref<BookingDetail | null>(null);
const loading = ref(true);
const error = ref<unknown>(null);
const busy = ref<string | null>(null);

const isTerminal = computed(() => isTerminalBooking(booking.value?.status));
const canAccept = computed(() => booking.value?.status === 'in_progress');
const canReview = computed(() => booking.value?.status === 'completed');

async function load() {
  loading.value = true;
  error.value = null;
  try {
    booking.value = await bookingApi.getBooking(bookingId.value);
    await Promise.all([loadContract(), loadSchedule(), loadDisputes()]);
  } catch (err) {
    error.value = err;
    booking.value = null;
  } finally {
    loading.value = false;
  }
}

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

async function reloadBooking() {
  try {
    booking.value = await bookingApi.getBooking(bookingId.value);
  } catch {
    // Keep the current view; the next explicit load surfaces the error.
  }
}

// --- Hold countdown (live ticking) -------------------------------------------
const nowMs = ref(Date.now());
let tickTimer: ReturnType<typeof setInterval> | null = null;
onMounted(() => {
  tickTimer = setInterval(() => {
    nowMs.value = Date.now();
  }, 1000);
  load();
});
onBeforeUnmount(() => {
  if (tickTimer) clearInterval(tickTimer);
});

const holdRemainingSeconds = computed(() =>
  remainingSecondsUntil(booking.value?.holdExpiresAt, nowMs.value),
);
const holdActive = computed(
  () =>
    Boolean(booking.value?.holdExpiresAt) &&
    (holdRemainingSeconds.value ?? 0) > 0 &&
    !isTerminal.value,
);

async function extendHold() {
  const holdId = booking.value?.holdId;
  if (!holdId) return;
  const ok = await runAction(
    'hold-extend',
    () => bookingApi.extendHold(holdId),
    'Đã gia hạn giữ lịch',
    'Gia hạn giữ lịch không thành công.',
  );
  if (ok) await reloadBooking();
}

async function releaseHold() {
  const holdId = booking.value?.holdId;
  if (!holdId) return;
  const ok = await runAction(
    'hold-release',
    () => bookingApi.releaseHold(holdId),
    'Đã nhả lịch đang giữ',
    'Nhả lịch không thành công.',
  );
  if (ok) await reloadBooking();
}

async function acceptBooking() {
  const ok = await runAction(
    'accept',
    () => bookingApi.acceptBooking(bookingId.value),
    'Đã chấp nhận hoàn thành dịch vụ',
    'Chấp nhận hoàn thành không thành công.',
  );
  if (ok) await load();
}

// --- Contract + OTP signing ----------------------------------------------------
const contract = ref<BookingContract | null>(null);
const contractLoading = ref(false);
const contractError = ref<unknown>(null);
const otpForm = reactive({ otp: '', signerName: '', agree: false });
const otpHint = ref<string | null>(null);
const otpExpiresAt = ref<string | null>(null);

async function loadContract() {
  const summary = booking.value?.contract;
  contract.value = null;
  contractError.value = null;
  if (!summary?.id) return;
  contractLoading.value = true;
  try {
    contract.value = await bookingApi.getContract(summary.id);
  } catch (err) {
    contractError.value = err;
  } finally {
    contractLoading.value = false;
  }
}

async function requestOtp() {
  if (!contract.value?.id) return;
  busy.value = 'otp';
  try {
    const result = await bookingApi.requestContractOtp(contract.value.id);
    otpExpiresAt.value = result?.expiresAt ?? null;
    otpHint.value = result?.devOtp
      ? `Mã dev (chỉ hiện ở môi trường thử nghiệm): ${result.devOtp}`
      : null;
    if (result?.devOtp) otpForm.otp = result.devOtp;
    toast.add({
      title: 'Đã gửi mã OTP',
      description: 'Nhập mã OTP để ký hợp đồng điện tử.',
      color: 'success',
    });
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Gửi mã OTP không thành công.'),
      color: 'error',
    });
  } finally {
    busy.value = null;
  }
}

async function signContract() {
  if (!contract.value?.id) return;
  if (!otpForm.signerName.trim() || !otpForm.otp.trim()) {
    toast.add({
      title: 'Hãy nhập họ tên người ký và mã OTP',
      color: 'warning',
    });
    return;
  }
  if (!otpForm.agree) {
    toast.add({
      title: 'Hãy tích xác nhận đã đọc và đồng ý với hợp đồng',
      color: 'warning',
    });
    return;
  }
  const ok = await runAction(
    'sign',
    () =>
      bookingApi.signContract(contract.value!.id, {
        otp: otpForm.otp.trim(),
        signerName: otpForm.signerName.trim(),
        agree: true,
      }),
    'Đã ký hợp đồng điện tử',
    'Ký hợp đồng không thành công.',
  );
  if (ok) {
    otpForm.otp = '';
    otpHint.value = null;
    await load();
  }
}

watch(
  () => auth.user?.displayName,
  (name) => {
    if (name && !otpForm.signerName) otpForm.signerName = name;
  },
  { immediate: true },
);

// --- Payment schedule + VietQR ---------------------------------------------------
const receivables = ref<Receivable[]>([]);
const scheduleLoading = ref(false);
const scheduleError = ref<unknown>(null);
const vietQrByReceivable = ref<Record<string, VietQrInfo>>({});
const qrImageByReceivable = ref<Record<string, string>>({});
const qrLoadingId = ref<string | null>(null);
const qrErrorByReceivable = ref<Record<string, string>>({});

async function loadSchedule() {
  scheduleLoading.value = true;
  scheduleError.value = null;
  try {
    const payload = await bookingApi.paymentSchedule(bookingId.value);
    receivables.value = payload?.items ?? [];
  } catch (err) {
    // A booking without a schedule yet is an empty state, not a failure
    // of the whole page.
    if (isNotFound(err)) {
      receivables.value = [];
    } else {
      scheduleError.value = err;
    }
  } finally {
    scheduleLoading.value = false;
  }
}

function receivableRemaining(item: Receivable): number | null {
  if (item.amountVnd === null || item.amountVnd === undefined) return null;
  return Math.max(0, item.amountVnd - (item.paidVnd ?? 0));
}

function isReceivablePaid(item: Receivable): boolean {
  const remaining = receivableRemaining(item);
  return item.status === 'paid' || (remaining !== null && remaining === 0);
}

async function toggleVietQr(item: Receivable) {
  if (vietQrByReceivable.value[item.id]) {
    const next = { ...vietQrByReceivable.value };
    delete next[item.id];
    vietQrByReceivable.value = next;
    return;
  }
  qrLoadingId.value = item.id;
  qrErrorByReceivable.value = { ...qrErrorByReceivable.value, [item.id]: '' };
  try {
    const info = await bookingApi.receivableVietQr(item.id);
    vietQrByReceivable.value = { ...vietQrByReceivable.value, [item.id]: info };
    if (info?.payload) {
      qrImageByReceivable.value = {
        ...qrImageByReceivable.value,
        [item.id]: await QRCode.toDataURL(info.payload, {
          width: 260,
          margin: 2,
        }),
      };
    }
  } catch (err) {
    qrErrorByReceivable.value = {
      ...qrErrorByReceivable.value,
      [item.id]: errorMessage(err, 'Không tạo được mã VietQR cho khoản này.'),
    };
  } finally {
    qrLoadingId.value = null;
  }
}

async function copyText(text: string, label: string) {
  const ok = await copyToClipboard(text);
  toast.add({
    title: ok ? `Đã sao chép ${label}` : `Không sao chép được ${label}`,
    color: ok ? 'success' : 'error',
  });
}

// --- Cancel request ---------------------------------------------------------------
const cancelForm = reactive({
  reason: '',
  incurredCostsVnd: '' as string | number,
  evidenceNote: '',
});
const cancelResult = ref<CancelRequestResult | null>(null);
const decideMode = ref<'refund' | 'credit'>('refund');

async function submitCancelRequest() {
  if (!cancelForm.reason.trim()) {
    toast.add({ title: 'Hãy nhập lý do hủy', color: 'warning' });
    return;
  }
  busy.value = 'cancel';
  try {
    cancelResult.value = await bookingApi.cancelRequest(bookingId.value, {
      reason: cancelForm.reason.trim(),
      incurredCostsVnd: optionalNumber(cancelForm.incurredCostsVnd),
      evidenceNote: optionalText(cancelForm.evidenceNote),
    });
    toast.add({ title: 'Đã gửi yêu cầu hủy', color: 'success' });
    await reloadBooking();
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Gửi yêu cầu hủy không thành công.'),
      color: 'error',
    });
  } finally {
    busy.value = null;
  }
}

async function decideCancel(decision: 'approve' | 'reject') {
  if (!cancelResult.value?.id) return;
  const ok = await runAction(
    `decide-${decision}`,
    () =>
      bookingApi.decideChangeRequest(bookingId.value, cancelResult.value!.id, {
        decision,
        mode: decideMode.value,
      }),
    decision === 'approve' ? 'Đã duyệt yêu cầu thay đổi' : 'Đã từ chối yêu cầu thay đổi',
    'Xử lý yêu cầu thay đổi không thành công.',
  );
  if (ok) await load();
}

// --- Reschedule request -------------------------------------------------------------
const rescheduleForm = reactive({ newStartsAt: '', newEndsAt: '', reason: '' });
const rescheduleDone = ref(false);

async function submitReschedule() {
  const newStartsAt = fromDateTimeInput(rescheduleForm.newStartsAt);
  const newEndsAt = fromDateTimeInput(rescheduleForm.newEndsAt);
  if (!newStartsAt || !newEndsAt || !rescheduleForm.reason.trim()) {
    toast.add({
      title: 'Hãy nhập thời gian mới và lý do dời lịch',
      color: 'warning',
    });
    return;
  }
  const ok = await runAction(
    'reschedule',
    () =>
      bookingApi.rescheduleRequest(bookingId.value, {
        newStartsAt,
        newEndsAt,
        reason: rescheduleForm.reason.trim(),
      }),
    'Đã gửi yêu cầu dời lịch',
    'Gửi yêu cầu dời lịch không thành công.',
  );
  if (ok) {
    rescheduleDone.value = true;
    await reloadBooking();
  }
}

// --- Disputes -------------------------------------------------------------------------
const disputes = ref<Dispute[]>([]);
const disputesError = ref<unknown>(null);
const disputeForm = reactive({ title: '', description: '', evidenceUrls: '' });

async function loadDisputes() {
  disputesError.value = null;
  try {
    disputes.value = bookingList(await bookingApi.listDisputes(bookingId.value));
  } catch (err) {
    if (isNotFound(err)) {
      disputes.value = [];
    } else {
      disputesError.value = err;
    }
  }
}

async function submitDispute() {
  if (!disputeForm.title.trim() || !disputeForm.description.trim()) {
    toast.add({
      title: 'Hãy nhập tiêu đề và mô tả tranh chấp',
      color: 'warning',
    });
    return;
  }
  const ok = await runAction(
    'dispute',
    () =>
      bookingApi.createDispute(bookingId.value, {
        title: disputeForm.title.trim(),
        description: disputeForm.description.trim(),
        evidenceUrls: splitList(disputeForm.evidenceUrls),
      }),
    'Đã mở tranh chấp',
    'Mở tranh chấp không thành công.',
  );
  if (ok) {
    disputeForm.title = '';
    disputeForm.description = '';
    disputeForm.evidenceUrls = '';
    await load();
  }
}

// --- Onsite extras -----------------------------------------------------------------------
const extraForm = reactive({
  name: '',
  quantity: 1 as string | number,
  unitPriceVnd: '' as string | number,
});
const localExtras = ref<OnsiteExtra[]>([]);
const extras = computed<OnsiteExtra[]>(() => [
  ...(booking.value?.onsiteExtras ?? []),
  ...localExtras.value.filter(
    (extra) =>
      !(booking.value?.onsiteExtras ?? []).some((item) => item.id === extra.id),
  ),
]);

async function submitExtra() {
  const quantity = optionalNumber(extraForm.quantity);
  const unitPriceVnd = optionalNumber(extraForm.unitPriceVnd);
  if (!extraForm.name.trim() || !quantity || unitPriceVnd === undefined) {
    toast.add({
      title: 'Hãy nhập tên, số lượng và đơn giá phát sinh',
      color: 'warning',
    });
    return;
  }
  busy.value = 'extra';
  try {
    const created = await bookingApi.createOnsiteExtra(bookingId.value, {
      name: extraForm.name.trim(),
      quantity,
      unitPriceVnd,
    });
    if (created?.id) localExtras.value = [...localExtras.value, created];
    extraForm.name = '';
    extraForm.quantity = 1;
    extraForm.unitPriceVnd = '';
    toast.add({ title: 'Đã ghi nhận phát sinh tại chỗ', color: 'success' });
    await reloadBooking();
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Thêm phát sinh không thành công.'),
      color: 'error',
    });
  } finally {
    busy.value = null;
  }
}

async function confirmExtra(extra: OnsiteExtra) {
  const ok = await runAction(
    `extra-${extra.id}`,
    () => bookingApi.confirmOnsiteExtra(bookingId.value, extra.id),
    'Đã xác nhận phát sinh',
    'Xác nhận phát sinh không thành công.',
  );
  if (ok) {
    localExtras.value = localExtras.value.map((item) =>
      item.id === extra.id ? { ...item, status: 'confirmed' } : item,
    );
    await reloadBooking();
  }
}

// --- Review ---------------------------------------------------------------------------------
const reviewForm = reactive({ rating: 5, body: '' });
const reviewDone = ref(false);

async function submitReview() {
  if (!reviewForm.body.trim()) {
    toast.add({ title: 'Hãy viết nội dung đánh giá', color: 'warning' });
    return;
  }
  const ok = await runAction(
    'review',
    () =>
      bookingApi.reviewBooking(bookingId.value, {
        rating: reviewForm.rating,
        body: reviewForm.body.trim(),
      }),
    'Đã gửi đánh giá',
    'Gửi đánh giá không thành công.',
  );
  if (ok) reviewDone.value = true;
}
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6">
    <nav aria-label="Đường dẫn" class="text-sm text-(--wh-text-muted)">
      <NuxtLink to="/dat-lich" class="hover:text-(--wh-brand)">Đặt lịch</NuxtLink>
      <span aria-hidden="true"> / </span>
      <span aria-current="page">Chi tiết</span>
    </nav>

    <div class="mt-6">
      <PlanningState
        :loading="loading"
        :error="error"
        error-fallback="Không tải được chi tiết đặt lịch."
        @retry="load"
      >
        <template v-if="booking">
          <div class="flex flex-wrap items-center gap-3">
            <h1 class="text-3xl font-bold">
              {{ booking.vendorName ?? 'Đặt lịch dịch vụ' }}
            </h1>
            <UBadge :color="bookingStatusColor(booking.status)" variant="soft" size="lg">
              {{ bookingStatusLabel(booking.status) }}
            </UBadge>
            <UButton
              v-if="canAccept"
              class="ml-auto"
              color="primary"
              icon="i-lucide-circle-check"
              :loading="busy === 'accept'"
              :disabled="busy !== null"
              @click="acceptBooking"
            >
              Chấp nhận hoàn thành dịch vụ
            </UButton>
          </div>
          <p class="mt-2 text-(--wh-text-muted)">
            <template v-if="booking.startsAt">
              {{ formatDateTime(booking.startsAt) }}
              <template v-if="booking.endsAt">
                – {{ formatDateTime(booking.endsAt) }}
              </template>
            </template>
            <template v-if="booking.location"> · {{ booking.location }}</template>
          </p>

          <UAlert
            v-if="holdActive"
            class="mt-5"
            color="warning"
            variant="soft"
            icon="i-lucide-timer"
            :title="`Lịch đang được giữ — còn ${countdownText(holdRemainingSeconds)}`"
            :description="`Hết hạn giữ lịch lúc ${formatDateTime(booking.holdExpiresAt)}. Thời gian giữ lịch là ${ASSUMED_DEFAULTS_LABEL}.`"
          >
            <template v-if="booking.holdId" #actions>
              <UButton
                size="sm"
                color="warning"
                :loading="busy === 'hold-extend'"
                :disabled="busy !== null"
                @click="extendHold"
              >
                Gia hạn giữ lịch
              </UButton>
              <UButton
                size="sm"
                color="neutral"
                variant="outline"
                :loading="busy === 'hold-release'"
                :disabled="busy !== null"
                @click="releaseHold"
              >
                Nhả lịch
              </UButton>
            </template>
          </UAlert>

          <div class="mt-8 grid items-start gap-6 lg:grid-cols-5">
            <div class="space-y-6 lg:col-span-3">
              <!-- Items -->
              <section
                aria-labelledby="hang-muc-heading"
                class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
              >
                <h2 id="hang-muc-heading" class="text-xl font-bold">Hạng mục dịch vụ</h2>
                <div v-if="(booking.items?.length ?? 0) > 0" class="mt-4 overflow-x-auto">
                  <table class="wh-table min-w-[520px]">
                    <thead>
                      <tr>
                        <th scope="col">Hạng mục</th>
                        <th scope="col">Thời gian</th>
                        <th scope="col" class="num">Số lượng</th>
                        <th scope="col" class="num">Đơn giá</th>
                        <th scope="col" class="num">Thành tiền</th>
                      </tr>
                    </thead>
                    <tbody>
                      <tr v-for="(item, index) in booking.items" :key="item.id ?? index">
                        <td>
                          {{ item.name ?? 'Hạng mục' }}
                          <span v-if="item.location" class="block text-xs text-(--wh-text-muted)">
                            {{ item.location }}
                          </span>
                        </td>
                        <td class="whitespace-nowrap">
                          <template v-if="item.startsAt">
                            {{ formatDateTime(item.startsAt) }}
                            <template v-if="item.endsAt">
                              – {{ formatTime(item.endsAt) }}
                            </template>
                          </template>
                          <span v-else class="text-(--wh-text-muted)">Theo lịch chung</span>
                        </td>
                        <td class="num">{{ item.quantity ?? 1 }}</td>
                        <td class="num">{{ formatMoney(item.unitPriceVnd) }}</td>
                        <td class="num">
                          {{
                            formatMoney(
                              item.unitPriceVnd != null
                                ? item.unitPriceVnd * (item.quantity ?? 1)
                                : null,
                            )
                          }}
                        </td>
                      </tr>
                    </tbody>
                  </table>
                </div>
                <p v-else class="mt-2 text-sm text-(--wh-text-muted)">
                  Đặt lịch chưa kèm chi tiết hạng mục.
                </p>
                <dl class="mt-4 grid gap-2 text-sm sm:grid-cols-3">
                  <div>
                    <dt class="text-(--wh-text-muted)">Tổng cộng</dt>
                    <dd class="text-lg font-bold text-(--wh-brand)">
                      {{ formatMoney(booking.paymentsSummary?.totalVnd ?? booking.totalVnd) }}
                    </dd>
                  </div>
                  <div>
                    <dt class="text-(--wh-text-muted)">Đã thanh toán</dt>
                    <dd class="text-lg font-semibold">
                      {{ formatMoney(booking.paymentsSummary?.paidVnd ?? booking.paidVnd ?? 0) }}
                    </dd>
                  </div>
                  <div>
                    <dt class="text-(--wh-text-muted)">Còn lại</dt>
                    <dd class="text-lg font-semibold">
                      {{ formatMoney(booking.paymentsSummary?.remainingVnd) }}
                    </dd>
                  </div>
                </dl>
              </section>

              <!-- Contract -->
              <section
                aria-labelledby="hop-dong-heading"
                class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
              >
                <div class="flex flex-wrap items-center gap-2">
                  <h2 id="hop-dong-heading" class="text-xl font-bold">Hợp đồng điện tử</h2>
                  <UBadge v-if="contract" color="primary" variant="soft">
                    {{ bookingSideStatusLabel(contract.status) }}
                  </UBadge>
                  <UBadge v-if="contract?.version" color="neutral" variant="soft">
                    Bản {{ contract.version }}
                  </UBadge>
                </div>
                <div class="mt-3">
                  <PlanningState
                    :loading="contractLoading"
                    :error="contractError"
                    error-fallback="Không tải được hợp đồng."
                    @retry="loadContract"
                  >
                    <template v-if="contract">
                      <div
                        v-if="contract.body"
                        class="max-h-96 overflow-y-auto rounded-xl bg-(--wh-surface-muted) p-4 text-sm whitespace-pre-line"
                      >
                        {{ contract.body }}
                      </div>
                      <p v-else class="text-sm text-(--wh-text-muted)">
                        Hợp đồng chưa có nội dung hiển thị.
                      </p>
                      <p v-if="contract.bodyHash" class="mt-2 text-xs break-all text-(--wh-text-muted)">
                        Mã băm nội dung (bodyHash): {{ contract.bodyHash }}
                      </p>
                      <h3 class="mt-4 font-semibold">Chữ ký</h3>
                      <ul v-if="(contract.signatures?.length ?? 0) > 0" class="mt-2 space-y-1 text-sm">
                        <li
                          v-for="(signature, index) in contract.signatures"
                          :key="index"
                          class="flex flex-wrap gap-x-2"
                        >
                          <span class="font-medium">{{ signature.signerName ?? 'Người ký' }}</span>
                          <span v-if="signature.role" class="text-(--wh-text-muted)">
                            ({{ signature.role }})
                          </span>
                          <span class="text-(--wh-text-muted)">
                            · {{ formatDateTime(signature.signedAt) }}
                          </span>
                        </li>
                      </ul>
                      <p v-else class="mt-1 text-sm text-(--wh-text-muted)">
                        Chưa có chữ ký nào.
                      </p>

                      <form class="mt-5 space-y-3" @submit.prevent="signContract">
                        <div class="grid gap-3 sm:grid-cols-2">
                          <div>
                            <label class="wh-label" for="signer-name">Họ tên người ký *</label>
                            <input
                              id="signer-name"
                              v-model="otpForm.signerName"
                              type="text"
                              class="wh-input"
                              autocomplete="name"
                            />
                          </div>
                          <div>
                            <label class="wh-label" for="sign-otp">Mã OTP *</label>
                            <div class="flex gap-2">
                              <input
                                id="sign-otp"
                                v-model="otpForm.otp"
                                type="text"
                                inputmode="numeric"
                                class="wh-input"
                                placeholder="Nhập mã OTP"
                              />
                              <UButton
                                type="button"
                                color="neutral"
                                variant="outline"
                                class="shrink-0"
                                :loading="busy === 'otp'"
                                :disabled="busy !== null"
                                @click="requestOtp"
                              >
                                Gửi mã OTP
                              </UButton>
                            </div>
                          </div>
                        </div>
                        <p v-if="otpHint" class="text-sm text-(--wh-accent)">{{ otpHint }}</p>
                        <p v-if="otpExpiresAt" class="text-sm text-(--wh-text-muted)">
                          Mã OTP hết hạn lúc {{ formatDateTime(otpExpiresAt) }}.
                        </p>
                        <label class="flex items-start gap-2 text-sm">
                          <input v-model="otpForm.agree" type="checkbox" class="mt-0.5" />
                          <span>
                            Tôi đã đọc và đồng ý với toàn bộ nội dung hợp đồng ở trên.
                          </span>
                        </label>
                        <UButton
                          type="submit"
                          color="primary"
                          icon="i-lucide-pen-line"
                          :loading="busy === 'sign'"
                          :disabled="busy !== null"
                        >
                          Ký hợp đồng
                        </UButton>
                      </form>
                    </template>
                    <p v-else class="text-sm text-(--wh-text-muted)">
                      Nhà cung cấp chưa tạo hợp đồng cho đặt lịch này. Khi hợp
                      đồng được tạo, nội dung và form ký OTP sẽ hiện ở đây.
                    </p>
                  </PlanningState>
                </div>
              </section>

              <!-- Payment schedule -->
              <section
                aria-labelledby="lich-thanh-toan-heading"
                class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
              >
                <h2 id="lich-thanh-toan-heading" class="text-xl font-bold">
                  Lịch thanh toán
                </h2>
                <p class="mt-1 text-sm text-(--wh-text-muted)">
                  {{ MONEY_MODEL_NOTE }} Quét mã VietQR của từng khoản để
                  chuyển đúng số tiền và nội dung đối soát. Tỉ lệ đặt cọc
                  trong lịch này là {{ ASSUMED_DEFAULTS_LABEL }}.
                </p>
                <UAlert
                  class="mt-3"
                  color="warning"
                  variant="soft"
                  icon="i-lucide-shield-alert"
                  title="Không xác nhận thanh toán bằng ảnh chụp màn hình"
                  description="Khoản thanh toán chỉ được ghi nhận khi tiền vào tài khoản nhà cung cấp và khớp mã đối soát. Ảnh chụp màn hình chuyển khoản không phải bằng chứng thanh toán."
                />
                <div class="mt-4">
                  <PlanningState
                    :loading="scheduleLoading"
                    :error="scheduleError"
                    :empty="receivables.length === 0"
                    empty-text="Chưa có lịch thanh toán cho đặt lịch này."
                    error-fallback="Không tải được lịch thanh toán."
                    @retry="loadSchedule"
                  >
                    <ul class="space-y-3">
                      <li
                        v-for="item in receivables"
                        :key="item.id"
                        class="rounded-xl border border-(--wh-border) p-4"
                      >
                        <div class="flex flex-wrap items-center gap-2">
                          <span class="font-semibold">
                            {{ item.label ?? receivableKindLabel(item.kind) }}
                          </span>
                          <UBadge color="neutral" variant="soft">
                            {{ receivableKindLabel(item.kind) }}
                          </UBadge>
                          <UBadge
                            :color="isReceivablePaid(item) ? 'success' : 'warning'"
                            variant="soft"
                          >
                            {{ bookingSideStatusLabel(item.status) }}
                          </UBadge>
                          <span class="ml-auto font-bold text-(--wh-brand)">
                            {{ formatMoney(item.amountVnd) }}
                          </span>
                        </div>
                        <p class="mt-1 text-sm text-(--wh-text-muted)">
                          Đã trả {{ formatMoney(item.paidVnd ?? 0) }}
                          <template v-if="receivableRemaining(item) !== null">
                            · còn lại {{ formatMoney(receivableRemaining(item)) }}
                          </template>
                          <template v-if="item.dueAt">
                            · hạn {{ formatDateTime(item.dueAt) }}
                          </template>
                          <template v-if="item.reconciliationCode">
                            · mã đối soát {{ item.reconciliationCode }}
                          </template>
                        </p>
                        <UButton
                          v-if="!isReceivablePaid(item)"
                          class="mt-3"
                          size="sm"
                          color="primary"
                          variant="soft"
                          icon="i-lucide-qr-code"
                          :loading="qrLoadingId === item.id"
                          :disabled="qrLoadingId !== null"
                          @click="toggleVietQr(item)"
                        >
                          {{ vietQrByReceivable[item.id] ? 'Ẩn mã VietQR' : 'Hiện mã VietQR để chuyển khoản' }}
                        </UButton>
                        <UAlert
                          v-if="qrErrorByReceivable[item.id]"
                          class="mt-3"
                          color="error"
                          variant="soft"
                          icon="i-lucide-circle-alert"
                          :title="qrErrorByReceivable[item.id]"
                          role="alert"
                        />
                        <div
                          v-if="vietQrByReceivable[item.id]"
                          class="mt-4 flex flex-wrap gap-5"
                        >
                          <img
                            v-if="qrImageByReceivable[item.id]"
                            :src="qrImageByReceivable[item.id]"
                            :alt="`Mã VietQR thanh toán ${item.label ?? receivableKindLabel(item.kind)}`"
                            class="size-52 rounded-xl border border-(--wh-border) bg-white p-2"
                          />
                          <dl class="min-w-56 flex-1 space-y-2 text-sm">
                            <div>
                              <dt class="text-(--wh-text-muted)">Số tiền</dt>
                              <dd class="flex items-center gap-2 font-semibold">
                                {{ formatMoney(vietQrByReceivable[item.id]?.amountVnd ?? receivableRemaining(item)) }}
                                <UButton
                                  size="xs"
                                  color="neutral"
                                  variant="ghost"
                                  icon="i-lucide-copy"
                                  @click="
                                    copyText(
                                      String(vietQrByReceivable[item.id]?.amountVnd ?? receivableRemaining(item) ?? ''),
                                      'số tiền',
                                    )
                                  "
                                >
                                  Sao chép
                                </UButton>
                              </dd>
                            </div>
                            <div v-if="vietQrByReceivable[item.id]?.reconciliationCode">
                              <dt class="text-(--wh-text-muted)">
                                Nội dung chuyển khoản (mã đối soát) — giữ nguyên, không sửa
                              </dt>
                              <dd class="flex items-center gap-2 font-mono font-semibold break-all">
                                {{ vietQrByReceivable[item.id]?.reconciliationCode }}
                                <UButton
                                  size="xs"
                                  color="neutral"
                                  variant="ghost"
                                  icon="i-lucide-copy"
                                  @click="
                                    copyText(
                                      vietQrByReceivable[item.id]?.reconciliationCode ?? '',
                                      'mã đối soát',
                                    )
                                  "
                                >
                                  Sao chép
                                </UButton>
                              </dd>
                            </div>
                            <div v-if="vietQrByReceivable[item.id]?.bankAccountNo">
                              <dt class="text-(--wh-text-muted)">Số tài khoản nhà cung cấp</dt>
                              <dd class="flex items-center gap-2 font-semibold">
                                {{ vietQrByReceivable[item.id]?.bankAccountNo }}
                                <UButton
                                  size="xs"
                                  color="neutral"
                                  variant="ghost"
                                  icon="i-lucide-copy"
                                  @click="
                                    copyText(
                                      vietQrByReceivable[item.id]?.bankAccountNo ?? '',
                                      'số tài khoản',
                                    )
                                  "
                                >
                                  Sao chép
                                </UButton>
                              </dd>
                            </div>
                            <div v-if="vietQrByReceivable[item.id]?.bankAccountName">
                              <dt class="text-(--wh-text-muted)">Chủ tài khoản</dt>
                              <dd class="font-semibold">
                                {{ vietQrByReceivable[item.id]?.bankAccountName }}
                              </dd>
                            </div>
                            <div v-if="vietQrByReceivable[item.id]?.bankBin">
                              <dt class="text-(--wh-text-muted)">Mã ngân hàng (BIN)</dt>
                              <dd class="font-semibold">
                                {{ vietQrByReceivable[item.id]?.bankBin }}
                              </dd>
                            </div>
                          </dl>
                        </div>
                      </li>
                    </ul>
                  </PlanningState>
                </div>
              </section>

              <!-- Onsite extras -->
              <section
                aria-labelledby="phat-sinh-heading"
                class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
              >
                <h2 id="phat-sinh-heading" class="text-xl font-bold">
                  Phát sinh tại chỗ
                </h2>
                <ul v-if="extras.length > 0" class="mt-3 space-y-2 text-sm">
                  <li
                    v-for="extra in extras"
                    :key="extra.id"
                    class="flex flex-wrap items-center gap-2 rounded-xl bg-(--wh-surface-muted) px-3 py-2"
                  >
                    <span class="min-w-0 flex-1 font-medium">
                      {{ extra.name ?? 'Phát sinh' }}
                      <span class="text-(--wh-text-muted)">
                        × {{ extra.quantity ?? 1 }} · {{ formatMoney(extra.unitPriceVnd) }}
                      </span>
                    </span>
                    <UBadge color="neutral" variant="soft">
                      {{ bookingSideStatusLabel(extra.status) }}
                    </UBadge>
                    <UButton
                      v-if="extra.status !== 'confirmed'"
                      size="xs"
                      color="primary"
                      variant="soft"
                      :loading="busy === `extra-${extra.id}`"
                      :disabled="busy !== null"
                      @click="confirmExtra(extra)"
                    >
                      Xác nhận
                    </UButton>
                  </li>
                </ul>
                <p v-else class="mt-2 text-sm text-(--wh-text-muted)">
                  Chưa có phát sinh nào được ghi nhận.
                </p>
                <form
                  v-if="!isTerminal"
                  class="mt-4 grid gap-3 sm:grid-cols-4"
                  @submit.prevent="submitExtra"
                >
                  <div class="sm:col-span-2">
                    <label class="wh-label" for="extra-name">Tên phát sinh *</label>
                    <input id="extra-name" v-model="extraForm.name" type="text" class="wh-input" />
                  </div>
                  <div>
                    <label class="wh-label" for="extra-quantity">Số lượng *</label>
                    <input
                      id="extra-quantity"
                      v-model="extraForm.quantity"
                      type="number"
                      min="1"
                      class="wh-input"
                    />
                  </div>
                  <div>
                    <label class="wh-label" for="extra-price">Đơn giá (₫) *</label>
                    <input
                      id="extra-price"
                      v-model="extraForm.unitPriceVnd"
                      type="number"
                      min="0"
                      inputmode="numeric"
                      class="wh-input"
                    />
                  </div>
                  <div class="sm:col-span-4">
                    <UButton
                      type="submit"
                      color="neutral"
                      variant="outline"
                      icon="i-lucide-plus"
                      :loading="busy === 'extra'"
                      :disabled="busy !== null"
                    >
                      Thêm phát sinh
                    </UButton>
                  </div>
                </form>
              </section>

              <!-- Review -->
              <section
                v-if="canReview"
                aria-labelledby="danh-gia-heading"
                class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
              >
                <h2 id="danh-gia-heading" class="text-xl font-bold">
                  Đánh giá nhà cung cấp
                </h2>
                <UAlert
                  v-if="reviewDone"
                  class="mt-3"
                  color="success"
                  variant="soft"
                  icon="i-lucide-circle-check"
                  title="Cảm ơn bạn đã đánh giá"
                />
                <form v-else class="mt-3 space-y-3" @submit.prevent="submitReview">
                  <div>
                    <span class="wh-label">Mức đánh giá *</span>
                    <div class="flex gap-1" role="radiogroup" aria-label="Số sao">
                      <button
                        v-for="star in 5"
                        :key="star"
                        type="button"
                        class="rounded-lg p-1"
                        :aria-checked="reviewForm.rating === star"
                        role="radio"
                        :aria-label="`${star} sao`"
                        @click="reviewForm.rating = star"
                      >
                        <UIcon
                          name="i-lucide-star"
                          class="size-7"
                          :class="
                            star <= reviewForm.rating
                              ? 'fill-current text-(--wh-accent)'
                              : 'text-(--wh-border)'
                          "
                          aria-hidden="true"
                        />
                      </button>
                    </div>
                  </div>
                  <div>
                    <label class="wh-label" for="review-body">Nội dung đánh giá *</label>
                    <textarea
                      id="review-body"
                      v-model="reviewForm.body"
                      rows="4"
                      class="wh-input"
                      placeholder="Chia sẻ trải nghiệm của bạn với nhà cung cấp này…"
                    />
                  </div>
                  <UButton
                    type="submit"
                    color="primary"
                    :loading="busy === 'review'"
                    :disabled="busy !== null"
                  >
                    Gửi đánh giá
                  </UButton>
                </form>
              </section>
            </div>

            <div class="space-y-6 lg:col-span-2">
              <!-- History timeline -->
              <section
                aria-labelledby="lich-su-heading"
                class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
              >
                <h2 id="lich-su-heading" class="text-xl font-bold">Lịch sử trạng thái</h2>
                <ol v-if="(booking.history?.length ?? 0) > 0" class="mt-4 space-y-4">
                  <li
                    v-for="(entry, index) in booking.history"
                    :key="index"
                    class="relative border-l-2 border-(--wh-border) pl-4"
                  >
                    <span
                      class="absolute top-1.5 -left-[5px] size-2 rounded-full bg-(--wh-brand)"
                      aria-hidden="true"
                    />
                    <p class="font-medium">
                      <template v-if="entry.from">
                        {{ bookingStatusLabel(entry.from) }} →
                      </template>
                      {{ bookingStatusLabel(entry.to) }}
                    </p>
                    <p class="text-sm text-(--wh-text-muted)">
                      {{ formatDateTime(entry.at) }}
                      <template v-if="entry.by"> · {{ entry.by }}</template>
                    </p>
                    <p v-if="entry.reason" class="text-sm">{{ entry.reason }}</p>
                  </li>
                </ol>
                <p v-else class="mt-2 text-sm text-(--wh-text-muted)">
                  Chưa có lịch sử thay đổi trạng thái.
                  <template v-if="booking.createdAt">
                    Đặt lịch được tạo lúc {{ formatDateTime(booking.createdAt) }}.
                  </template>
                </p>
              </section>

              <!-- Reschedule -->
              <section
                v-if="!isTerminal"
                aria-labelledby="doi-lich-heading"
                class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
              >
                <h2 id="doi-lich-heading" class="text-xl font-bold">Yêu cầu dời lịch</h2>
                <UAlert
                  v-if="rescheduleDone"
                  class="mt-3"
                  color="success"
                  variant="soft"
                  icon="i-lucide-circle-check"
                  title="Đã gửi yêu cầu dời lịch"
                  description="Nhà cung cấp sẽ phản hồi yêu cầu của bạn."
                />
                <form class="mt-3 space-y-3" @submit.prevent="submitReschedule">
                  <div>
                    <label class="wh-label" for="reschedule-start">Bắt đầu mới *</label>
                    <input
                      id="reschedule-start"
                      v-model="rescheduleForm.newStartsAt"
                      type="datetime-local"
                      class="wh-input"
                    />
                  </div>
                  <div>
                    <label class="wh-label" for="reschedule-end">Kết thúc mới *</label>
                    <input
                      id="reschedule-end"
                      v-model="rescheduleForm.newEndsAt"
                      type="datetime-local"
                      class="wh-input"
                    />
                  </div>
                  <div>
                    <label class="wh-label" for="reschedule-reason">Lý do *</label>
                    <textarea
                      id="reschedule-reason"
                      v-model="rescheduleForm.reason"
                      rows="3"
                      class="wh-input"
                    />
                  </div>
                  <UButton
                    type="submit"
                    color="neutral"
                    variant="outline"
                    icon="i-lucide-calendar-clock"
                    :loading="busy === 'reschedule'"
                    :disabled="busy !== null"
                  >
                    Gửi yêu cầu dời lịch
                  </UButton>
                </form>
              </section>

              <!-- Cancel -->
              <section
                v-if="!isTerminal"
                aria-labelledby="huy-lich-heading"
                class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
              >
                <h2 id="huy-lich-heading" class="text-xl font-bold">Yêu cầu hủy đặt lịch</h2>
                <p class="mt-1 text-sm text-(--wh-text-muted)">
                  Mức hoàn tiền theo bậc hủy là {{ ASSUMED_DEFAULTS_LABEL }};
                  số tiền cuối cùng do hệ thống tính và nhà cung cấp xác nhận.
                  {{ MONEY_MODEL_NOTE }}
                </p>
                <form class="mt-3 space-y-3" @submit.prevent="submitCancelRequest">
                  <div>
                    <label class="wh-label" for="cancel-reason">Lý do hủy *</label>
                    <textarea
                      id="cancel-reason"
                      v-model="cancelForm.reason"
                      rows="3"
                      class="wh-input"
                    />
                  </div>
                  <div>
                    <label class="wh-label" for="cancel-costs">
                      Chi phí đã phát sinh (₫, nếu có)
                    </label>
                    <input
                      id="cancel-costs"
                      v-model="cancelForm.incurredCostsVnd"
                      type="number"
                      min="0"
                      inputmode="numeric"
                      class="wh-input"
                    />
                  </div>
                  <div>
                    <label class="wh-label" for="cancel-evidence">Ghi chú bằng chứng</label>
                    <input
                      id="cancel-evidence"
                      v-model="cancelForm.evidenceNote"
                      type="text"
                      class="wh-input"
                    />
                  </div>
                  <UButton
                    type="submit"
                    color="error"
                    variant="soft"
                    icon="i-lucide-calendar-x"
                    :loading="busy === 'cancel'"
                    :disabled="busy !== null"
                  >
                    Gửi yêu cầu hủy
                  </UButton>
                </form>

                <div
                  v-if="cancelResult"
                  class="mt-4 rounded-xl bg-(--wh-surface-muted) p-4 text-sm"
                >
                  <p class="flex flex-wrap items-center gap-2 font-semibold">
                    Kết quả tính hoàn tiền
                    <UBadge color="neutral" variant="soft">
                      {{ bookingSideStatusLabel(cancelResult.status) }}
                    </UBadge>
                  </p>
                  <dl class="mt-2 space-y-1">
                    <div class="flex justify-between gap-3">
                      <dt class="text-(--wh-text-muted)">Đã thanh toán</dt>
                      <dd class="font-medium">{{ formatMoney(cancelResult.paidVnd) }}</dd>
                    </div>
                    <div class="flex justify-between gap-3">
                      <dt class="text-(--wh-text-muted)">
                        Bậc hoàn ({{ ASSUMED_DEFAULTS_LABEL }})
                      </dt>
                      <dd class="font-medium">
                        {{ cancelResult.tierPercent != null ? `${cancelResult.tierPercent}%` : '—' }}
                      </dd>
                    </div>
                    <div class="flex justify-between gap-3">
                      <dt class="text-(--wh-text-muted)">Hoàn tiền dự kiến</dt>
                      <dd class="font-semibold text-(--wh-brand)">
                        {{ formatMoney(cancelResult.refundVnd) }}
                      </dd>
                    </div>
                    <div class="flex justify-between gap-3">
                      <dt class="text-(--wh-text-muted)">Tín dụng (credit) dự kiến</dt>
                      <dd class="font-medium">{{ formatMoney(cancelResult.creditVnd) }}</dd>
                    </div>
                  </dl>
                  <div class="mt-3">
                    <label class="wh-label" for="decide-mode">Hình thức xử lý khi duyệt</label>
                    <select id="decide-mode" v-model="decideMode" class="wh-input">
                      <option value="refund">Hoàn tiền</option>
                      <option value="credit">Chuyển thành tín dụng (credit)</option>
                    </select>
                  </div>
                  <div class="mt-3 flex flex-wrap gap-2">
                    <UButton
                      size="sm"
                      color="primary"
                      :loading="busy === 'decide-approve'"
                      :disabled="busy !== null"
                      @click="decideCancel('approve')"
                    >
                      Duyệt yêu cầu
                    </UButton>
                    <UButton
                      size="sm"
                      color="neutral"
                      variant="outline"
                      :loading="busy === 'decide-reject'"
                      :disabled="busy !== null"
                      @click="decideCancel('reject')"
                    >
                      Từ chối
                    </UButton>
                  </div>
                  <p class="mt-2 text-xs text-(--wh-text-muted)">
                    Nút duyệt/từ chối dành cho bên có quyền xử lý yêu cầu;
                    hệ thống sẽ kiểm tra quyền của bạn.
                  </p>
                </div>
              </section>

              <!-- Disputes -->
              <section
                aria-labelledby="tranh-chap-heading"
                class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
              >
                <h2 id="tranh-chap-heading" class="text-xl font-bold">Tranh chấp</h2>
                <UAlert
                  v-if="disputesError"
                  class="mt-3"
                  color="error"
                  variant="soft"
                  icon="i-lucide-circle-alert"
                  :title="errorMessage(disputesError, 'Không tải được tranh chấp.')"
                  role="alert"
                />
                <ul v-else-if="disputes.length > 0" class="mt-3 space-y-2 text-sm">
                  <li
                    v-for="dispute in disputes"
                    :key="dispute.id"
                    class="rounded-xl bg-(--wh-surface-muted) px-3 py-2"
                  >
                    <p class="flex flex-wrap items-center gap-2 font-medium">
                      {{ dispute.title ?? 'Tranh chấp' }}
                      <UBadge color="neutral" variant="soft">
                        {{ bookingSideStatusLabel(dispute.status) }}
                      </UBadge>
                    </p>
                    <p v-if="dispute.description" class="mt-1 whitespace-pre-line">
                      {{ dispute.description }}
                    </p>
                    <p v-if="dispute.resolution" class="mt-1">
                      <span class="font-medium">Kết quả xử lý:</span>
                      {{ dispute.resolution }}
                      <template v-if="dispute.refundVnd">
                        · hoàn {{ formatMoney(dispute.refundVnd) }}
                      </template>
                    </p>
                    <p class="mt-1 text-xs text-(--wh-text-muted)">
                      {{ formatDateTime(dispute.createdAt) }}
                    </p>
                  </li>
                </ul>
                <p v-else class="mt-2 text-sm text-(--wh-text-muted)">
                  Chưa có tranh chấp nào cho đặt lịch này.
                </p>
                <form class="mt-4 space-y-3" @submit.prevent="submitDispute">
                  <div>
                    <label class="wh-label" for="dispute-title">Tiêu đề *</label>
                    <input id="dispute-title" v-model="disputeForm.title" type="text" class="wh-input" />
                  </div>
                  <div>
                    <label class="wh-label" for="dispute-description">Mô tả *</label>
                    <textarea
                      id="dispute-description"
                      v-model="disputeForm.description"
                      rows="3"
                      class="wh-input"
                    />
                  </div>
                  <div>
                    <label class="wh-label" for="dispute-evidence">
                      Liên kết bằng chứng (mỗi dòng một liên kết)
                    </label>
                    <textarea
                      id="dispute-evidence"
                      v-model="disputeForm.evidenceUrls"
                      rows="2"
                      class="wh-input"
                      placeholder="https://…"
                    />
                  </div>
                  <UButton
                    type="submit"
                    color="neutral"
                    variant="outline"
                    icon="i-lucide-scale"
                    :loading="busy === 'dispute'"
                    :disabled="busy !== null"
                  >
                    Mở tranh chấp
                  </UButton>
                </form>
              </section>
            </div>
          </div>
        </template>
      </PlanningState>
    </div>
  </div>
</template>
