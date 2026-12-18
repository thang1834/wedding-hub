/**
 * Booking contract (GĐ3): holds, bookings, e-contracts, payment
 * schedule / VietQR receivables, cancellation & reschedule requests,
 * disputes, vendor resources, booking policy, reconciliation,
 * commissions and payouts. Money is integer VND; dates are ISO
 * strings. Fields beyond the agreed contract are modelled
 * optional/nullable so pages render honestly whatever the backend
 * returns instead of assuming values exist. The API base URL already
 * includes `/api/v1`, so call sites use paths like `/bookings`.
 *
 * Money model: the couple transfers directly to the vendor; the
 * platform never holds the money. Deposit %, hold duration, refund
 * tiers and commission are assumed defaults until the business
 * decides — the UI must label them "mặc định giả định — chờ chốt".
 */

export type BookingStatus =
  | 'inquiry'
  | 'held'
  | 'deposit_pending'
  | 'confirmed'
  | 'in_progress'
  | 'completed'
  | 'cancelled'
  | 'no_show'
  | 'disputed';

export interface Booking {
  id: string;
  organizationId?: string | null;
  vendorName?: string | null;
  weddingProjectId?: string | null;
  quoteId?: string | null;
  status?: string | null;
  startsAt?: string | null;
  endsAt?: string | null;
  totalVnd?: number | null;
  paidVnd?: number | null;
  location?: string | null;
  createdAt?: string | null;
  [key: string]: unknown;
}

export interface BookingItem {
  id?: string;
  name?: string | null;
  quantity?: number | null;
  unitPriceVnd?: number | null;
  resourceId?: string | null;
  startsAt?: string | null;
  endsAt?: string | null;
  location?: string | null;
}

export interface BookingHistoryEntry {
  from?: string | null;
  to?: string | null;
  at?: string | null;
  by?: string | null;
  reason?: string | null;
}

export interface BookingContractSummary {
  id: string;
  status?: string | null;
  version?: number | null;
}

export interface BookingDetail extends Booking {
  items?: BookingItem[];
  history?: BookingHistoryEntry[];
  paymentsSummary?: {
    totalVnd?: number | null;
    paidVnd?: number | null;
    remainingVnd?: number | null;
  } | null;
  contract?: BookingContractSummary | null;
  holdExpiresAt?: string | null;
  holdId?: string | null;
  onsiteExtras?: OnsiteExtra[];
}

export interface Hold {
  id: string;
  organizationId?: string | null;
  resourceId?: string | null;
  weddingProjectId?: string | null;
  startsAt?: string | null;
  endsAt?: string | null;
  expiresAt?: string | null;
  remainingSeconds?: number | null;
  status?: string | null;
}

export interface ContractSignature {
  signerName?: string | null;
  role?: string | null;
  signedAt?: string | null;
}

export interface BookingContract {
  id: string;
  version?: number | null;
  body?: string | null;
  bodyHash?: string | null;
  status?: string | null;
  signatures?: ContractSignature[];
}

export interface ContractOtpResult {
  expiresAt?: string | null;
  /** Only present outside production; the UI labels it "mã dev". */
  devOtp?: string | null;
}

export type ReceivableKind =
  | 'deposit'
  | 'prepayment'
  | 'remaining'
  | 'security_deposit';

export interface Receivable {
  id: string;
  bookingId?: string | null;
  kind?: string | null;
  label?: string | null;
  amountVnd?: number | null;
  paidVnd?: number | null;
  status?: string | null;
  dueAt?: string | null;
  reconciliationCode?: string | null;
  vendorName?: string | null;
  [key: string]: unknown;
}

export interface PaymentSchedule {
  items?: Receivable[];
}

export interface VietQrInfo {
  payload?: string | null;
  reconciliationCode?: string | null;
  amountVnd?: number | null;
  bankBin?: string | null;
  bankAccountNo?: string | null;
  bankAccountName?: string | null;
}

export interface CancelRequestResult {
  id: string;
  refundVnd?: number | null;
  creditVnd?: number | null;
  tierPercent?: number | null;
  paidVnd?: number | null;
  status?: string | null;
  reason?: string | null;
  createdAt?: string | null;
  [key: string]: unknown;
}

export interface RescheduleRequestResult {
  id: string;
  newStartsAt?: string | null;
  newEndsAt?: string | null;
  reason?: string | null;
  status?: string | null;
  [key: string]: unknown;
}

export interface Dispute {
  id: string;
  bookingId?: string | null;
  title?: string | null;
  description?: string | null;
  evidenceUrls?: string[];
  status?: string | null;
  resolution?: string | null;
  refundVnd?: number | null;
  createdAt?: string | null;
  vendorName?: string | null;
  [key: string]: unknown;
}

export interface OnsiteExtra {
  id: string;
  name?: string | null;
  quantity?: number | null;
  unitPriceVnd?: number | null;
  status?: string | null;
  confirmedAt?: string | null;
  [key: string]: unknown;
}

export type ResourceKind =
  | 'staff'
  | 'hall'
  | 'studio_room'
  | 'dress'
  | 'car'
  | 'equipment'
  | 'other';

export interface VendorResource {
  id: string;
  organizationId?: string | null;
  name?: string | null;
  kind?: string | null;
  capacity?: number | null;
  bufferBeforeMinutes?: number | null;
  bufferAfterMinutes?: number | null;
  active?: boolean;
}

export interface BlackoutPeriod {
  id: string;
  resourceId?: string | null;
  startsAt?: string | null;
  endsAt?: string | null;
  reason?: string | null;
}

export interface AvailabilityResult {
  available?: boolean;
  conflicts?: Array<Record<string, unknown>>;
  [key: string]: unknown;
}

export interface CancellationTier {
  minDaysBefore: number;
  refundPercent: number;
}

export interface BookingPolicy {
  depositPercent?: number | null;
  holdHours?: number | null;
  cancellationTiers?: CancellationTier[];
  commissionPercent?: number | null;
  fourEyesThresholdVnd?: number | null;
  assetDepositPercent?: number | null;
  bankBin?: string | null;
  bankAccountNo?: string | null;
  bankAccountName?: string | null;
  /** True while the numbers are assumed defaults, not yet decided. */
  assumedDefaults?: boolean;
}

export interface BankTransaction {
  id: string;
  amountVnd?: number | null;
  content?: string | null;
  bankRef?: string | null;
  occurredAt?: string | null;
  status?: string | null;
  matchedReceivableId?: string | null;
  [key: string]: unknown;
}

export interface ReconciliationCase {
  id: string;
  bankTransactionId?: string | null;
  amountVnd?: number | null;
  content?: string | null;
  status?: string | null;
  reason?: string | null;
  suggestedReceivableId?: string | null;
  createdAt?: string | null;
  [key: string]: unknown;
}

export interface Refund {
  id: string;
  bookingId?: string | null;
  organizationId?: string | null;
  vendorName?: string | null;
  amountVnd?: number | null;
  refundVnd?: number | null;
  status?: string | null;
  reason?: string | null;
  bankRef?: string | null;
  createdAt?: string | null;
  [key: string]: unknown;
}

export interface CommissionEntry {
  id?: string;
  bookingId?: string | null;
  grossVnd?: number | null;
  commissionVnd?: number | null;
  clawbackVnd?: number | null;
  netVnd?: number | null;
  status?: string | null;
  period?: string | null;
  createdAt?: string | null;
  [key: string]: unknown;
}

export interface CommissionStatement {
  period?: string | null;
  grossVnd?: number | null;
  commissionVnd?: number | null;
  clawbackVnd?: number | null;
  netVnd?: number | null;
  items?: CommissionEntry[];
}

export interface Payout {
  id: string;
  amountVnd?: number | null;
  status?: string | null;
  bankRef?: string | null;
  period?: string | null;
  note?: string | null;
  createdAt?: string | null;
  [key: string]: unknown;
}

export interface WaitlistEntry {
  id: string;
  organizationId?: string | null;
  resourceId?: string | null;
  desiredStartsAt?: string | null;
  desiredEndsAt?: string | null;
  note?: string | null;
  status?: string | null;
}
