-- Wedding Hub GĐ2 marketplace schema (features #35-#52).
--
-- Same JSONB aggregate pattern as GĐ1 planning (migration 0003): typed
-- columns carry identity, the isolation scope and timestamps; the
-- aggregate document lives in `payload` JSONB. `scope_id` is the
-- organization for vendor-owned rows, the wedding project for
-- couple-owned rows, the user for freelancer profiles, the thread for
-- messages, and NULL only for platform-wide rows (guides, platform
-- coupons, content reports). Scope FKs keep rows from orphaning when an
-- organization/project/user is deleted; all scope and role checks are
-- additionally enforced in the API layer before any row is exposed.
--
-- Demo catalogue rows are NOT seeded here: the backend seeds clearly
-- labelled isDemo=true demo vendors/freelancers/guides at runtime in
-- non-production environments only, so a production database never
-- carries invented catalogue data.

-- Vendor storefront profile (features #35, #43). One row per organization
-- in practice (enforced in the API layer); status carries the
-- verification workflow draft|pending|verified|rejected|suspended and
-- payload.published gates public visibility together with verified.
CREATE TABLE vendor_profiles (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX vendor_profiles_scope_idx ON vendor_profiles (scope_id);
CREATE UNIQUE INDEX vendor_profiles_slug_idx
    ON vendor_profiles ((payload ->> 'slug'))
    WHERE payload ->> 'slug' IS NOT NULL AND payload ->> 'slug' <> '';
CREATE INDEX vendor_profiles_status_idx
    ON vendor_profiles ((payload ->> 'status'));

-- Service packages / price lists (feature #36). DELETE in the API is a
-- deactivation (payload.active = false), never a row delete.
CREATE TABLE service_packages (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX service_packages_scope_idx ON service_packages (scope_id);

-- Freelancer profiles (feature #48), scoped by the owning user.
CREATE TABLE freelancer_profiles (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES users (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX freelancer_profiles_scope_idx ON freelancer_profiles (scope_id);
CREATE UNIQUE INDEX freelancer_profiles_slug_idx
    ON freelancer_profiles ((payload ->> 'slug'))
    WHERE payload ->> 'slug' IS NOT NULL AND payload ->> 'slug' <> '';

-- Wedding guides / cẩm nang (feature #52), platform content.
CREATE TABLE guides (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX guides_slug_idx
    ON guides ((payload ->> 'slug'))
    WHERE payload ->> 'slug' IS NOT NULL AND payload ->> 'slug' <> '';
CREATE INDEX guides_status_idx ON guides ((payload ->> 'status'));

-- Standardized quote requests / RFQ (feature #39), scoped by project.
-- The couple's phone is stored only when sharePhone was consented to.
CREATE TABLE quote_requests (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES wedding_projects (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX quote_requests_scope_idx ON quote_requests (scope_id);
CREATE INDEX quote_requests_couple_idx
    ON quote_requests ((payload ->> 'coupleUserId'), created_at DESC);

-- One lead per (request, vendor organization) (features #39, #50).
CREATE TABLE vendor_leads (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX vendor_leads_scope_idx ON vendor_leads (scope_id, created_at DESC);
CREATE INDEX vendor_leads_request_idx
    ON vendor_leads ((payload ->> 'requestId'));

-- Versioned vendor quotes answering a lead (feature #40). A new version
-- supersedes the previous one; totals/VAT are computed server-side.
CREATE TABLE vendor_quotes (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX vendor_quotes_scope_idx ON vendor_quotes (scope_id);
CREATE INDEX vendor_quotes_lead_idx
    ON vendor_quotes ((payload ->> 'leadId'));
CREATE INDEX vendor_quotes_request_idx
    ON vendor_quotes ((payload ->> 'requestId'));

-- In-platform messaging threads, one per lead (feature #41).
CREATE TABLE message_threads (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES quote_requests (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX message_threads_lead_idx
    ON message_threads ((payload ->> 'leadId'));
CREATE INDEX message_threads_couple_idx
    ON message_threads ((payload ->> 'coupleUserId'));
CREATE INDEX message_threads_org_idx
    ON message_threads ((payload ->> 'organizationId'));

CREATE TABLE messages (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES message_threads (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX messages_scope_idx ON messages (scope_id, created_at);

-- Couple shortlist / favorites (feature #47), scoped by project.
CREATE TABLE favorites (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES wedding_projects (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX favorites_scope_idx ON favorites (scope_id);

-- Read-only shortlist share links; tokens stored only as SHA-256 hashes.
CREATE TABLE shortlist_shares (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES wedding_projects (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX shortlist_shares_token_hash_idx
    ON shortlist_shares ((payload ->> 'tokenHash'));

-- Coupons and empty-slot offers (features #44, #45). scope_id is the
-- owning organization, or NULL for platform coupons. costBearer in the
-- payload records who funds the discount for settlement.
CREATE TABLE coupons (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX coupons_scope_idx ON coupons (scope_id);
CREATE INDEX coupons_code_idx ON coupons (upper(payload ->> 'code'));

CREATE TABLE coupon_redemptions (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES coupons (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX coupon_redemptions_scope_idx ON coupon_redemptions (scope_id);
CREATE INDEX coupon_redemptions_user_idx
    ON coupon_redemptions ((payload ->> 'userId'));

-- Multi-vendor combos (feature #46), owned by the lead organization.
-- Revenue shares in the payload must sum to 100 (API-enforced).
CREATE TABLE vendor_combos (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX vendor_combos_scope_idx ON vendor_combos (scope_id);

-- Post-booking reviews (feature #42): one per booking, moderated before
-- publication; rating aggregates are computed from published rows only.
CREATE TABLE reviews (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX reviews_scope_idx ON reviews (scope_id, created_at DESC);
CREATE UNIQUE INDEX reviews_booking_idx
    ON reviews ((payload ->> 'bookingId'))
    WHERE payload ->> 'bookingId' IS NOT NULL;

-- Content reports + moderation history (feature #51).
CREATE TABLE content_reports (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX content_reports_status_idx
    ON content_reports ((payload ->> 'status'), created_at DESC);

-- Marketplace analytics events (feature #50): profile views today,
-- extended by later funnel events. Computed reports read real rows only.
CREATE TABLE analytics_events (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX analytics_events_scope_idx
    ON analytics_events (scope_id, created_at DESC);

-- Completed-booking registry gating reviews (feature #42). GĐ3 booking
-- completion populates this table; id is the booking id.
CREATE TABLE booking_completions (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX booking_completions_couple_idx
    ON booking_completions ((payload ->> 'coupleUserId'));

-- Notification templates for marketplace events (features #39-#41).
INSERT INTO notification_templates (event_type, channel, subject_template, body_template) VALUES
    ('quote_request_received', 'in_app', 'Bạn có yêu cầu báo giá mới', 'Một cặp đôi vừa gửi yêu cầu báo giá {{category}} cho ngày {{eventDate}}. Mở Wedding Hub để xem và phản hồi.'),
    ('quote_request_received', 'email', 'Bạn có yêu cầu báo giá mới', 'Một cặp đôi vừa gửi yêu cầu báo giá {{category}} cho ngày {{eventDate}}. Mở Wedding Hub để xem và phản hồi.'),
    ('quote_received', 'in_app', 'Bạn nhận được báo giá mới', '{{vendorName}} vừa gửi báo giá cho yêu cầu của bạn. Mở Wedding Hub để so sánh.'),
    ('quote_received', 'email', 'Bạn nhận được báo giá mới', '{{vendorName}} vừa gửi báo giá cho yêu cầu của bạn. Mở Wedding Hub để so sánh.'),
    ('message_received', 'in_app', 'Bạn có tin nhắn mới', '{{senderName}} vừa nhắn tin cho bạn trên Wedding Hub.'),
    ('message_received', 'email', 'Bạn có tin nhắn mới', '{{senderName}} vừa nhắn tin cho bạn trên Wedding Hub.')
ON CONFLICT (event_type, channel) DO NOTHING;
