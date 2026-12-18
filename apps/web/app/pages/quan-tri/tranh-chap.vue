<script setup lang="ts">
import type { Dispute, Refund } from '~/types/booking';

// Platform admin (GĐ3): dispute queue with resolution and refund
// approvals. Refunds at or above the four-eyes threshold need a
// second approver — the threshold is an assumed default until the
// business decides, and the backend enforces who may approve.
// Money model: couples transfer straight to the vendor; the
// platform never holds the money.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Quản trị tranh chấp & hoàn tiền', robots: 'noindex' });

const toast = useToast();
const bookingApi = useBookingApi();
const busy = ref<string | null>(null);

const disputes = ref<Dispute[]>([]);
const disputesLoading = ref(true);
const disputesError = ref<unknown>(null);
const refunds = ref<Refund[]>([]);
const refundsLoading = ref(true);
const refundsError = ref<unknown>(null);

const resolveForms = ref<Record<string, { resolution: string; refundVnd: string | number }>>({});
const payForms = ref<Record<string, string>>({});

function resolveFormFor(disputeId: string) {
  if (!resolveForms.value[disputeId]) {
    resolveForms.value[disputeId] = { resolution: '', refundVnd: '' };
  }
  return resolveForms.value[disputeId]!;
}

async function loadDisputes() {
  disputesLoading.value = true;
  disputesError.value = null;
  try {
    disputes.value = bookingList(await bookingApi.adminDisputes());
  } catch (err) {
    disputesError.value = err;
    disputes.value = [];
  } finally {
    disputesLoading.value = false;
  }
}

async function loadRefunds() {
  refundsLoading.value = true;
  refundsError.value = null;
  try {
    refunds.value = bookingList(await bookingApi.adminRefunds());
  } catch (err) {
    refundsError.value = err;
    refunds.value = [];
  } finally {
    refundsLoading.value = false;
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

async function resolveDispute(dispute: Dispute) {
  const form = resolveFormFor(dispute.id);
  if (!form.resolution.trim()) {
    toast.add({ title: 'Hãy nhập kết quả xử lý tranh chấp', color: 'warning' });
    return;
  }
  const ok = await runAction(
    `dispute-${dispute.id}`,
    () =>
      bookingApi.resolveAdminDispute(dispute.id, {
        resolution: form.resolution.trim(),
        refundVnd: optionalNumber(form.refundVnd),
      }),
    'Đã xử lý tranh chấp',
    'Xử lý tranh chấp không thành công.',
  );
  if (ok) await Promise.all([loadDisputes(), loadRefunds()]);
}

async function decideRefund(refund: Refund, decision: 'approve' | 'reject') {
  const ok = await runAction(
    `refund-${refund.id}-${decision}`,
    () => bookingApi.approveRefund(refund.id, decision),
    decision === 'approve' ? 'Đã duyệt hoàn tiền' : 'Đã từ chối hoàn tiền',
    'Xử lý hoàn tiền không thành công.',
  );
  if (ok) await loadRefunds();
}

async function payRefund(refund: Refund) {
  const bankRef = (payForms.value[refund.id] ?? '').trim();
  if (!bankRef) {
    toast.add({
      title: 'Hãy nhập mã giao dịch ngân hàng khi chi hoàn',
      color: 'warning',
    });
    return;
  }
  const ok = await runAction(
    `refund-pay-${refund.id}`,
    () => bookingApi.payRefund(refund.id, bankRef),
    'Đã ghi nhận đã chi hoàn tiền',
    'Ghi nhận chi hoàn tiền không thành công.',
  );
  if (ok) await loadRefunds();
}

function refundAmount(refund: Refund): number | null | undefined {
  return refund.amountVnd ?? refund.refundVnd;
}

onMounted(() => {
  loadDisputes();
  loadRefunds();
});
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6">
    <nav aria-label="Đường dẫn" class="text-sm text-(--wh-text-muted)">
      <NuxtLink to="/bang-dieu-khien" class="hover:text-(--wh-brand)">
        Bảng điều khiển
      </NuxtLink>
      <span aria-hidden="true"> / </span>
      <span aria-current="page">Quản trị tranh chấp</span>
    </nav>
    <h1 class="mt-3 text-3xl font-bold">Quản trị tranh chấp &amp; hoàn tiền</h1>
    <p class="mt-2 max-w-2xl text-(--wh-text-muted)">
      Hàng đợi tranh chấp giữa cặp đôi và nhà cung cấp, cùng các yêu cầu
      hoàn tiền chờ duyệt. {{ MONEY_MODEL_NOTE }}
    </p>
    <UAlert
      class="mt-5"
      color="warning"
      variant="soft"
      icon="i-lucide-users"
      title="Nguyên tắc 4 mắt khi duyệt hoàn tiền"
      :description="`Hoàn tiền từ ngưỡng 4 mắt trở lên cần một người thứ hai duyệt (người tạo yêu cầu không tự duyệt được). Ngưỡng hiện là ${ASSUMED_DEFAULTS_LABEL}; hệ thống kiểm tra quyền duyệt ở phía máy chủ.`"
    />

    <section aria-labelledby="admin-disputes-heading" class="mt-10">
      <h2 id="admin-disputes-heading" class="text-2xl font-bold">
        Tranh chấp
        <UBadge v-if="disputes.length > 0" color="warning" variant="soft">
          {{ disputes.length }}
        </UBadge>
      </h2>
      <div class="mt-4">
        <PlanningState
          :loading="disputesLoading"
          :error="disputesError"
          :empty="disputes.length === 0"
          empty-text="Không có tranh chấp nào đang chờ xử lý."
          error-fallback="Không tải được danh sách tranh chấp. Mục này dành cho quản trị nền tảng."
          @retry="loadDisputes"
        >
          <ul class="space-y-4">
            <li
              v-for="dispute in disputes"
              :key="dispute.id"
              class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
            >
              <div class="flex flex-wrap items-center gap-2">
                <h3 class="text-lg font-semibold">
                  {{ dispute.title ?? 'Tranh chấp' }}
                </h3>
                <UBadge color="warning" variant="soft">
                  {{ bookingSideStatusLabel(dispute.status) }}
                </UBadge>
                <span class="ml-auto text-sm text-(--wh-text-muted)">
                  {{ formatDateTime(dispute.createdAt) }}
                </span>
              </div>
              <p v-if="dispute.vendorName" class="mt-1 text-sm text-(--wh-text-muted)">
                Nhà cung cấp: {{ dispute.vendorName }}
              </p>
              <p v-if="dispute.description" class="mt-2 whitespace-pre-line">
                {{ dispute.description }}
              </p>
              <ul
                v-if="(dispute.evidenceUrls?.length ?? 0) > 0"
                class="mt-2 list-disc space-y-1 pl-5 text-sm"
              >
                <li v-for="url in dispute.evidenceUrls" :key="url">
                  <a
                    :href="url"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="break-all text-(--wh-brand) hover:underline"
                  >
                    {{ url }}
                  </a>
                </li>
              </ul>
              <p v-if="dispute.resolution" class="mt-2 text-sm">
                <span class="font-medium">Kết quả xử lý:</span>
                {{ dispute.resolution }}
                <template v-if="dispute.refundVnd">
                  · hoàn {{ formatMoney(dispute.refundVnd) }}
                </template>
              </p>
              <NuxtLink
                v-if="dispute.bookingId"
                :to="`/dat-lich/${dispute.bookingId}`"
                class="mt-2 inline-block text-sm text-(--wh-brand) hover:underline"
              >
                Xem đặt lịch liên quan
              </NuxtLink>

              <form
                v-if="dispute.status !== 'resolved' && dispute.status !== 'closed'"
                class="mt-4 grid gap-3 sm:grid-cols-2"
                @submit.prevent="resolveDispute(dispute)"
              >
                <div>
                  <label class="wh-label" :for="`dispute-resolution-${dispute.id}`">
                    Kết quả xử lý *
                  </label>
                  <textarea
                    :id="`dispute-resolution-${dispute.id}`"
                    v-model="resolveFormFor(dispute.id).resolution"
                    rows="3"
                    class="wh-input"
                  />
                </div>
                <div>
                  <label class="wh-label" :for="`dispute-refund-${dispute.id}`">
                    Số tiền hoàn (₫, nếu có)
                  </label>
                  <input
                    :id="`dispute-refund-${dispute.id}`"
                    v-model="resolveFormFor(dispute.id).refundVnd"
                    type="number"
                    min="0"
                    inputmode="numeric"
                    class="wh-input"
                  />
                  <UButton
                    type="submit"
                    color="primary"
                    class="mt-3"
                    :loading="busy === `dispute-${dispute.id}`"
                    :disabled="busy !== null"
                  >
                    Xử lý tranh chấp
                  </UButton>
                </div>
              </form>
            </li>
          </ul>
        </PlanningState>
      </div>
    </section>

    <section aria-labelledby="admin-refunds-heading" class="mt-12">
      <h2 id="admin-refunds-heading" class="text-2xl font-bold">
        Yêu cầu hoàn tiền
        <UBadge v-if="refunds.length > 0" color="warning" variant="soft">
          {{ refunds.length }}
        </UBadge>
      </h2>
      <div class="mt-4">
        <PlanningState
          :loading="refundsLoading"
          :error="refundsError"
          :empty="refunds.length === 0"
          empty-text="Không có yêu cầu hoàn tiền nào."
          error-fallback="Không tải được danh sách hoàn tiền. Mục này dành cho quản trị nền tảng."
          @retry="loadRefunds"
        >
          <ul class="space-y-4">
            <li
              v-for="refund in refunds"
              :key="refund.id"
              class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
            >
              <div class="flex flex-wrap items-center gap-2">
                <span class="text-lg font-semibold">
                  {{ formatMoney(refundAmount(refund)) }}
                </span>
                <UBadge color="neutral" variant="soft">
                  {{ bookingSideStatusLabel(refund.status) }}
                </UBadge>
                <span v-if="refund.vendorName" class="text-sm text-(--wh-text-muted)">
                  {{ refund.vendorName }}
                </span>
                <span class="ml-auto text-sm text-(--wh-text-muted)">
                  {{ formatDateTime(refund.createdAt) }}
                </span>
              </div>
              <p v-if="refund.reason" class="mt-1 text-sm">{{ refund.reason }}</p>
              <p v-if="refund.bankRef" class="mt-1 text-sm text-(--wh-text-muted)">
                Mã giao dịch chi hoàn: {{ refund.bankRef }}
              </p>
              <NuxtLink
                v-if="refund.bookingId"
                :to="`/dat-lich/${refund.bookingId}`"
                class="mt-1 inline-block text-sm text-(--wh-brand) hover:underline"
              >
                Xem đặt lịch liên quan
              </NuxtLink>
              <div class="mt-3 flex flex-wrap items-end gap-2">
                <UButton
                  size="sm"
                  color="primary"
                  :loading="busy === `refund-${refund.id}-approve`"
                  :disabled="busy !== null"
                  @click="decideRefund(refund, 'approve')"
                >
                  Duyệt hoàn tiền
                </UButton>
                <UButton
                  size="sm"
                  color="neutral"
                  variant="outline"
                  :loading="busy === `refund-${refund.id}-reject`"
                  :disabled="busy !== null"
                  @click="decideRefund(refund, 'reject')"
                >
                  Từ chối
                </UButton>
                <div>
                  <label class="wh-label" :for="`refund-bank-ref-${refund.id}`">
                    Mã giao dịch ngân hàng khi chi hoàn
                  </label>
                  <input
                    :id="`refund-bank-ref-${refund.id}`"
                    v-model="payForms[refund.id]"
                    type="text"
                    class="wh-input w-56"
                  />
                </div>
                <UButton
                  size="sm"
                  color="success"
                  variant="soft"
                  icon="i-lucide-banknote"
                  :loading="busy === `refund-pay-${refund.id}`"
                  :disabled="busy !== null"
                  @click="payRefund(refund)"
                >
                  Ghi nhận đã chi hoàn
                </UButton>
              </div>
            </li>
          </ul>
        </PlanningState>
      </div>
    </section>
  </div>
</template>
