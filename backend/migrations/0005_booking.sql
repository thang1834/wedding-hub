-- Wedding Hub GĐ3 booking/commerce schema (features #53-#72).
--
-- Same JSONB aggregate pattern as GĐ1 planning (0003) and GĐ2 marketplace
-- (0004): typed columns carry identity, the isolation scope and
-- timestamps; the aggregate document lives in `payload` JSONB.
-- `scope_id` is the vendor organization for every GĐ3 kind; bookings
-- additionally carry payload.weddingProjectId + payload.coupleUserId so
-- the couple side is checked in the API layer before anything is exposed.
--
-- Money model (open decision, assumed default): the couple pays the
-- vendor directly (VietQR to the vendor's own bank account); the
-- platform never holds couple funds. Ledger rows only record movements
-- for reconciliation, commission accrual/clawback and statements.
--
-- Anti-double-booking (feature #55) is enforced twice: the API/store
-- layer takes a per-resource advisory lock inside a transaction and
-- re-checks overlap, and `resource_reservation_ranges` carries a GiST
-- exclusion constraint so two overlapping active reservations for one
-- resource cannot coexist even if application checks race.

CREATE EXTENSION IF NOT EXISTS btree_gist;

-- Bookable resources: staff, hall, studio room, dress, car, equipment
-- (feature #53). Payload carries kind, capacity, buffers and optional
-- workingHours {mon..sun: [{start, end}]}.
CREATE TABLE bookable_resources (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX bookable_resources_scope_idx ON bookable_resources (scope_id);

-- Blackout periods: leave, maintenance, venue closure (feature #53).
-- payload.resourceId NULL means the whole organization is blocked.
CREATE TABLE blackout_periods (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX blackout_periods_scope_idx ON blackout_periods (scope_id);

-- Vendor booking policy (features #54, #60, #65, #67): deposit/hold/
-- cancellation tiers/commission/four-eyes threshold/bank account.
-- One row per organization. Numeric defaults seeded by the API layer
-- are ASSUMED defaults from the policy doc proposals (hold 48h,
-- deposit 30%, refund tiers, commission 5%, four-eyes 5,000,000 VND)
-- until the owner chốt them; payload.assumedDefaults flags untouched
-- policies.
CREATE TABLE booking_policies (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX booking_policies_scope_idx ON booking_policies (scope_id);

-- Temporary holds with expiry (feature #54).
CREATE TABLE holds (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX holds_scope_idx ON holds (scope_id, created_at DESC);
CREATE INDEX holds_status_idx ON holds ((payload ->> 'status'));
CREATE INDEX holds_couple_idx ON holds ((payload ->> 'coupleUserId'));

-- Bookings (features #56, #57). Items, history and onsite extras are
-- embedded in the payload; payments/contracts/disputes are own kinds.
CREATE TABLE bookings (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX bookings_scope_idx ON bookings (scope_id, created_at DESC);
CREATE INDEX bookings_couple_idx ON bookings ((payload ->> 'coupleUserId'));
CREATE INDEX bookings_project_idx ON bookings ((payload ->> 'weddingProjectId'));
CREATE INDEX bookings_status_idx ON bookings ((payload ->> 'status'));
CREATE INDEX bookings_quote_idx ON bookings ((payload ->> 'quoteId'));

-- Cancel / reschedule change requests decided by the other party
-- (features #64, #65).
CREATE TABLE booking_change_requests (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX booking_change_requests_booking_idx
    ON booking_change_requests ((payload ->> 'bookingId'));

-- Electronic contracts (feature #59): versioned rendered body + SHA-256
-- hash, OTP signatures, view log. A signed contract is immutable;
-- appendices are new versions linked by payload.parentId.
CREATE TABLE contracts (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX contracts_booking_idx ON contracts ((payload ->> 'bookingId'));

-- Receivables: one row per payment milestone with its money kind
-- (deposit | prepayment | remaining | security_deposit, features
-- #60, #63) and a unique reconciliation code for VietQR (#61).
CREATE TABLE receivables (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX receivables_scope_idx ON receivables (scope_id, created_at DESC);
CREATE INDEX receivables_booking_idx ON receivables ((payload ->> 'bookingId'));
CREATE UNIQUE INDEX receivables_reconciliation_code_idx
    ON receivables ((payload ->> 'reconciliationCode'))
    WHERE payload ->> 'reconciliationCode' IS NOT NULL;

-- Bank transactions reported by the vendor / bank webhook (feature
-- #62). Dedupe is by (organization, bankRef): a transaction is never
-- applied twice, and screenshot proof is never accepted.
CREATE TABLE bank_transactions (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX bank_transactions_scope_idx
    ON bank_transactions (scope_id, created_at DESC);
CREATE UNIQUE INDEX bank_transactions_bank_ref_idx
    ON bank_transactions (scope_id, (payload ->> 'bankRef'))
    WHERE payload ->> 'bankRef' IS NOT NULL AND payload ->> 'bankRef' <> '';

-- Unmatched / amount-mismatched transactions awaiting manual assignment
-- with a recorded reason (feature #62).
CREATE TABLE reconciliation_cases (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX reconciliation_cases_scope_idx
    ON reconciliation_cases (scope_id, created_at DESC);
CREATE INDEX reconciliation_cases_status_idx
    ON reconciliation_cases ((payload ->> 'status'));

-- Refunds / credit balances computed from the policy snapshot tiers
-- (feature #65), with four-eyes approval above a threshold.
CREATE TABLE refunds (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX refunds_scope_idx ON refunds (scope_id, created_at DESC);
CREATE INDEX refunds_booking_idx ON refunds ((payload ->> 'bookingId'));
CREATE INDEX refunds_status_idx ON refunds ((payload ->> 'status'));

-- Invoices and receipt documents (feature #66): deposit/security
-- deposit produce receipt-only documents, prepayment/remaining produce
-- VAT invoices; adjustments link to the original.
CREATE TABLE invoices (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX invoices_booking_idx ON invoices ((payload ->> 'bookingId'));
CREATE UNIQUE INDEX invoices_number_idx
    ON invoices (scope_id, (payload ->> 'number'))
    WHERE payload ->> 'number' IS NOT NULL;

-- Platform/partner commission accruals and clawbacks (feature #67).
CREATE TABLE commissions (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX commissions_scope_idx ON commissions (scope_id, created_at DESC);
CREATE INDEX commissions_booking_idx ON commissions ((payload ->> 'bookingId'));
CREATE INDEX commissions_period_idx ON commissions ((payload ->> 'period'));

-- Commission settlement statements / payouts (feature #68). Direction
-- is vendor -> platform commission settlement; the platform does not
-- hold or forward couple funds.
CREATE TABLE payouts (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX payouts_scope_idx ON payouts (scope_id, created_at DESC);
CREATE UNIQUE INDEX payouts_period_idx
    ON payouts (scope_id, (payload ->> 'period'))
    WHERE payload ->> 'period' IS NOT NULL;

-- Waitlist entries notified when a slot frees (feature #69).
CREATE TABLE waitlist_entries (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX waitlist_entries_scope_idx
    ON waitlist_entries (scope_id, created_at);
CREATE INDEX waitlist_entries_status_idx
    ON waitlist_entries ((payload ->> 'status'));

-- Booking disputes with evidence and platform resolution (feature #71).
CREATE TABLE disputes (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX disputes_booking_idx ON disputes ((payload ->> 'bookingId'));
CREATE INDEX disputes_status_idx ON disputes ((payload ->> 'status'));

-- Append-only style ledger of money movements recorded by the platform
-- (payments, refunds, commission accrual/clawback). Signed amountVnd
-- from the vendor's perspective. The platform records only; it never
-- holds couple funds.
CREATE TABLE ledger_entries (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX ledger_entries_scope_idx
    ON ledger_entries (scope_id, created_at DESC);
CREATE INDEX ledger_entries_booking_idx
    ON ledger_entries ((payload ->> 'bookingId'));

-- Settlement documents: receipt / confirmation / liquidation closing
-- the booking lifecycle (feature #72), rendered body + hash.
CREATE TABLE settlement_documents (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX settlement_documents_booking_idx
    ON settlement_documents ((payload ->> 'bookingId'));

-- Resource reservations (feature #55): payload.startsAt/endsAt are the
-- BUFFERED interval (raw interval plus resource buffers), status
-- active | released, linked holdId/bookingId.
CREATE TABLE resource_reservations (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX resource_reservations_resource_idx
    ON resource_reservations ((payload ->> 'resourceId'), (payload ->> 'status'));
CREATE INDEX resource_reservations_booking_idx
    ON resource_reservations ((payload ->> 'bookingId'));

-- Typed exclusion ranges mirroring active reservations. The exclusion
-- constraint makes overlapping active reservations for one resource
-- impossible at the database level; releasing a reservation deletes
-- its range row in the same transaction.
CREATE TABLE resource_reservation_ranges (
    resource_id UUID NOT NULL REFERENCES bookable_resources (id) ON DELETE CASCADE,
    during TSTZRANGE NOT NULL,
    reservation_id UUID NOT NULL UNIQUE
        REFERENCES resource_reservations (id) ON DELETE CASCADE,
    EXCLUDE USING gist (resource_id WITH =, during WITH &&)
);

-- Notification templates for booking events (features #53-#72).
INSERT INTO notification_templates (event_type, channel, subject_template, body_template) VALUES
    ('hold_created', 'in_app', 'Lịch đã được giữ tạm', '{{detail}}'),
    ('hold_created', 'email', 'Lịch đã được giữ tạm', '{{detail}}'),
    ('hold_expiring', 'in_app', 'Lịch giữ tạm sắp hết hạn', '{{detail}}'),
    ('hold_expiring', 'email', 'Lịch giữ tạm sắp hết hạn', '{{detail}}'),
    ('hold_expired', 'in_app', 'Lịch giữ tạm đã hết hạn', '{{detail}}'),
    ('hold_expired', 'email', 'Lịch giữ tạm đã hết hạn', '{{detail}}'),
    ('booking_created', 'in_app', 'Có booking mới', '{{detail}}'),
    ('booking_created', 'email', 'Có booking mới', '{{detail}}'),
    ('booking_confirmed', 'in_app', 'Booking đã được xác nhận', '{{detail}}'),
    ('booking_confirmed', 'email', 'Booking đã được xác nhận', '{{detail}}'),
    ('booking_cancelled', 'in_app', 'Booking đã bị hủy', '{{detail}}'),
    ('booking_cancelled', 'email', 'Booking đã bị hủy', '{{detail}}'),
    ('deposit_due', 'in_app', 'Nhắc hạn đặt cọc', '{{detail}}'),
    ('deposit_due', 'email', 'Nhắc hạn đặt cọc', '{{detail}}'),
    ('payment_overdue', 'in_app', 'Khoản thanh toán đã quá hạn', '{{detail}}'),
    ('payment_overdue', 'email', 'Khoản thanh toán đã quá hạn', '{{detail}}'),
    ('payment_received', 'in_app', 'Đã nhận thanh toán', '{{detail}}'),
    ('payment_received', 'email', 'Đã nhận thanh toán', '{{detail}}'),
    ('contract_sent', 'in_app', 'Hợp đồng đã được gửi để ký', '{{detail}}'),
    ('contract_sent', 'email', 'Hợp đồng đã được gửi để ký', '{{detail}}'),
    ('contract_signed', 'in_app', 'Hợp đồng đã được ký', '{{detail}}'),
    ('contract_signed', 'email', 'Hợp đồng đã được ký', '{{detail}}'),
    ('contract_otp', 'in_app', 'Mã OTP ký hợp đồng', 'Mã OTP ký hợp đồng của bạn là {{token}}. Mã có hiệu lực trong 10 phút. Không chia sẻ mã này cho bất kỳ ai.'),
    ('contract_otp', 'email', 'Mã OTP ký hợp đồng', 'Mã OTP ký hợp đồng của bạn là {{token}}. Mã có hiệu lực trong 10 phút. Không chia sẻ mã này cho bất kỳ ai.'),
    ('waitlist_slot_free', 'in_app', 'Đã có lịch trống bạn đang chờ', '{{detail}}'),
    ('waitlist_slot_free', 'email', 'Đã có lịch trống bạn đang chờ', '{{detail}}'),
    ('refund_approved', 'in_app', 'Yêu cầu hoàn tiền đã được duyệt', '{{detail}}'),
    ('refund_approved', 'email', 'Yêu cầu hoàn tiền đã được duyệt', '{{detail}}'),
    ('refund_paid', 'in_app', 'Tiền hoàn đã được chuyển', '{{detail}}'),
    ('refund_paid', 'email', 'Tiền hoàn đã được chuyển', '{{detail}}'),
    ('dispute_opened', 'in_app', 'Có tranh chấp booking mới', '{{detail}}'),
    ('dispute_opened', 'email', 'Có tranh chấp booking mới', '{{detail}}')
ON CONFLICT (event_type, channel) DO NOTHING;
