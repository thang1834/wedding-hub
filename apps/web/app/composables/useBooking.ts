import type {
  AvailabilityResult,
  BankTransaction,
  BlackoutPeriod,
  Booking,
  BookingContract,
  BookingDetail,
  BookingPolicy,
  CancelRequestResult,
  CommissionEntry,
  CommissionStatement,
  ContractOtpResult,
  Dispute,
  Hold,
  OnsiteExtra,
  PaymentSchedule,
  Payout,
  Receivable,
  ReconciliationCase,
  Refund,
  RescheduleRequestResult,
  VendorResource,
  VietQrInfo,
  WaitlistEntry,
} from '~/types/booking';

/**
 * Booking helpers (GĐ3): Vietnamese status labels, assumed-default
 * labelling, countdown formatting and typed wrappers around the
 * booking API. Money/date formatting is reused from utils/planning
 * (`formatMoney`, `formatDateTime`, auto-imported) — do not duplicate.
 *
 * Deposit %, hold duration, refund tiers and commission are assumed
 * defaults until the business decides: wherever they are shown, label
 * them with ASSUMED_DEFAULTS_LABEL and never present them as decided.
 */

export const ASSUMED_DEFAULTS_LABEL = 'mặc định giả định — chờ chốt';

export const MONEY_MODEL_NOTE =
  'Bạn chuyển khoản thẳng cho nhà cung cấp; nền tảng không giữ tiền.';

export const bookingStatusOptions = [
  { label: 'Chờ xác nhận', value: 'inquiry' },
  { label: 'Đang giữ lịch', value: 'held' },
  { label: 'Chờ đặt cọc', value: 'deposit_pending' },
  { label: 'Đã xác nhận', value: 'confirmed' },
  { label: 'Đang thực hiện', value: 'in_progress' },
  { label: 'Hoàn thành', value: 'completed' },
  { label: 'Đã hủy', value: 'cancelled' },
  { label: 'Không đến', value: 'no_show' },
  { label: 'Đang tranh chấp', value: 'disputed' },
];

const bookingStatusLabels: Record<string, string> = Object.fromEntries(
  bookingStatusOptions.map((option) => [option.value, option.label]),
);

export function bookingStatusLabel(status?: string | null): string {
  if (!status) return '—';
  return bookingStatusLabels[status] ?? prettifySlug(status);
}

export function bookingStatusColor(
  status?: string | null,
): 'primary' | 'success' | 'warning' | 'error' | 'neutral' {
  switch (status) {
    case 'confirmed':
    case 'completed':
      return 'success';
    case 'held':
    case 'deposit_pending':
    case 'inquiry':
      return 'warning';
    case 'cancelled':
    case 'no_show':
    case 'disputed':
      return 'error';
    case 'in_progress':
      return 'primary';
    default:
      return 'neutral';
  }
}

/** Statuses after which a booking no longer changes on its own. */
export const terminalBookingStatuses = ['completed', 'cancelled', 'no_show'];

export function isTerminalBooking(status?: string | null): boolean {
  return Boolean(status) && terminalBookingStatuses.includes(status!);
}

const receivableKindLabels: Record<string, string> = {
  deposit: 'Đặt cọc',
  prepayment: 'Thanh toán trước',
  remaining: 'Phần còn lại',
  security_deposit: 'Cọc tài sản / bảo đảm',
};

export function receivableKindLabel(kind?: string | null): string {
  if (!kind) return 'Khoản thanh toán';
  return receivableKindLabels[kind] ?? prettifySlug(kind);
}

const genericStatusLabels: Record<string, string> = {
  pending: 'Đang chờ',
  awaiting_payment: 'Chờ thanh toán',
  unpaid: 'Chưa thanh toán',
  partially_paid: 'Đã thanh toán một phần',
  paid: 'Đã thanh toán',
  overdue: 'Quá hạn',
  waived: 'Đã miễn',
  refunded: 'Đã hoàn tiền',
  draft: 'Bản nháp',
  sent: 'Đã gửi',
  signed: 'Đã ký',
  partially_signed: 'Đã ký một phần',
  fully_signed: 'Đã ký đủ',
  active: 'Đang hiệu lực',
  expired: 'Đã hết hạn',
  released: 'Đã nhả lịch',
  converted: 'Đã chuyển thành đặt lịch',
  approved: 'Đã duyệt',
  rejected: 'Đã từ chối',
  open: 'Đang mở',
  resolved: 'Đã xử lý',
  closed: 'Đã đóng',
  confirmed: 'Đã xác nhận',
  matched: 'Đã đối soát khớp',
  unmatched: 'Chưa khớp',
  needs_review: 'Cần kiểm tra',
  processing: 'Đang xử lý',
  completed: 'Hoàn thành',
  cancelled: 'Đã hủy',
  canceled: 'Đã hủy',
  failed: 'Thất bại',
  clawback: 'Thu hồi hoa hồng',
};

/** Vietnamese label for the many small status enums around bookings. */
export function bookingSideStatusLabel(status?: string | null): string {
  if (!status) return '—';
  return genericStatusLabels[status] ?? prettifySlug(status);
}

export const resourceKindOptions = [
  { label: 'Nhân sự', value: 'staff' },
  { label: 'Sảnh / hội trường', value: 'hall' },
  { label: 'Phòng studio', value: 'studio_room' },
  { label: 'Váy / trang phục', value: 'dress' },
  { label: 'Xe', value: 'car' },
  { label: 'Thiết bị', value: 'equipment' },
  { label: 'Khác', value: 'other' },
];

const resourceKindLabels: Record<string, string> = Object.fromEntries(
  resourceKindOptions.map((option) => [option.value, option.label]),
);

export function resourceKindLabel(kind?: string | null): string {
  if (!kind) return '—';
  return resourceKindLabels[kind] ?? prettifySlug(kind);
}

/** Normalise list payloads: bare array or `{ items: [...] }`. */
export function bookingList<T>(
  payload: T[] | { items?: T[] } | null | undefined,
): T[] {
  if (Array.isArray(payload)) return payload;
  return payload?.items ?? [];
}

/** Whole seconds from `nowMs` until the ISO instant (negative = past). */
export function remainingSecondsUntil(
  iso?: string | null,
  nowMs: number = Date.now(),
): number | null {
  const target = parseDate(iso);
  if (!target) return null;
  return Math.floor((target.getTime() - nowMs) / 1000);
}

/** "2 giờ 05 phút 09 giây" / "05 phút 09 giây" / "09 giây". */
export function countdownText(totalSeconds?: number | null): string {
  if (totalSeconds === null || totalSeconds === undefined) return '—';
  if (totalSeconds <= 0) return 'Đã hết hạn';
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = totalSeconds % 60;
  const pad = (n: number) => String(n).padStart(2, '0');
  if (hours > 0) return `${hours} giờ ${pad(minutes)} phút ${pad(seconds)} giây`;
  if (minutes > 0) return `${pad(minutes)} phút ${pad(seconds)} giây`;
  return `${pad(seconds)} giây`;
}

/** Copy text to the clipboard; false when the browser refuses. */
export async function copyToClipboard(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return false;
  }
}

/**
 * Typed wrappers for the GĐ3 booking API. Paths omit `/api/v1`
 * (the configured base URL already includes it). Callers handle
 * errors with `errorMessage` and render empty states defensively.
 */
export function useBookingApi() {
  const api = useApi();

  return {
    // --- Quotes -> booking -------------------------------------------------
    approveQuote: (quoteId: string) =>
      api.post(`/quotes/${quoteId}/approve`, {}),
    rejectQuote: (quoteId: string) =>
      api.post(`/quotes/${quoteId}/reject`, {}),

    // --- Holds -------------------------------------------------------------
    createHold: (body: {
      organizationId: string;
      resourceId: string;
      startsAt: string;
      endsAt: string;
      weddingProjectId?: string;
    }) => api.post<Hold>('/holds', body),
    getHold: (holdId: string) => api.get<Hold>(`/holds/${holdId}`),
    extendHold: (holdId: string) =>
      api.post<Hold>(`/holds/${holdId}/extend`, {}),
    releaseHold: (holdId: string) =>
      api.request(`/holds/${holdId}`, { method: 'DELETE' }),

    // --- Bookings ----------------------------------------------------------
    listBookings: (query?: { organizationId?: string; status?: string }) =>
      api.get<Booking[] | { items: Booking[] }>('/bookings', { query }),
    getBooking: (bookingId: string) =>
      api.get<BookingDetail>(`/bookings/${bookingId}`),
    createBooking: (body: {
      quoteId: string;
      holdId?: string;
      weddingProjectId: string;
      startsAt: string;
      endsAt: string;
      items?: Array<Record<string, unknown>>;
      location?: string;
      couponCode?: string;
    }) => api.post<Booking>('/bookings', body),
    transitionBooking: (
      bookingId: string,
      body: { to: string; reason?: string },
    ) => api.post<Booking>(`/bookings/${bookingId}/transition`, body),
    completeBooking: (bookingId: string) =>
      api.post<Booking>(`/bookings/${bookingId}/complete`, {}),
    acceptBooking: (bookingId: string) =>
      api.post<Booking>(`/bookings/${bookingId}/accept`, {}),
    reviewBooking: (
      bookingId: string,
      body: { rating: number; body: string },
    ) => api.post(`/bookings/${bookingId}/review`, body),

    // --- Contract ----------------------------------------------------------
    createContract: (bookingId: string) =>
      api.post<BookingContract>(`/bookings/${bookingId}/contract`, {}),
    getContract: (contractId: string) =>
      api.get<BookingContract>(`/contracts/${contractId}`),
    requestContractOtp: (contractId: string) =>
      api.post<ContractOtpResult>(`/contracts/${contractId}/otp`, {}),
    signContract: (
      contractId: string,
      body: { otp: string; signerName: string; agree: true },
    ) => api.post<BookingContract>(`/contracts/${contractId}/sign`, body),

    // --- Payments ----------------------------------------------------------
    paymentSchedule: (bookingId: string) =>
      api.get<PaymentSchedule>(`/bookings/${bookingId}/payment-schedule`),
    receivableVietQr: (receivableId: string) =>
      api.get<VietQrInfo>(`/receivables/${receivableId}/vietqr`),
    manualPayment: (
      receivableId: string,
      body: {
        amountVnd: number;
        method: string;
        evidenceNote: string;
        payerName?: string;
      },
    ) => api.post(`/receivables/${receivableId}/manual-payments`, body),

    // --- Change requests, disputes, extras, waitlist -----------------------
    cancelRequest: (
      bookingId: string,
      body: {
        reason: string;
        incurredCostsVnd?: number;
        evidenceNote?: string;
      },
    ) =>
      api.post<CancelRequestResult>(
        `/bookings/${bookingId}/cancel-requests`,
        body,
      ),
    decideChangeRequest: (
      bookingId: string,
      changeId: string,
      body: { decision: 'approve' | 'reject'; mode: 'refund' | 'credit' },
    ) =>
      api.post(
        `/bookings/${bookingId}/change-requests/${changeId}/decide`,
        body,
      ),
    rescheduleRequest: (
      bookingId: string,
      body: { newStartsAt: string; newEndsAt: string; reason: string },
    ) =>
      api.post<RescheduleRequestResult>(
        `/bookings/${bookingId}/reschedule-requests`,
        body,
      ),
    listDisputes: (bookingId: string) =>
      api.get<Dispute[] | { items: Dispute[] }>(
        `/bookings/${bookingId}/disputes`,
      ),
    createDispute: (
      bookingId: string,
      body: { title: string; description: string; evidenceUrls: string[] },
    ) => api.post<Dispute>(`/bookings/${bookingId}/disputes`, body),
    createOnsiteExtra: (
      bookingId: string,
      body: { name: string; quantity: number; unitPriceVnd: number },
    ) =>
      api.post<OnsiteExtra>(`/bookings/${bookingId}/onsite-extras`, body),
    confirmOnsiteExtra: (bookingId: string, extraId: string) =>
      api.post(`/bookings/${bookingId}/onsite-extras/${extraId}/confirm`, {}),
    joinWaitlist: (body: {
      organizationId: string;
      resourceId?: string;
      desiredStartsAt: string;
      desiredEndsAt: string;
      note?: string;
    }) => api.post<WaitlistEntry>('/waitlist-entries', body),

    // --- Vendor: resources, blackouts, availability, policy ----------------
    listResources: (orgId: string) =>
      api.get<VendorResource[] | { items: VendorResource[] }>(
        `/organizations/${orgId}/resources`,
      ),
    createResource: (
      orgId: string,
      body: {
        name: string;
        kind: string;
        capacity?: number;
        bufferBeforeMinutes?: number;
        bufferAfterMinutes?: number;
        active?: boolean;
      },
    ) => api.post<VendorResource>(`/organizations/${orgId}/resources`, body),
    updateResource: (
      orgId: string,
      resourceId: string,
      body: Record<string, unknown>,
    ) =>
      api.request<VendorResource>(
        `/organizations/${orgId}/resources/${resourceId}`,
        { method: 'PATCH', body },
      ),
    listBlackouts: (orgId: string) =>
      api.get<BlackoutPeriod[] | { items: BlackoutPeriod[] }>(
        `/organizations/${orgId}/blackout-periods`,
      ),
    createBlackout: (
      orgId: string,
      body: {
        resourceId?: string;
        startsAt: string;
        endsAt: string;
        reason?: string;
      },
    ) =>
      api.post<BlackoutPeriod>(
        `/organizations/${orgId}/blackout-periods`,
        body,
      ),
    deleteBlackout: (orgId: string, blackoutId: string) =>
      api.request(`/organizations/${orgId}/blackout-periods/${blackoutId}`, {
        method: 'DELETE',
      }),
    availability: (
      orgId: string,
      query: { resourceId?: string; from: string; to: string },
    ) =>
      api.get<AvailabilityResult>(`/organizations/${orgId}/availability`, {
        query,
      }),
    getBookingPolicy: (orgId: string) =>
      api.get<BookingPolicy>(`/organizations/${orgId}/booking-policy`),
    updateBookingPolicy: (orgId: string, body: BookingPolicy) =>
      api.request<BookingPolicy>(`/organizations/${orgId}/booking-policy`, {
        method: 'PUT',
        body,
      }),

    // --- Vendor: money -----------------------------------------------------
    listReceivables: (orgId: string) =>
      api.get<Receivable[] | { items: Receivable[] }>(
        `/organizations/${orgId}/receivables`,
      ),
    listBankTransactions: (orgId: string) =>
      api.get<BankTransaction[] | { items: BankTransaction[] }>(
        `/organizations/${orgId}/bank-transactions`,
      ),
    importBankTransaction: (
      orgId: string,
      body: {
        amountVnd: number;
        content: string;
        bankRef: string;
        occurredAt: string;
      },
    ) =>
      api.post<BankTransaction>(
        `/organizations/${orgId}/bank-transactions`,
        body,
      ),
    listReconciliationCases: (orgId: string) =>
      api.get<ReconciliationCase[] | { items: ReconciliationCase[] }>(
        `/organizations/${orgId}/reconciliation-cases`,
      ),
    resolveReconciliationCase: (
      orgId: string,
      caseId: string,
      body: { receivableId: string; reason: string },
    ) =>
      api.post(
        `/organizations/${orgId}/reconciliation-cases/${caseId}/resolve`,
        body,
      ),
    listCommissions: (orgId: string) =>
      api.get<CommissionEntry[] | { items: CommissionEntry[] }>(
        `/organizations/${orgId}/commissions`,
      ),
    commissionStatement: (orgId: string, period: string) =>
      api.get<CommissionStatement>(
        `/organizations/${orgId}/commission-statement`,
        { query: { period } },
      ),
    listPayouts: (orgId: string) =>
      api.get<Payout[] | { items: Payout[] }>(
        `/organizations/${orgId}/payouts`,
      ),
    createPayout: (orgId: string, body: Record<string, unknown>) =>
      api.post<Payout>(`/organizations/${orgId}/payouts`, body),

    // --- Refunds & admin ---------------------------------------------------
    approveRefund: (refundId: string, decision: 'approve' | 'reject') =>
      api.post(`/refunds/${refundId}/approve`, { decision }),
    payRefund: (refundId: string, bankRef: string) =>
      api.post(`/refunds/${refundId}/pay`, { bankRef }),
    adminRefunds: () =>
      api.get<Refund[] | { items: Refund[] }>('/admin/refunds'),
    adminDisputes: () =>
      api.get<Dispute[] | { items: Dispute[] }>('/admin/disputes'),
    resolveAdminDispute: (
      disputeId: string,
      body: { resolution: string; refundVnd?: number },
    ) => api.post(`/admin/disputes/${disputeId}/resolve`, body),
  };
}
