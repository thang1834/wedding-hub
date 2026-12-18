-- Wedding Hub GĐ5 growth schema (features #95-#112) + notification
-- outbox retry columns for the real SMTP transport (#10).
-- Same JSONB aggregate pattern as 0003-0006. scope_id is the owning
-- organization or user depending on kind, so it carries no FK.
-- Prices/commission percents in payloads are assumed defaults labeled
-- priceAssumed until pricing is decided; API keys/webhook secrets are
-- stored hashed/masked per handler rules.

ALTER TABLE notifications
    ADD COLUMN attempts INT NOT NULL DEFAULT 0,
    ADD COLUMN next_attempt_at TIMESTAMPTZ,
    ADD COLUMN last_error TEXT;

CREATE TABLE subscription_plans (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX subscription_plans_scope_idx ON subscription_plans (scope_id, created_at DESC);

CREATE TABLE org_subscriptions (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX org_subscriptions_scope_idx ON org_subscriptions (scope_id, created_at DESC);

CREATE TABLE subscription_invoices (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX subscription_invoices_scope_idx ON subscription_invoices (scope_id, created_at DESC);

CREATE TABLE sponsored_placements (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX sponsored_placements_scope_idx ON sponsored_placements (scope_id, created_at DESC);

CREATE TABLE referral_codes (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX referral_codes_scope_idx ON referral_codes (scope_id, created_at DESC);

CREATE TABLE referral_attributions (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX referral_attributions_scope_idx ON referral_attributions (scope_id, created_at DESC);

CREATE TABLE partner_commissions (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX partner_commissions_scope_idx ON partner_commissions (scope_id, created_at DESC);

CREATE TABLE platform_campaigns (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX platform_campaigns_scope_idx ON platform_campaigns (scope_id, created_at DESC);

CREATE TABLE campaign_optins (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX campaign_optins_scope_idx ON campaign_optins (scope_id, created_at DESC);

CREATE TABLE campaign_redemptions (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX campaign_redemptions_scope_idx ON campaign_redemptions (scope_id, created_at DESC);

CREATE TABLE ai_suggestions (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX ai_suggestions_scope_idx ON ai_suggestions (scope_id, created_at DESC);

CREATE TABLE api_keys (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX api_keys_scope_idx ON api_keys (scope_id, created_at DESC);

CREATE TABLE webhook_endpoints (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX webhook_endpoints_scope_idx ON webhook_endpoints (scope_id, created_at DESC);

CREATE TABLE webhook_deliveries (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX webhook_deliveries_scope_idx ON webhook_deliveries (scope_id, created_at DESC);

CREATE TABLE integration_connections (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX integration_connections_scope_idx ON integration_connections (scope_id, created_at DESC);

CREATE TABLE concierge_requests (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX concierge_requests_scope_idx ON concierge_requests (scope_id, created_at DESC);

CREATE TABLE storefronts (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX storefronts_scope_idx ON storefronts (scope_id, created_at DESC);

CREATE TABLE loyalty_accounts (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX loyalty_accounts_scope_idx ON loyalty_accounts (scope_id, created_at DESC);

CREATE TABLE loyalty_entries (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX loyalty_entries_scope_idx ON loyalty_entries (scope_id, created_at DESC);

CREATE TABLE partner_offers (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX partner_offers_scope_idx ON partner_offers (scope_id, created_at DESC);

CREATE TABLE partner_offer_leads (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX partner_offer_leads_scope_idx ON partner_offer_leads (scope_id, created_at DESC);

CREATE TABLE fraud_signals (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX fraud_signals_scope_idx ON fraud_signals (scope_id, created_at DESC);

CREATE TABLE feature_flags (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX feature_flags_scope_idx ON feature_flags (scope_id, created_at DESC);

CREATE TABLE account_deletion_requests (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX account_deletion_requests_scope_idx ON account_deletion_requests (scope_id, created_at DESC);

CREATE TABLE push_subscriptions (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX push_subscriptions_scope_idx ON push_subscriptions (scope_id, created_at DESC);

CREATE TABLE post_wedding_actions (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX post_wedding_actions_scope_idx ON post_wedding_actions (scope_id, created_at DESC);

