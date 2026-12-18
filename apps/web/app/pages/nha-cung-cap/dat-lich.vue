<script setup lang="ts">
import type {
  AvailabilityResult,
  BankTransaction,
  BlackoutPeriod,
  Booking,
  BookingPolicy,
  CommissionEntry,
  CommissionStatement,
  Payout,
  Receivable,
  ReconciliationCase,
  VendorResource,
} from '~/types/booking';

// Vendor booking management (GĐ3): booking calendar with status
// actions, resources / blackouts / availability, booking policy,
// receivables + bank-transaction reconciliation, refunds and
// commission statement / payouts. The organisation comes from the
// signed-in user's memberships (/me), same pattern as quan-ly.vue;
// this static route wins over /nha-cung-cap/[slug].
//
// Money model: couples transfer straight to the vendor's account;
// the platform never holds the money. Deposit %, hold hours, refund
// tiers and commission are assumed defaults until decided and are
// labelled "mặc định giả định — chờ chốt" wherever they appear.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Quản lý đặt lịch nhà cung cấp', robots: 'noindex' });

const toast = useToast();
const bookingApi = useBookingApi();
const {
  organizations,
  selectedOrganizationId,
  selectedOrganization,
  loading: orgsLoading,
  error: orgsError,
  load: loadOrganizations,
} = useMyOrganizations();

const orgId = computed(() => selectedOrganization.value?.organizationId ?? null);

const tabs = [
  { key: 'lich', label: 'Lịch đặt', icon: 'i-lucide-calendar-days' },
  { key: 'tai-nguyen', label: 'Tài nguyên & lịch trống', icon: 'i-lucide-boxes' },
  { key: 'chinh-sach', label: 'Chính sách đặt lịch', icon: 'i-lucide-scroll-text' },
  { key: 'thanh-toan', label: 'Thanh toán & đối soát', icon: 'i-lucide-landmark' },
  { key: 'hoan-tien', label: 'Hoàn tiền', icon: 'i-lucide-undo-2' },
  { key: 'hoa-hong', label: 'Hoa hồng & chi trả', icon: 'i-lucide-percent' },
] as const;
type TabKey = (typeof tabs)[number]['key'];
const activeTab = ref<TabKey>('lich');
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

// --- Bookings calendar ---------------------------------------------------------
const bookings = ref<Booking[]>([]);
const bookingsLoading = ref(false);
const bookingsError = ref<unknown>(null);
const bookingStatusFilter = ref('');

const filteredBookings = computed(() =>
  bookingStatusFilter.value
    ? bookings.value.filter((b) => b.status === bookingStatusFilter.value)
    : bookings.value,
);

/** Bookings grouped by start date (yyyy-mm-dd), soonest first. */
const bookingsByDate = computed(() => {
  const groups = new Map<string, Booking[]>();
  const sorted = [...filteredBookings.value].sort((a, b) =>
    String(a.startsAt ?? '').localeCompare(String(b.startsAt ?? '')),
  );
  for (const booking of sorted) {
    const key = booking.startsAt ? toDateInput(booking.startsAt) : 'chua-co-lich';
    groups.set(key, [...(groups.get(key) ?? []), booking]);
  }
  return [...groups.entries()].map(([date, items]) => ({ date, items }));
});

async function loadBookings() {
  if (!orgId.value) return;
  bookingsLoading.value = true;
  bookingsError.value = null;
  try {
    bookings.value = bookingList(
      await bookingApi.listBookings({ organizationId: orgId.value }),
    );
  } catch (err) {
    bookingsError.value = err;
    bookings.value = [];
  } finally {
    bookingsLoading.value = false;
  }
}

async function transition(booking: Booking, to: string) {
  const ok = await runAction(
    `transition-${booking.id}-${to}`,
    () => bookingApi.transitionBooking(booking.id, { to }),
    `Đã chuyển đặt lịch sang “${bookingStatusLabel(to)}”`,
    'Chuyển trạng thái không thành công.',
  );
  if (ok) await loadBookings();
}

async function complete(booking: Booking) {
  const ok = await runAction(
    `complete-${booking.id}`,
    () => bookingApi.completeBooking(booking.id),
    'Đã đánh dấu hoàn thành đặt lịch',
    'Hoàn thành đặt lịch không thành công.',
  );
  if (ok) await loadBookings();
}

async function createContract(booking: Booking) {
  const ok = await runAction(
    `contract-${booking.id}`,
    () => bookingApi.createContract(booking.id),
    'Đã tạo hợp đồng điện tử',
    'Tạo hợp đồng không thành công.',
  );
  if (ok) await loadBookings();
}

// --- Resources, blackouts, availability ------------------------------------------
const resources = ref<VendorResource[]>([]);
const resourcesLoading = ref(false);
const resourcesError = ref<unknown>(null);
const editingResourceId = ref<string | null>(null);
const resourceForm = reactive({
  name: '',
  kind: 'other',
  capacity: '' as string | number,
  bufferBeforeMinutes: '' as string | number,
  bufferAfterMinutes: '' as string | number,
  active: true,
});

function resetResourceForm() {
  editingResourceId.value = null;
  resourceForm.name = '';
  resourceForm.kind = 'other';
  resourceForm.capacity = '';
  resourceForm.bufferBeforeMinutes = '';
  resourceForm.bufferAfterMinutes = '';
  resourceForm.active = true;
}

function startEditResource(resource: VendorResource) {
  editingResourceId.value = resource.id;
  resourceForm.name = resource.name ?? '';
  resourceForm.kind = resource.kind ?? 'other';
  resourceForm.capacity = resource.capacity ?? '';
  resourceForm.bufferBeforeMinutes = resource.bufferBeforeMinutes ?? '';
  resourceForm.bufferAfterMinutes = resource.bufferAfterMinutes ?? '';
  resourceForm.active = resource.active !== false;
}

async function loadResources() {
  if (!orgId.value) return;
  resourcesLoading.value = true;
  resourcesError.value = null;
  try {
    resources.value = bookingList(await bookingApi.listResources(orgId.value));
  } catch (err) {
    resourcesError.value = err;
    resources.value = [];
  } finally {
    resourcesLoading.value = false;
  }
}

async function saveResource() {
  if (!orgId.value) return;
  if (!resourceForm.name.trim()) {
    toast.add({ title: 'Hãy nhập tên tài nguyên', color: 'warning' });
    return;
  }
  const body = {
    name: resourceForm.name.trim(),
    kind: resourceForm.kind,
    capacity: optionalNumber(resourceForm.capacity),
    bufferBeforeMinutes: optionalNumber(resourceForm.bufferBeforeMinutes),
    bufferAfterMinutes: optionalNumber(resourceForm.bufferAfterMinutes),
    active: resourceForm.active,
  };
  const ok = await runAction(
    'resource-save',
    () =>
      editingResourceId.value
        ? bookingApi.updateResource(orgId.value!, editingResourceId.value, body)
        : bookingApi.createResource(orgId.value!, body),
    editingResourceId.value ? 'Đã cập nhật tài nguyên' : 'Đã thêm tài nguyên',
    'Lưu tài nguyên không thành công.',
  );
  if (ok) {
    resetResourceForm();
    await loadResources();
  }
}

async function toggleResourceActive(resource: VendorResource) {
  if (!orgId.value) return;
  const nextActive = resource.active === false;
  const ok = await runAction(
    `resource-toggle-${resource.id}`,
    () =>
      bookingApi.updateResource(orgId.value!, resource.id, {
        active: nextActive,
      }),
    nextActive ? 'Đã kích hoạt tài nguyên' : 'Đã tạm ngưng tài nguyên',
    'Cập nhật tài nguyên không thành công.',
  );
  if (ok) await loadResources();
}

const blackouts = ref<BlackoutPeriod[]>([]);
const blackoutsError = ref<unknown>(null);
const blackoutForm = reactive({
  resourceId: '',
  startsAt: '',
  endsAt: '',
  reason: '',
});

function resourceName(resourceId?: string | null): string {
  if (!resourceId) return 'Toàn bộ gian hàng';
  return (
    resources.value.find((resource) => resource.id === resourceId)?.name ??
    'Tài nguyên'
  );
}

async function loadBlackouts() {
  if (!orgId.value) return;
  blackoutsError.value = null;
  try {
    blackouts.value = bookingList(await bookingApi.listBlackouts(orgId.value));
  } catch (err) {
    blackoutsError.value = err;
    blackouts.value = [];
  }
}

async function saveBlackout() {
  if (!orgId.value) return;
  const startsAt = fromDateTimeInput(blackoutForm.startsAt);
  const endsAt = fromDateTimeInput(blackoutForm.endsAt);
  if (!startsAt || !endsAt) {
    toast.add({ title: 'Hãy nhập khoảng thời gian khóa lịch', color: 'warning' });
    return;
  }
  const ok = await runAction(
    'blackout-save',
    () =>
      bookingApi.createBlackout(orgId.value!, {
        resourceId: optionalText(blackoutForm.resourceId),
        startsAt,
        endsAt,
        reason: optionalText(blackoutForm.reason),
      }),
    'Đã thêm khoảng khóa lịch',
    'Thêm khóa lịch không thành công.',
  );
  if (ok) {
    blackoutForm.startsAt = '';
    blackoutForm.endsAt = '';
    blackoutForm.reason = '';
    await loadBlackouts();
  }
}

async function deleteBlackout(blackout: BlackoutPeriod) {
  if (!orgId.value) return;
  const ok = await runAction(
    `blackout-delete-${blackout.id}`,
    () => bookingApi.deleteBlackout(orgId.value!, blackout.id),
    'Đã xóa khoảng khóa lịch',
    'Xóa khóa lịch không thành công.',
  );
  if (ok) await loadBlackouts();
}

const availabilityForm = reactive({ resourceId: '', from: '', to: '' });
const availabilityResult = ref<AvailabilityResult | null>(null);
const availabilityError = ref<string | null>(null);

async function checkAvailability() {
  if (!orgId.value) return;
  const from = fromDateTimeInput(availabilityForm.from);
  const to = fromDateTimeInput(availabilityForm.to);
  if (!from || !to) {
    availabilityError.value = 'Hãy nhập khoảng thời gian cần kiểm tra.';
    return;
  }
  availabilityError.value = null;
  availabilityResult.value = null;
  busy.value = 'availability';
  try {
    availabilityResult.value = await bookingApi.availability(orgId.value, {
      resourceId: optionalText(availabilityForm.resourceId),
      from,
      to,
    });
  } catch (err) {
    availabilityError.value = errorMessage(
      err,
      'Không kiểm tra được lịch trống.',
    );
  } finally {
    busy.value = null;
  }
}

function conflictText(conflict: Record<string, unknown>): string {
  const startsAt = conflict.startsAt as string | undefined;
  const endsAt = conflict.endsAt as string | undefined;
  const reason = (conflict.reason ?? conflict.title ?? conflict.name) as
    | string
    | undefined;
  const range =
    startsAt || endsAt
      ? `${formatDateTime(startsAt)} – ${formatDateTime(endsAt)}`
      : '';
  return [range, reason].filter(Boolean).join(' · ') || 'Trùng lịch';
}

// --- Booking policy ----------------------------------------------------------------
const policy = ref<BookingPolicy | null>(null);
const policyLoading = ref(false);
const policyError = ref<unknown>(null);
const policyForm = reactive({
  depositPercent: '' as string | number,
  holdHours: '' as string | number,
  commissionPercent: '' as string | number,
  fourEyesThresholdVnd: '' as string | number,
  assetDepositPercent: '' as string | number,
  bankBin: '',
  bankAccountNo: '',
  bankAccountName: '',
  cancellationTiers: [] as Array<{
    minDaysBefore: string | number;
    refundPercent: string | number;
  }>,
});

function fillPolicyForm(value: BookingPolicy | null) {
  policyForm.depositPercent = value?.depositPercent ?? '';
  policyForm.holdHours = value?.holdHours ?? '';
  policyForm.commissionPercent = value?.commissionPercent ?? '';
  policyForm.fourEyesThresholdVnd = value?.fourEyesThresholdVnd ?? '';
  policyForm.assetDepositPercent = value?.assetDepositPercent ?? '';
  policyForm.bankBin = value?.bankBin ?? '';
  policyForm.bankAccountNo = value?.bankAccountNo ?? '';
  policyForm.bankAccountName = value?.bankAccountName ?? '';
  policyForm.cancellationTiers = (value?.cancellationTiers ?? []).map(
    (tier) => ({
      minDaysBefore: tier.minDaysBefore,
      refundPercent: tier.refundPercent,
    }),
  );
}

async function loadPolicy() {
  if (!orgId.value) return;
  policyLoading.value = true;
  policyError.value = null;
  try {
    policy.value = await bookingApi.getBookingPolicy(orgId.value);
  } catch (err) {
    policy.value = null;
    if (!isNotFound(err)) policyError.value = err;
  } finally {
    fillPolicyForm(policy.value);
    policyLoading.value = false;
  }
}

async function savePolicy() {
  if (!orgId.value) return;
  const tiers = policyForm.cancellationTiers
    .map((tier) => ({
      minDaysBefore: optionalNumber(tier.minDaysBefore),
      refundPercent: optionalNumber(tier.refundPercent),
    }))
    .filter(
      (tier): tier is { minDaysBefore: number; refundPercent: number } =>
        tier.minDaysBefore !== undefined && tier.refundPercent !== undefined,
    );
  const ok = await runAction(
    'policy-save',
    async () => {
      policy.value = await bookingApi.updateBookingPolicy(orgId.value!, {
        depositPercent: optionalNumber(policyForm.depositPercent),
        holdHours: optionalNumber(policyForm.holdHours),
        cancellationTiers: tiers,
        commissionPercent: optionalNumber(policyForm.commissionPercent),
        fourEyesThresholdVnd: optionalNumber(policyForm.fourEyesThresholdVnd),
        assetDepositPercent: optionalNumber(policyForm.assetDepositPercent),
        bankBin: optionalText(policyForm.bankBin),
        bankAccountNo: optionalText(policyForm.bankAccountNo),
        bankAccountName: optionalText(policyForm.bankAccountName),
      });
    },
    'Đã lưu chính sách đặt lịch',
    'Lưu chính sách không thành công.',
  );
  if (ok) fillPolicyForm(policy.value);
}

// --- Payments: receivables, bank transactions, reconciliation -----------------------
const receivables = ref<Receivable[]>([]);
const receivablesError = ref<unknown>(null);
const bankTransactions = ref<BankTransaction[]>([]);
const bankTransactionsError = ref<unknown>(null);
const reconciliationCases = ref<ReconciliationCase[]>([]);
const reconciliationError = ref<unknown>(null);

const manualPaymentForm = reactive({
  receivableId: '',
  amountVnd: '' as string | number,
  method: 'bank_transfer',
  evidenceNote: '',
  payerName: '',
});
const bankTxForm = reactive({
  amountVnd: '' as string | number,
  content: '',
  bankRef: '',
  occurredAt: '',
});
const resolveForms = ref<Record<string, { receivableId: string; reason: string }>>({});

function resolveFormFor(caseId: string) {
  if (!resolveForms.value[caseId]) {
    resolveForms.value[caseId] = { receivableId: '', reason: '' };
  }
  return resolveForms.value[caseId]!;
}

async function loadPayments() {
  if (!orgId.value) return;
  const org = orgId.value;
  const [receivableResult, bankTxResult, caseResult] =
    await Promise.allSettled([
      bookingApi.listReceivables(org),
      bookingApi.listBankTransactions(org),
      bookingApi.listReconciliationCases(org),
    ]);
  if (receivableResult.status === 'fulfilled') {
    receivables.value = bookingList(receivableResult.value);
    receivablesError.value = null;
  } else {
    receivables.value = [];
    receivablesError.value = receivableResult.reason;
  }
  if (bankTxResult.status === 'fulfilled') {
    bankTransactions.value = bookingList(bankTxResult.value);
    bankTransactionsError.value = null;
  } else {
    bankTransactions.value = [];
    bankTransactionsError.value = bankTxResult.reason;
  }
  if (caseResult.status === 'fulfilled') {
    reconciliationCases.value = bookingList(caseResult.value);
    reconciliationError.value = null;
  } else {
    reconciliationCases.value = [];
    reconciliationError.value = caseResult.reason;
  }
}

function receivableLabel(item: Receivable): string {
  const name = item.label ?? receivableKindLabel(item.kind);
  const code = item.reconciliationCode ? ` · ${item.reconciliationCode}` : '';
  return `${name}${code} · ${formatMoney(item.amountVnd)}`;
}

async function submitManualPayment() {
  const amountVnd = optionalNumber(manualPaymentForm.amountVnd);
  if (
    !manualPaymentForm.receivableId ||
    amountVnd === undefined ||
    !manualPaymentForm.evidenceNote.trim()
  ) {
    toast.add({
      title: 'Hãy chọn khoản phải thu, nhập số tiền và ghi chú bằng chứng',
      color: 'warning',
    });
    return;
  }
  const ok = await runAction(
    'manual-payment',
    () =>
      bookingApi.manualPayment(manualPaymentForm.receivableId, {
        amountVnd,
        method: manualPaymentForm.method,
        evidenceNote: manualPaymentForm.evidenceNote.trim(),
        payerName: optionalText(manualPaymentForm.payerName),
      }),
    'Đã ghi nhận thanh toán thủ công',
    'Ghi nhận thanh toán không thành công.',
  );
  if (ok) {
    manualPaymentForm.amountVnd = '';
    manualPaymentForm.evidenceNote = '';
    manualPaymentForm.payerName = '';
    await loadPayments();
  }
}

async function submitBankTransaction() {
  if (!orgId.value) return;
  const amountVnd = optionalNumber(bankTxForm.amountVnd);
  const occurredAt = fromDateTimeInput(bankTxForm.occurredAt);
  if (
    amountVnd === undefined ||
    !bankTxForm.content.trim() ||
    !bankTxForm.bankRef.trim() ||
    !occurredAt
  ) {
    toast.add({
      title: 'Hãy nhập đủ số tiền, nội dung, mã giao dịch ngân hàng và thời gian',
      color: 'warning',
    });
    return;
  }
  const ok = await runAction(
    'bank-tx',
    () =>
      bookingApi.importBankTransaction(orgId.value!, {
        amountVnd,
        content: bankTxForm.content.trim(),
        bankRef: bankTxForm.bankRef.trim(),
        occurredAt,
      }),
    'Đã nhập giao dịch ngân hàng',
    'Nhập giao dịch không thành công.',
  );
  if (ok) {
    bankTxForm.amountVnd = '';
    bankTxForm.content = '';
    bankTxForm.bankRef = '';
    bankTxForm.occurredAt = '';
    await loadPayments();
  }
}

async function resolveCase(item: ReconciliationCase) {
  if (!orgId.value) return;
  const form = resolveFormFor(item.id);
  if (!form.receivableId || !form.reason.trim()) {
    toast.add({
      title: 'Hãy chọn khoản phải thu khớp và nhập lý do đối soát',
      color: 'warning',
    });
    return;
  }
  const ok = await runAction(
    `recon-${item.id}`,
    () =>
      bookingApi.resolveReconciliationCase(orgId.value!, item.id, {
        receivableId: form.receivableId,
        reason: form.reason.trim(),
      }),
    'Đã xử lý ca đối soát',
    'Xử lý đối soát không thành công.',
  );
  if (ok) await loadPayments();
}

// --- Refunds (by id: the contract exposes no vendor refund list) ----------------------
const refundForm = reactive({ refundId: '', bankRef: '' });

async function decideRefund(decision: 'approve' | 'reject') {
  if (!refundForm.refundId.trim()) {
    toast.add({ title: 'Hãy nhập mã yêu cầu hoàn tiền', color: 'warning' });
    return;
  }
  await runAction(
    `refund-${decision}`,
    () => bookingApi.approveRefund(refundForm.refundId.trim(), decision),
    decision === 'approve' ? 'Đã duyệt hoàn tiền' : 'Đã từ chối hoàn tiền',
    'Xử lý hoàn tiền không thành công.',
  );
}

async function payRefund() {
  if (!refundForm.refundId.trim() || !refundForm.bankRef.trim()) {
    toast.add({
      title: 'Hãy nhập mã yêu cầu hoàn tiền và mã giao dịch ngân hàng',
      color: 'warning',
    });
    return;
  }
  await runAction(
    'refund-pay',
    () => bookingApi.payRefund(refundForm.refundId.trim(), refundForm.bankRef.trim()),
    'Đã ghi nhận đã chi hoàn tiền',
    'Ghi nhận chi hoàn tiền không thành công.',
  );
}

// --- Commissions & payouts --------------------------------------------------------------
const commissions = ref<CommissionEntry[]>([]);
const commissionsError = ref<unknown>(null);
const statementPeriod = ref(
  `${new Date().getFullYear()}-${String(new Date().getMonth() + 1).padStart(2, '0')}`,
);
const statement = ref<CommissionStatement | null>(null);
const statementError = ref<unknown>(null);
const payouts = ref<Payout[]>([]);
const payoutsError = ref<unknown>(null);
const payoutForm = reactive({
  amountVnd: '' as string | number,
  period: '',
  note: '',
});

async function loadStatement() {
  if (!orgId.value || !/^\d{4}-\d{2}$/.test(statementPeriod.value)) return;
  statementError.value = null;
  try {
    statement.value = await bookingApi.commissionStatement(
      orgId.value,
      statementPeriod.value,
    );
  } catch (err) {
    statement.value = null;
    statementError.value = err;
  }
}

async function loadCommissions() {
  if (!orgId.value) return;
  const org = orgId.value;
  const [commissionResult, payoutResult] = await Promise.allSettled([
    bookingApi.listCommissions(org),
    bookingApi.listPayouts(org),
  ]);
  if (commissionResult.status === 'fulfilled') {
    commissions.value = bookingList(commissionResult.value);
    commissionsError.value = null;
  } else {
    commissions.value = [];
    commissionsError.value = commissionResult.reason;
  }
  if (payoutResult.status === 'fulfilled') {
    payouts.value = bookingList(payoutResult.value);
    payoutsError.value = null;
  } else {
    payouts.value = [];
    payoutsError.value = payoutResult.reason;
  }
  await loadStatement();
}

async function submitPayout() {
  if (!orgId.value) return;
  const ok = await runAction(
    'payout-create',
    () =>
      bookingApi.createPayout(orgId.value!, {
        amountVnd: optionalNumber(payoutForm.amountVnd),
        period: optionalText(payoutForm.period) ?? statementPeriod.value,
        note: optionalText(payoutForm.note),
      }),
    'Đã tạo yêu cầu chi trả',
    'Tạo chi trả không thành công.',
  );
  if (ok) {
    payoutForm.amountVnd = '';
    payoutForm.note = '';
    await loadCommissions();
  }
}

// --- Load orchestration ---------------------------------------------------------------------
async function loadAll() {
  await loadOrganizations();
  if (!orgId.value) return;
  await Promise.allSettled([
    loadBookings(),
    loadResources(),
    loadBlackouts(),
    loadPolicy(),
    loadPayments(),
    loadCommissions(),
  ]);
}

watch(selectedOrganizationId, loadAll);
onMounted(loadAll);
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6">
    <nav aria-label="Đường dẫn" class="text-sm text-(--wh-text-muted)">
      <NuxtLink to="/nha-cung-cap" class="hover:text-(--wh-brand)">Nhà cung cấp</NuxtLink>
      <span aria-hidden="true"> / </span>
      <NuxtLink to="/nha-cung-cap/quan-ly" class="hover:text-(--wh-brand)">
        Quản lý gian hàng
      </NuxtLink>
      <span aria-hidden="true"> / </span>
      <span aria-current="page">Đặt lịch</span>
    </nav>
    <h1 class="mt-3 text-3xl font-bold">Quản lý đặt lịch</h1>
    <p class="mt-2 max-w-2xl text-(--wh-text-muted)">
      Lịch đặt, tài nguyên, chính sách, đối soát thanh toán và hoa hồng của
      gian hàng. {{ MONEY_MODEL_NOTE }}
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
        Tài khoản của bạn chưa thuộc tổ chức nhà cung cấp nào. Hãy tạo tổ chức
        trước, sau đó quay lại đây để quản lý đặt lịch.
      </p>
      <UButton to="/bang-dieu-khien" color="primary" class="mt-4">
        Tạo tổ chức nhà cung cấp
      </UButton>
    </div>

    <template v-else>
      <div class="mt-8 flex flex-wrap items-end gap-3">
        <div class="w-full max-w-sm">
          <label class="wh-label" for="booking-org-select">Tổ chức</label>
          <select id="booking-org-select" v-model="selectedOrganizationId" class="wh-input">
            <option
              v-for="org in organizations"
              :key="org.organizationId"
              :value="org.organizationId"
            >
              {{ org.name }}
            </option>
          </select>
        </div>
        <UButton
          to="/nha-cung-cap/quan-ly"
          color="neutral"
          variant="outline"
          icon="i-lucide-store"
          class="ml-auto"
        >
          Quản lý gian hàng
        </UButton>
      </div>

      <nav
        class="mt-6 flex gap-1 overflow-x-auto border-b border-(--wh-border) pb-px"
        aria-label="Mục quản lý đặt lịch"
      >
        <button
          v-for="tab in tabs"
          :key="tab.key"
          type="button"
          class="flex shrink-0 items-center gap-1.5 rounded-t-lg px-3 py-2 text-sm font-medium whitespace-nowrap"
          :class="
            activeTab === tab.key
              ? 'bg-(--wh-brand-soft) text-(--wh-brand)'
              : 'text-(--wh-text-muted) hover:text-(--wh-brand)'
          "
          :aria-current="activeTab === tab.key ? 'page' : undefined"
          @click="activeTab = tab.key"
        >
          <UIcon :name="tab.icon" class="size-4" aria-hidden="true" />
          {{ tab.label }}
          <UBadge
            v-if="tab.key === 'thanh-toan' && reconciliationCases.length > 0"
            color="warning"
            variant="soft"
          >
            {{ reconciliationCases.length }}
          </UBadge>
        </button>
      </nav>

      <!-- Booking calendar -->
      <section v-if="activeTab === 'lich'" aria-labelledby="lich-heading" class="mt-8">
        <div class="flex flex-wrap items-end gap-3">
          <div>
            <h2 id="lich-heading" class="text-2xl font-bold">Lịch đặt theo ngày</h2>
            <p class="mt-1 text-(--wh-text-muted)">
              {{ bookings.length }} đặt lịch của gian hàng.
            </p>
          </div>
          <div class="ml-auto w-full max-w-xs">
            <label class="wh-label" for="vendor-booking-status">Trạng thái</label>
            <select id="vendor-booking-status" v-model="bookingStatusFilter" class="wh-input">
              <option value="">Mọi trạng thái</option>
              <option
                v-for="option in bookingStatusOptions"
                :key="option.value"
                :value="option.value"
              >
                {{ option.label }}
              </option>
            </select>
          </div>
        </div>
        <div class="mt-5">
          <PlanningState
            :loading="bookingsLoading"
            :error="bookingsError"
            :empty="filteredBookings.length === 0"
            empty-text="Chưa có đặt lịch nào. Khi cặp đôi chấp nhận báo giá và đặt lịch, lịch sẽ hiện ở đây."
            error-fallback="Không tải được lịch đặt."
            @retry="loadBookings"
          >
            <div class="space-y-8">
              <div v-for="group in bookingsByDate" :key="group.date">
                <h3 class="font-semibold text-(--wh-brand)">
                  {{ group.date === 'chua-co-lich' ? 'Chưa có thời gian' : formatDate(group.date) }}
                </h3>
                <ul class="mt-3 space-y-3">
                  <li
                    v-for="booking in group.items"
                    :key="booking.id"
                    class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
                  >
                    <div class="flex flex-wrap items-center gap-2">
                      <NuxtLink
                        :to="`/dat-lich/${booking.id}`"
                        class="text-lg font-semibold hover:text-(--wh-brand)"
                      >
                        {{ booking.vendorName ?? 'Đặt lịch' }}
                      </NuxtLink>
                      <UBadge :color="bookingStatusColor(booking.status)" variant="soft">
                        {{ bookingStatusLabel(booking.status) }}
                      </UBadge>
                      <span class="ml-auto font-bold text-(--wh-brand)">
                        {{ formatMoney(booking.totalVnd) }}
                      </span>
                    </div>
                    <p class="mt-1 text-sm text-(--wh-text-muted)">
                      <template v-if="booking.startsAt">
                        {{ formatDateTime(booking.startsAt) }}
                        <template v-if="booking.endsAt">
                          – {{ formatDateTime(booking.endsAt) }}
                        </template>
                      </template>
                      <template v-if="booking.location"> · {{ booking.location }}</template>
                      · đã thu {{ formatMoney(booking.paidVnd ?? 0) }}
                    </p>
                    <div
                      v-if="!isTerminalBooking(booking.status)"
                      class="mt-3 flex flex-wrap gap-2"
                    >
                      <UButton
                        v-if="booking.status === 'inquiry' || booking.status === 'held'"
                        size="sm"
                        color="primary"
                        :loading="busy === `transition-${booking.id}-deposit_pending`"
                        :disabled="busy !== null"
                        @click="transition(booking, 'deposit_pending')"
                      >
                        Chuyển chờ đặt cọc
                      </UButton>
                      <UButton
                        v-if="booking.status !== 'confirmed' && booking.status !== 'in_progress'"
                        size="sm"
                        color="primary"
                        variant="soft"
                        :loading="busy === `transition-${booking.id}-confirmed`"
                        :disabled="busy !== null"
                        @click="transition(booking, 'confirmed')"
                      >
                        Xác nhận lịch
                      </UButton>
                      <UButton
                        v-if="booking.status === 'confirmed'"
                        size="sm"
                        color="neutral"
                        variant="outline"
                        :loading="busy === `transition-${booking.id}-in_progress`"
                        :disabled="busy !== null"
                        @click="transition(booking, 'in_progress')"
                      >
                        Bắt đầu thực hiện
                      </UButton>
                      <UButton
                        v-if="booking.status === 'confirmed' || booking.status === 'in_progress'"
                        size="sm"
                        color="success"
                        variant="soft"
                        :loading="busy === `complete-${booking.id}`"
                        :disabled="busy !== null"
                        @click="complete(booking)"
                      >
                        Hoàn thành
                      </UButton>
                      <UButton
                        size="sm"
                        color="neutral"
                        variant="outline"
                        icon="i-lucide-file-signature"
                        :loading="busy === `contract-${booking.id}`"
                        :disabled="busy !== null"
                        @click="createContract(booking)"
                      >
                        Tạo hợp đồng
                      </UButton>
                      <UButton
                        size="sm"
                        color="error"
                        variant="ghost"
                        :loading="busy === `transition-${booking.id}-no_show`"
                        :disabled="busy !== null"
                        @click="transition(booking, 'no_show')"
                      >
                        Khách không đến
                      </UButton>
                    </div>
                  </li>
                </ul>
              </div>
            </div>
          </PlanningState>
        </div>
      </section>

      <!-- Resources / blackouts / availability -->
      <section
        v-else-if="activeTab === 'tai-nguyen'"
        aria-labelledby="tai-nguyen-heading"
        class="mt-8 space-y-10"
      >
        <div>
          <h2 id="tai-nguyen-heading" class="text-2xl font-bold">Tài nguyên</h2>
          <p class="mt-1 text-(--wh-text-muted)">
            Nhân sự, sảnh, phòng studio, váy, xe, thiết bị… dùng để giữ lịch
            và kiểm tra trùng lịch. Thời gian đệm trước/sau giúp tránh xếp
            hai lịch sát nhau.
          </p>
          <div class="mt-5">
            <PlanningState
              :loading="resourcesLoading"
              :error="resourcesError"
              :empty="resources.length === 0"
              empty-text="Chưa có tài nguyên nào. Hãy thêm tài nguyên đầu tiên ở form bên dưới."
              error-fallback="Không tải được tài nguyên."
              @retry="loadResources"
            >
              <div class="overflow-x-auto rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5">
                <table class="wh-table min-w-[720px]">
                  <thead>
                    <tr>
                      <th scope="col">Tên</th>
                      <th scope="col">Loại</th>
                      <th scope="col" class="num">Sức chứa</th>
                      <th scope="col" class="num">Đệm trước (phút)</th>
                      <th scope="col" class="num">Đệm sau (phút)</th>
                      <th scope="col">Trạng thái</th>
                      <th scope="col">Thao tác</th>
                    </tr>
                  </thead>
                  <tbody>
                    <tr v-for="resource in resources" :key="resource.id">
                      <td class="font-medium">{{ resource.name ?? 'Tài nguyên' }}</td>
                      <td>{{ resourceKindLabel(resource.kind) }}</td>
                      <td class="num">{{ resource.capacity ?? '—' }}</td>
                      <td class="num">{{ resource.bufferBeforeMinutes ?? 0 }}</td>
                      <td class="num">{{ resource.bufferAfterMinutes ?? 0 }}</td>
                      <td>
                        <UBadge
                          :color="resource.active === false ? 'neutral' : 'success'"
                          variant="soft"
                        >
                          {{ resource.active === false ? 'Tạm ngưng' : 'Đang dùng' }}
                        </UBadge>
                      </td>
                      <td>
                        <div class="flex gap-1">
                          <UButton
                            size="xs"
                            color="neutral"
                            variant="soft"
                            @click="startEditResource(resource)"
                          >
                            Sửa
                          </UButton>
                          <UButton
                            size="xs"
                            color="neutral"
                            variant="ghost"
                            :loading="busy === `resource-toggle-${resource.id}`"
                            :disabled="busy !== null"
                            @click="toggleResourceActive(resource)"
                          >
                            {{ resource.active === false ? 'Kích hoạt' : 'Tạm ngưng' }}
                          </UButton>
                        </div>
                      </td>
                    </tr>
                  </tbody>
                </table>
              </div>
            </PlanningState>
          </div>

          <form
            class="mt-5 grid gap-3 rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5 sm:grid-cols-3"
            @submit.prevent="saveResource"
          >
            <h3 class="font-semibold sm:col-span-3">
              {{ editingResourceId ? 'Sửa tài nguyên' : 'Thêm tài nguyên' }}
            </h3>
            <div>
              <label class="wh-label" for="resource-name">Tên *</label>
              <input id="resource-name" v-model="resourceForm.name" type="text" class="wh-input" />
            </div>
            <div>
              <label class="wh-label" for="resource-kind">Loại</label>
              <select id="resource-kind" v-model="resourceForm.kind" class="wh-input">
                <option
                  v-for="option in resourceKindOptions"
                  :key="option.value"
                  :value="option.value"
                >
                  {{ option.label }}
                </option>
              </select>
            </div>
            <div>
              <label class="wh-label" for="resource-capacity">Sức chứa</label>
              <input
                id="resource-capacity"
                v-model="resourceForm.capacity"
                type="number"
                min="0"
                class="wh-input"
              />
            </div>
            <div>
              <label class="wh-label" for="resource-buffer-before">Đệm trước (phút)</label>
              <input
                id="resource-buffer-before"
                v-model="resourceForm.bufferBeforeMinutes"
                type="number"
                min="0"
                class="wh-input"
              />
            </div>
            <div>
              <label class="wh-label" for="resource-buffer-after">Đệm sau (phút)</label>
              <input
                id="resource-buffer-after"
                v-model="resourceForm.bufferAfterMinutes"
                type="number"
                min="0"
                class="wh-input"
              />
            </div>
            <label class="flex items-end gap-2 pb-2 text-sm">
              <input v-model="resourceForm.active" type="checkbox" />
              Đang dùng
            </label>
            <div class="flex gap-2 sm:col-span-3">
              <UButton
                type="submit"
                color="primary"
                :loading="busy === 'resource-save'"
                :disabled="busy !== null"
              >
                {{ editingResourceId ? 'Lưu thay đổi' : 'Thêm tài nguyên' }}
              </UButton>
              <UButton
                v-if="editingResourceId"
                type="button"
                color="neutral"
                variant="ghost"
                @click="resetResourceForm"
              >
                Huỷ sửa
              </UButton>
            </div>
          </form>
        </div>

        <div>
          <h2 class="text-2xl font-bold">Khoảng khóa lịch</h2>
          <p class="mt-1 text-(--wh-text-muted)">
            Ngày nghỉ, bảo trì, lịch riêng… Trong khoảng này tài nguyên
            (hoặc toàn bộ gian hàng) không nhận đặt lịch.
          </p>
          <UAlert
            v-if="blackoutsError"
            class="mt-4"
            color="error"
            variant="soft"
            icon="i-lucide-circle-alert"
            :title="errorMessage(blackoutsError, 'Không tải được khoảng khóa lịch.')"
            role="alert"
          />
          <ul v-else-if="blackouts.length > 0" class="mt-4 space-y-2 text-sm">
            <li
              v-for="blackout in blackouts"
              :key="blackout.id"
              class="flex flex-wrap items-center gap-2 rounded-xl border border-(--wh-border) bg-(--wh-surface) px-4 py-3"
            >
              <span class="font-medium">{{ resourceName(blackout.resourceId) }}</span>
              <span class="text-(--wh-text-muted)">
                {{ formatDateTime(blackout.startsAt) }} – {{ formatDateTime(blackout.endsAt) }}
                <template v-if="blackout.reason"> · {{ blackout.reason }}</template>
              </span>
              <UButton
                class="ml-auto"
                size="xs"
                color="error"
                variant="soft"
                :loading="busy === `blackout-delete-${blackout.id}`"
                :disabled="busy !== null"
                @click="deleteBlackout(blackout)"
              >
                Xóa
              </UButton>
            </li>
          </ul>
          <p v-else class="mt-3 text-sm text-(--wh-text-muted)">
            Chưa có khoảng khóa lịch nào.
          </p>
          <form
            class="mt-4 grid gap-3 rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5 sm:grid-cols-2"
            @submit.prevent="saveBlackout"
          >
            <div>
              <label class="wh-label" for="blackout-resource">Tài nguyên</label>
              <select id="blackout-resource" v-model="blackoutForm.resourceId" class="wh-input">
                <option value="">Toàn bộ gian hàng</option>
                <option v-for="resource in resources" :key="resource.id" :value="resource.id">
                  {{ resource.name ?? 'Tài nguyên' }}
                </option>
              </select>
            </div>
            <div>
              <label class="wh-label" for="blackout-reason">Lý do</label>
              <input id="blackout-reason" v-model="blackoutForm.reason" type="text" class="wh-input" />
            </div>
            <div>
              <label class="wh-label" for="blackout-start">Bắt đầu *</label>
              <input
                id="blackout-start"
                v-model="blackoutForm.startsAt"
                type="datetime-local"
                class="wh-input"
              />
            </div>
            <div>
              <label class="wh-label" for="blackout-end">Kết thúc *</label>
              <input
                id="blackout-end"
                v-model="blackoutForm.endsAt"
                type="datetime-local"
                class="wh-input"
              />
            </div>
            <div class="sm:col-span-2">
              <UButton
                type="submit"
                color="primary"
                :loading="busy === 'blackout-save'"
                :disabled="busy !== null"
              >
                Thêm khoảng khóa lịch
              </UButton>
            </div>
          </form>
        </div>

        <div>
          <h2 class="text-2xl font-bold">Kiểm tra lịch trống</h2>
          <form
            class="mt-4 grid gap-3 rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5 sm:grid-cols-3"
            @submit.prevent="checkAvailability"
          >
            <div>
              <label class="wh-label" for="availability-resource">Tài nguyên</label>
              <select
                id="availability-resource"
                v-model="availabilityForm.resourceId"
                class="wh-input"
              >
                <option value="">Mọi tài nguyên</option>
                <option v-for="resource in resources" :key="resource.id" :value="resource.id">
                  {{ resource.name ?? 'Tài nguyên' }}
                </option>
              </select>
            </div>
            <div>
              <label class="wh-label" for="availability-from">Từ *</label>
              <input
                id="availability-from"
                v-model="availabilityForm.from"
                type="datetime-local"
                class="wh-input"
              />
            </div>
            <div>
              <label class="wh-label" for="availability-to">Đến *</label>
              <input
                id="availability-to"
                v-model="availabilityForm.to"
                type="datetime-local"
                class="wh-input"
              />
            </div>
            <div class="sm:col-span-3">
              <UButton
                type="submit"
                color="primary"
                icon="i-lucide-calendar-search"
                :loading="busy === 'availability'"
                :disabled="busy !== null"
              >
                Kiểm tra
              </UButton>
            </div>
          </form>
          <UAlert
            v-if="availabilityError"
            class="mt-4"
            color="error"
            variant="soft"
            icon="i-lucide-circle-alert"
            :title="availabilityError"
            role="alert"
          />
          <UAlert
            v-else-if="availabilityResult"
            class="mt-4"
            :color="availabilityResult.available ? 'success' : 'warning'"
            variant="soft"
            :icon="
              availabilityResult.available
                ? 'i-lucide-circle-check'
                : 'i-lucide-calendar-x'
            "
            :title="
              availabilityResult.available
                ? 'Khoảng thời gian này còn trống'
                : 'Khoảng thời gian này đã có lịch trùng / bị khóa'
            "
          >
            <template
              v-if="(availabilityResult.conflicts?.length ?? 0) > 0"
              #description
            >
              <ul class="list-disc pl-5">
                <li
                  v-for="(conflict, index) in availabilityResult.conflicts"
                  :key="index"
                >
                  {{ conflictText(conflict) }}
                </li>
              </ul>
            </template>
          </UAlert>
        </div>
      </section>

      <!-- Booking policy -->
      <section
        v-else-if="activeTab === 'chinh-sach'"
        aria-labelledby="chinh-sach-heading"
        class="mt-8"
      >
        <h2 id="chinh-sach-heading" class="text-2xl font-bold">Chính sách đặt lịch</h2>
        <UAlert
          class="mt-4"
          color="warning"
          variant="soft"
          icon="i-lucide-triangle-alert"
          :title="`Các con số dưới đây là ${ASSUMED_DEFAULTS_LABEL}`"
          description="Tỉ lệ đặt cọc, thời gian giữ lịch, bậc hoàn tiền khi hủy, hoa hồng và cọc tài sản chưa được chốt chính thức. Hãy rà soát và chỉnh lại trước khi áp dụng thật."
        />
        <p v-if="policy?.assumedDefaults" class="mt-3">
          <UBadge color="warning" variant="soft">
            Đang dùng {{ ASSUMED_DEFAULTS_LABEL }}
          </UBadge>
        </p>
        <div class="mt-5">
          <PlanningState
            :loading="policyLoading"
            :error="policyError"
            error-fallback="Không tải được chính sách đặt lịch."
            @retry="loadPolicy"
          >
            <form
              class="grid gap-4 rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5 sm:grid-cols-2"
              @submit.prevent="savePolicy"
            >
              <div>
                <label class="wh-label" for="policy-deposit">
                  Tỉ lệ đặt cọc (%) — {{ ASSUMED_DEFAULTS_LABEL }}
                </label>
                <input
                  id="policy-deposit"
                  v-model="policyForm.depositPercent"
                  type="number"
                  min="0"
                  max="100"
                  class="wh-input"
                />
              </div>
              <div>
                <label class="wh-label" for="policy-hold">
                  Thời gian giữ lịch (giờ) — {{ ASSUMED_DEFAULTS_LABEL }}
                </label>
                <input
                  id="policy-hold"
                  v-model="policyForm.holdHours"
                  type="number"
                  min="0"
                  class="wh-input"
                />
              </div>
              <div>
                <label class="wh-label" for="policy-commission">
                  Hoa hồng nền tảng (%) — {{ ASSUMED_DEFAULTS_LABEL }}
                </label>
                <input
                  id="policy-commission"
                  v-model="policyForm.commissionPercent"
                  type="number"
                  min="0"
                  max="100"
                  class="wh-input"
                />
              </div>
              <div>
                <label class="wh-label" for="policy-asset-deposit">
                  Cọc tài sản / bảo đảm (%) — {{ ASSUMED_DEFAULTS_LABEL }}
                </label>
                <input
                  id="policy-asset-deposit"
                  v-model="policyForm.assetDepositPercent"
                  type="number"
                  min="0"
                  max="100"
                  class="wh-input"
                />
              </div>
              <div>
                <label class="wh-label" for="policy-four-eyes">
                  Ngưỡng duyệt 4 mắt hoàn tiền (₫) — {{ ASSUMED_DEFAULTS_LABEL }}
                </label>
                <input
                  id="policy-four-eyes"
                  v-model="policyForm.fourEyesThresholdVnd"
                  type="number"
                  min="0"
                  inputmode="numeric"
                  class="wh-input"
                />
                <p class="mt-1 text-xs text-(--wh-text-muted)">
                  Hoàn tiền từ ngưỡng này trở lên cần người thứ hai duyệt
                  (nguyên tắc 4 mắt).
                </p>
              </div>

              <fieldset class="sm:col-span-2">
                <legend class="wh-label">
                  Bậc hoàn tiền khi hủy — {{ ASSUMED_DEFAULTS_LABEL }}
                </legend>
                <p class="text-sm text-(--wh-text-muted)">
                  Ví dụ: hủy trước ít nhất 30 ngày được hoàn 80% số đã trả.
                </p>
                <div
                  v-for="(tier, index) in policyForm.cancellationTiers"
                  :key="index"
                  class="mt-2 flex flex-wrap items-end gap-2"
                >
                  <div>
                    <label class="wh-label" :for="`tier-days-${index}`">
                      Hủy trước ít nhất (ngày)
                    </label>
                    <input
                      :id="`tier-days-${index}`"
                      v-model="tier.minDaysBefore"
                      type="number"
                      min="0"
                      class="wh-input w-40"
                    />
                  </div>
                  <div>
                    <label class="wh-label" :for="`tier-refund-${index}`">
                      Hoàn (% số đã trả)
                    </label>
                    <input
                      :id="`tier-refund-${index}`"
                      v-model="tier.refundPercent"
                      type="number"
                      min="0"
                      max="100"
                      class="wh-input w-40"
                    />
                  </div>
                  <UButton
                    type="button"
                    color="error"
                    variant="ghost"
                    size="sm"
                    @click="policyForm.cancellationTiers.splice(index, 1)"
                  >
                    Xóa bậc
                  </UButton>
                </div>
                <UButton
                  type="button"
                  color="neutral"
                  variant="outline"
                  size="sm"
                  icon="i-lucide-plus"
                  class="mt-3"
                  @click="
                    policyForm.cancellationTiers.push({
                      minDaysBefore: '',
                      refundPercent: '',
                    })
                  "
                >
                  Thêm bậc hoàn tiền
                </UButton>
              </fieldset>

              <fieldset class="sm:col-span-2">
                <legend class="wh-label">Tài khoản nhận chuyển khoản (VietQR)</legend>
                <p class="text-sm text-(--wh-text-muted)">
                  {{ MONEY_MODEL_NOTE }} Mã VietQR trên lịch thanh toán của
                  cặp đôi sẽ trỏ về tài khoản này.
                </p>
                <div class="mt-2 grid gap-3 sm:grid-cols-3">
                  <div>
                    <label class="wh-label" for="policy-bank-bin">Mã ngân hàng (BIN)</label>
                    <input id="policy-bank-bin" v-model="policyForm.bankBin" type="text" class="wh-input" />
                  </div>
                  <div>
                    <label class="wh-label" for="policy-bank-account">Số tài khoản</label>
                    <input
                      id="policy-bank-account"
                      v-model="policyForm.bankAccountNo"
                      type="text"
                      class="wh-input"
                    />
                  </div>
                  <div>
                    <label class="wh-label" for="policy-bank-name">Chủ tài khoản</label>
                    <input
                      id="policy-bank-name"
                      v-model="policyForm.bankAccountName"
                      type="text"
                      class="wh-input"
                    />
                  </div>
                </div>
              </fieldset>

              <div class="sm:col-span-2">
                <UButton
                  type="submit"
                  color="primary"
                  :loading="busy === 'policy-save'"
                  :disabled="busy !== null"
                >
                  Lưu chính sách
                </UButton>
              </div>
            </form>
          </PlanningState>
        </div>
      </section>

      <!-- Payments & reconciliation -->
      <section
        v-else-if="activeTab === 'thanh-toan'"
        aria-labelledby="thanh-toan-heading"
        class="mt-8 space-y-10"
      >
        <div>
          <h2 id="thanh-toan-heading" class="text-2xl font-bold">Khoản phải thu</h2>
          <p class="mt-1 text-(--wh-text-muted)">
            {{ MONEY_MODEL_NOTE }} Khoản thu chỉ được ghi nhận khi tiền vào
            tài khoản và khớp mã đối soát — không xác nhận bằng ảnh chụp
            màn hình.
          </p>
          <UAlert
            v-if="receivablesError"
            class="mt-4"
            color="error"
            variant="soft"
            icon="i-lucide-circle-alert"
            :title="errorMessage(receivablesError, 'Không tải được khoản phải thu.')"
            role="alert"
          />
          <div
            v-else-if="receivables.length > 0"
            class="mt-4 overflow-x-auto rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
          >
            <table class="wh-table min-w-[760px]">
              <thead>
                <tr>
                  <th scope="col">Khoản</th>
                  <th scope="col">Mã đối soát</th>
                  <th scope="col">Hạn</th>
                  <th scope="col" class="num">Số tiền</th>
                  <th scope="col" class="num">Đã thu</th>
                  <th scope="col">Trạng thái</th>
                </tr>
              </thead>
              <tbody>
                <tr v-for="item in receivables" :key="item.id">
                  <td class="font-medium">
                    {{ item.label ?? receivableKindLabel(item.kind) }}
                    <span class="block text-xs font-normal text-(--wh-text-muted)">
                      {{ receivableKindLabel(item.kind) }}
                    </span>
                  </td>
                  <td class="font-mono text-sm">{{ item.reconciliationCode ?? '—' }}</td>
                  <td class="whitespace-nowrap">{{ formatDateTime(item.dueAt) }}</td>
                  <td class="num">{{ formatMoney(item.amountVnd) }}</td>
                  <td class="num">{{ formatMoney(item.paidVnd ?? 0) }}</td>
                  <td>
                    <UBadge
                      :color="item.status === 'paid' ? 'success' : 'warning'"
                      variant="soft"
                    >
                      {{ bookingSideStatusLabel(item.status) }}
                    </UBadge>
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
          <p v-else class="mt-3 text-sm text-(--wh-text-muted)">
            Chưa có khoản phải thu nào.
          </p>

          <form
            class="mt-5 grid gap-3 rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5 sm:grid-cols-2"
            @submit.prevent="submitManualPayment"
          >
            <h3 class="font-semibold sm:col-span-2">Ghi nhận thanh toán thủ công</h3>
            <p class="text-sm text-(--wh-text-muted) sm:col-span-2">
              Dùng khi khách trả tiền mặt hoặc chuyển khoản ngoài mã VietQR.
              Bắt buộc ghi chú bằng chứng (số phiếu thu, mã giao dịch…).
            </p>
            <div>
              <label class="wh-label" for="manual-receivable">Khoản phải thu *</label>
              <select id="manual-receivable" v-model="manualPaymentForm.receivableId" class="wh-input">
                <option value="">Chọn khoản phải thu</option>
                <option v-for="item in receivables" :key="item.id" :value="item.id">
                  {{ receivableLabel(item) }}
                </option>
              </select>
            </div>
            <div>
              <label class="wh-label" for="manual-amount">Số tiền (₫) *</label>
              <input
                id="manual-amount"
                v-model="manualPaymentForm.amountVnd"
                type="number"
                min="0"
                inputmode="numeric"
                class="wh-input"
              />
            </div>
            <div>
              <label class="wh-label" for="manual-method">Hình thức</label>
              <select id="manual-method" v-model="manualPaymentForm.method" class="wh-input">
                <option value="bank_transfer">Chuyển khoản</option>
                <option value="cash">Tiền mặt</option>
                <option value="card">Thẻ</option>
                <option value="other">Khác</option>
              </select>
            </div>
            <div>
              <label class="wh-label" for="manual-payer">Người trả</label>
              <input id="manual-payer" v-model="manualPaymentForm.payerName" type="text" class="wh-input" />
            </div>
            <div class="sm:col-span-2">
              <label class="wh-label" for="manual-evidence">Ghi chú bằng chứng *</label>
              <input
                id="manual-evidence"
                v-model="manualPaymentForm.evidenceNote"
                type="text"
                class="wh-input"
                placeholder="Ví dụ: phiếu thu PT-001, mã giao dịch ngân hàng…"
              />
            </div>
            <div class="sm:col-span-2">
              <UButton
                type="submit"
                color="primary"
                :loading="busy === 'manual-payment'"
                :disabled="busy !== null"
              >
                Ghi nhận thanh toán
              </UButton>
            </div>
          </form>
        </div>

        <div>
          <h2 class="text-2xl font-bold">Giao dịch ngân hàng</h2>
          <p class="mt-1 text-(--wh-text-muted)">
            Nhập giao dịch tiền vào tài khoản của bạn để hệ thống đối soát
            với mã đối soát trên lịch thanh toán.
          </p>
          <form
            class="mt-4 grid gap-3 rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5 sm:grid-cols-2"
            @submit.prevent="submitBankTransaction"
          >
            <div>
              <label class="wh-label" for="bank-tx-amount">Số tiền (₫) *</label>
              <input
                id="bank-tx-amount"
                v-model="bankTxForm.amountVnd"
                type="number"
                min="0"
                inputmode="numeric"
                class="wh-input"
              />
            </div>
            <div>
              <label class="wh-label" for="bank-tx-ref">Mã giao dịch ngân hàng *</label>
              <input id="bank-tx-ref" v-model="bankTxForm.bankRef" type="text" class="wh-input" />
            </div>
            <div>
              <label class="wh-label" for="bank-tx-content">Nội dung chuyển khoản *</label>
              <input id="bank-tx-content" v-model="bankTxForm.content" type="text" class="wh-input" />
            </div>
            <div>
              <label class="wh-label" for="bank-tx-occurred">Thời gian giao dịch *</label>
              <input
                id="bank-tx-occurred"
                v-model="bankTxForm.occurredAt"
                type="datetime-local"
                class="wh-input"
              />
            </div>
            <div class="sm:col-span-2">
              <UButton
                type="submit"
                color="primary"
                icon="i-lucide-import"
                :loading="busy === 'bank-tx'"
                :disabled="busy !== null"
              >
                Nhập giao dịch
              </UButton>
            </div>
          </form>
          <UAlert
            v-if="bankTransactionsError"
            class="mt-4"
            color="error"
            variant="soft"
            icon="i-lucide-circle-alert"
            :title="errorMessage(bankTransactionsError, 'Không tải được giao dịch ngân hàng.')"
            role="alert"
          />
          <ul v-else-if="bankTransactions.length > 0" class="mt-4 space-y-2 text-sm">
            <li
              v-for="tx in bankTransactions"
              :key="tx.id"
              class="flex flex-wrap items-center gap-2 rounded-xl border border-(--wh-border) bg-(--wh-surface) px-4 py-3"
            >
              <span class="font-semibold">{{ formatMoney(tx.amountVnd) }}</span>
              <span class="min-w-0 flex-1 truncate">{{ tx.content ?? '—' }}</span>
              <span class="text-(--wh-text-muted)">
                {{ tx.bankRef ?? '' }} · {{ formatDateTime(tx.occurredAt) }}
              </span>
              <UBadge color="neutral" variant="soft">
                {{ bookingSideStatusLabel(tx.status) }}
              </UBadge>
            </li>
          </ul>
          <p v-else class="mt-3 text-sm text-(--wh-text-muted)">
            Chưa có giao dịch ngân hàng nào được nhập.
          </p>
        </div>

        <div>
          <h2 class="text-2xl font-bold">Hàng đợi đối soát</h2>
          <p class="mt-1 text-(--wh-text-muted)">
            Giao dịch chưa tự khớp được với khoản phải thu nào. Chọn khoản
            đúng và ghi lý do để xử lý thủ công.
          </p>
          <UAlert
            v-if="reconciliationError"
            class="mt-4"
            color="error"
            variant="soft"
            icon="i-lucide-circle-alert"
            :title="errorMessage(reconciliationError, 'Không tải được hàng đợi đối soát.')"
            role="alert"
          />
          <ul v-else-if="reconciliationCases.length > 0" class="mt-4 space-y-3">
            <li
              v-for="item in reconciliationCases"
              :key="item.id"
              class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
            >
              <p class="flex flex-wrap items-center gap-2">
                <span class="font-semibold">{{ formatMoney(item.amountVnd) }}</span>
                <UBadge color="warning" variant="soft">
                  {{ bookingSideStatusLabel(item.status) }}
                </UBadge>
                <span class="text-sm text-(--wh-text-muted)">
                  {{ formatDateTime(item.createdAt) }}
                </span>
              </p>
              <p v-if="item.content" class="mt-1 text-sm">
                Nội dung: <span class="font-mono">{{ item.content }}</span>
              </p>
              <p v-if="item.reason" class="mt-1 text-sm text-(--wh-text-muted)">
                {{ item.reason }}
              </p>
              <div class="mt-3 grid gap-3 sm:grid-cols-2">
                <div>
                  <label class="wh-label" :for="`recon-receivable-${item.id}`">
                    Khoản phải thu khớp *
                  </label>
                  <select
                    :id="`recon-receivable-${item.id}`"
                    v-model="resolveFormFor(item.id).receivableId"
                    class="wh-input"
                  >
                    <option value="">Chọn khoản phải thu</option>
                    <option v-for="receivable in receivables" :key="receivable.id" :value="receivable.id">
                      {{ receivableLabel(receivable) }}
                    </option>
                  </select>
                </div>
                <div>
                  <label class="wh-label" :for="`recon-reason-${item.id}`">Lý do *</label>
                  <input
                    :id="`recon-reason-${item.id}`"
                    v-model="resolveFormFor(item.id).reason"
                    type="text"
                    class="wh-input"
                  />
                </div>
              </div>
              <UButton
                class="mt-3"
                size="sm"
                color="primary"
                :loading="busy === `recon-${item.id}`"
                :disabled="busy !== null"
                @click="resolveCase(item)"
              >
                Xác nhận khớp
              </UButton>
            </li>
          </ul>
          <p v-else class="mt-3 text-sm text-(--wh-text-muted)">
            Không có ca đối soát nào đang chờ. Mọi giao dịch đã khớp.
          </p>
        </div>
      </section>

      <!-- Refunds -->
      <section
        v-else-if="activeTab === 'hoan-tien'"
        aria-labelledby="hoan-tien-heading"
        class="mt-8"
      >
        <h2 id="hoan-tien-heading" class="text-2xl font-bold">Hoàn tiền</h2>
        <p class="mt-1 max-w-2xl text-(--wh-text-muted)">
          Duyệt và ghi nhận chi hoàn tiền theo mã yêu cầu hoàn tiền (mã này
          nằm trong yêu cầu hủy của đặt lịch). Hoàn tiền từ ngưỡng 4 mắt trở
          lên cần người thứ hai duyệt — ngưỡng hiện là
          {{ ASSUMED_DEFAULTS_LABEL }}. {{ MONEY_MODEL_NOTE }}
        </p>
        <div class="mt-5 grid gap-3 rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5 sm:grid-cols-2">
          <div>
            <label class="wh-label" for="refund-id">Mã yêu cầu hoàn tiền *</label>
            <input id="refund-id" v-model="refundForm.refundId" type="text" class="wh-input" />
          </div>
          <div>
            <label class="wh-label" for="refund-bank-ref">
              Mã giao dịch ngân hàng khi chi hoàn
            </label>
            <input id="refund-bank-ref" v-model="refundForm.bankRef" type="text" class="wh-input" />
          </div>
          <div class="flex flex-wrap gap-2 sm:col-span-2">
            <UButton
              color="primary"
              :loading="busy === 'refund-approve'"
              :disabled="busy !== null"
              @click="decideRefund('approve')"
            >
              Duyệt hoàn tiền
            </UButton>
            <UButton
              color="neutral"
              variant="outline"
              :loading="busy === 'refund-reject'"
              :disabled="busy !== null"
              @click="decideRefund('reject')"
            >
              Từ chối
            </UButton>
            <UButton
              color="success"
              variant="soft"
              icon="i-lucide-banknote"
              :loading="busy === 'refund-pay'"
              :disabled="busy !== null"
              @click="payRefund"
            >
              Ghi nhận đã chi hoàn
            </UButton>
          </div>
        </div>
      </section>

      <!-- Commissions & payouts -->
      <section
        v-else-if="activeTab === 'hoa-hong'"
        aria-labelledby="hoa-hong-heading"
        class="mt-8 space-y-10"
      >
        <div>
          <h2 id="hoa-hong-heading" class="text-2xl font-bold">
            Sao kê hoa hồng theo tháng
          </h2>
          <p class="mt-1 text-(--wh-text-muted)">
            Tỉ lệ hoa hồng là {{ ASSUMED_DEFAULTS_LABEL }}.
            {{ MONEY_MODEL_NOTE }}
          </p>
          <div class="mt-4 flex flex-wrap items-end gap-3">
            <div>
              <label class="wh-label" for="statement-period">Tháng (YYYY-MM)</label>
              <input
                id="statement-period"
                v-model="statementPeriod"
                type="month"
                class="wh-input w-48"
              />
            </div>
            <UButton color="primary" @click="loadStatement">Xem sao kê</UButton>
          </div>
          <UAlert
            v-if="statementError"
            class="mt-4"
            color="error"
            variant="soft"
            icon="i-lucide-circle-alert"
            :title="errorMessage(statementError, 'Không tải được sao kê hoa hồng.')"
            role="alert"
          />
          <template v-else-if="statement">
            <dl class="mt-5 grid gap-3 sm:grid-cols-4">
              <div class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-4">
                <dt class="text-sm text-(--wh-text-muted)">Tổng giá trị đặt lịch</dt>
                <dd class="mt-1 text-xl font-bold">{{ formatMoney(statement.grossVnd) }}</dd>
              </div>
              <div class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-4">
                <dt class="text-sm text-(--wh-text-muted)">
                  Hoa hồng ({{ ASSUMED_DEFAULTS_LABEL }})
                </dt>
                <dd class="mt-1 text-xl font-bold">{{ formatMoney(statement.commissionVnd) }}</dd>
              </div>
              <div class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-4">
                <dt class="text-sm text-(--wh-text-muted)">Thu hồi (clawback)</dt>
                <dd class="mt-1 text-xl font-bold">{{ formatMoney(statement.clawbackVnd) }}</dd>
              </div>
              <div class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-4">
                <dt class="text-sm text-(--wh-text-muted)">Thực nhận</dt>
                <dd class="mt-1 text-xl font-bold text-(--wh-brand)">
                  {{ formatMoney(statement.netVnd) }}
                </dd>
              </div>
            </dl>
            <div
              v-if="(statement.items?.length ?? 0) > 0"
              class="mt-4 overflow-x-auto rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
            >
              <table class="wh-table min-w-[640px]">
                <thead>
                  <tr>
                    <th scope="col">Đặt lịch</th>
                    <th scope="col" class="num">Giá trị</th>
                    <th scope="col" class="num">Hoa hồng</th>
                    <th scope="col" class="num">Thu hồi</th>
                    <th scope="col" class="num">Thực nhận</th>
                    <th scope="col">Trạng thái</th>
                  </tr>
                </thead>
                <tbody>
                  <tr v-for="(item, index) in statement.items" :key="item.id ?? index">
                    <td>
                      <NuxtLink
                        v-if="item.bookingId"
                        :to="`/dat-lich/${item.bookingId}`"
                        class="hover:text-(--wh-brand)"
                      >
                        Xem đặt lịch
                      </NuxtLink>
                      <span v-else>—</span>
                    </td>
                    <td class="num">{{ formatMoney(item.grossVnd) }}</td>
                    <td class="num">{{ formatMoney(item.commissionVnd) }}</td>
                    <td class="num">{{ formatMoney(item.clawbackVnd) }}</td>
                    <td class="num">{{ formatMoney(item.netVnd) }}</td>
                    <td>{{ bookingSideStatusLabel(item.status) }}</td>
                  </tr>
                </tbody>
              </table>
            </div>
            <p v-else class="mt-3 text-sm text-(--wh-text-muted)">
              Tháng này chưa có dòng hoa hồng nào.
            </p>
          </template>
          <p v-else class="mt-3 text-sm text-(--wh-text-muted)">
            Chưa có sao kê cho tháng đã chọn.
          </p>
        </div>

        <div>
          <h2 class="text-2xl font-bold">Hoa hồng từng đặt lịch</h2>
          <UAlert
            v-if="commissionsError"
            class="mt-4"
            color="error"
            variant="soft"
            icon="i-lucide-circle-alert"
            :title="errorMessage(commissionsError, 'Không tải được hoa hồng.')"
            role="alert"
          />
          <ul v-else-if="commissions.length > 0" class="mt-4 space-y-2 text-sm">
            <li
              v-for="(item, index) in commissions"
              :key="item.id ?? index"
              class="flex flex-wrap items-center gap-2 rounded-xl border border-(--wh-border) bg-(--wh-surface) px-4 py-3"
            >
              <span>
                Giá trị {{ formatMoney(item.grossVnd) }} · hoa hồng
                {{ formatMoney(item.commissionVnd) }}
                <template v-if="item.clawbackVnd">
                  · thu hồi {{ formatMoney(item.clawbackVnd) }}
                </template>
                · thực nhận {{ formatMoney(item.netVnd) }}
              </span>
              <span class="ml-auto text-(--wh-text-muted)">
                {{ item.period ?? formatDateTime(item.createdAt) }}
              </span>
              <UBadge color="neutral" variant="soft">
                {{ bookingSideStatusLabel(item.status) }}
              </UBadge>
            </li>
          </ul>
          <p v-else class="mt-3 text-sm text-(--wh-text-muted)">
            Chưa có hoa hồng nào được ghi nhận.
          </p>
        </div>

        <div>
          <h2 class="text-2xl font-bold">Chi trả (payout)</h2>
          <form
            class="mt-4 grid gap-3 rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5 sm:grid-cols-3"
            @submit.prevent="submitPayout"
          >
            <div>
              <label class="wh-label" for="payout-amount">Số tiền (₫)</label>
              <input
                id="payout-amount"
                v-model="payoutForm.amountVnd"
                type="number"
                min="0"
                inputmode="numeric"
                class="wh-input"
              />
            </div>
            <div>
              <label class="wh-label" for="payout-period">Kỳ (YYYY-MM)</label>
              <input
                id="payout-period"
                v-model="payoutForm.period"
                type="month"
                class="wh-input"
                :placeholder="statementPeriod"
              />
            </div>
            <div>
              <label class="wh-label" for="payout-note">Ghi chú</label>
              <input id="payout-note" v-model="payoutForm.note" type="text" class="wh-input" />
            </div>
            <div class="sm:col-span-3">
              <UButton
                type="submit"
                color="primary"
                :loading="busy === 'payout-create'"
                :disabled="busy !== null"
              >
                Tạo yêu cầu chi trả
              </UButton>
            </div>
          </form>
          <UAlert
            v-if="payoutsError"
            class="mt-4"
            color="error"
            variant="soft"
            icon="i-lucide-circle-alert"
            :title="errorMessage(payoutsError, 'Không tải được danh sách chi trả.')"
            role="alert"
          />
          <ul v-else-if="payouts.length > 0" class="mt-4 space-y-2 text-sm">
            <li
              v-for="payout in payouts"
              :key="payout.id"
              class="flex flex-wrap items-center gap-2 rounded-xl border border-(--wh-border) bg-(--wh-surface) px-4 py-3"
            >
              <span class="font-semibold">{{ formatMoney(payout.amountVnd) }}</span>
              <span class="text-(--wh-text-muted)">
                {{ payout.period ?? '' }}
                <template v-if="payout.bankRef"> · {{ payout.bankRef }}</template>
                <template v-if="payout.note"> · {{ payout.note }}</template>
                · {{ formatDateTime(payout.createdAt) }}
              </span>
              <UBadge class="ml-auto" color="neutral" variant="soft">
                {{ bookingSideStatusLabel(payout.status) }}
              </UBadge>
            </li>
          </ul>
          <p v-else class="mt-3 text-sm text-(--wh-text-muted)">
            Chưa có chi trả nào.
          </p>
        </div>
      </section>
    </template>
  </div>
</template>
