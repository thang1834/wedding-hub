-- Wedding Hub external-platform completion (#101/#103/#108/#110).
-- Same JSONB aggregate pattern as 0003-0007. scope_id is the owning
-- organization or user depending on kind, so it carries no FK.
-- Secrets (Zalo access token, push payload text) live under payload
-- `config` and are stripped from every API view; VAPID keys are env-only.

-- per-user channel x category matrix (#101); scope_id = user
CREATE TABLE notification_preferences (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX notification_preferences_scope_idx ON notification_preferences (scope_id, created_at DESC);

-- Web Push delivery attempts (#101); scope_id = user
CREATE TABLE push_deliveries (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX push_deliveries_scope_idx ON push_deliveries (scope_id, created_at DESC);

-- Zalo OA / integration sync jobs with retry state (#103); scope_id = organization
CREATE TABLE integration_sync_jobs (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX integration_sync_jobs_scope_idx ON integration_sync_jobs (scope_id, created_at DESC);

-- custom-domain lifecycle pending_dns->verified->tls_pending->active (#108); scope_id = organization
CREATE TABLE custom_domains (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX custom_domains_scope_idx ON custom_domains (scope_id, created_at DESC);

-- licensed-partner insurance quote requests (#110); scope_id = user
CREATE TABLE insurance_requests (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX insurance_requests_scope_idx ON insurance_requests (scope_id, created_at DESC);

-- policies issued by the licensed partner, recorded by admin (#110); scope_id = user
CREATE TABLE insurance_policies (
    id UUID PRIMARY KEY,
    scope_id UUID,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX insurance_policies_scope_idx ON insurance_policies (scope_id, created_at DESC);

CREATE INDEX custom_domains_domain_idx
    ON custom_domains ((payload->>'domain'));
CREATE INDEX push_deliveries_status_idx
    ON push_deliveries ((payload->>'status'));
CREATE INDEX integration_sync_jobs_status_idx
    ON integration_sync_jobs ((payload->>'status'));
