-- Wedding Hub GĐ1 couple planning schema (features #15-#34).
--
-- Each planning aggregate is its own table scoped by wedding_project_id.
-- The typed columns carry identity/scope/timestamps (the isolation and
-- lookup keys); the aggregate document lives in `payload` JSONB so the
-- couple-facing model can evolve per feature without a migration per
-- field. All queries filter by wedding_project_id (or the project id
-- itself) and membership/section permissions are enforced in the API
-- layer before any row is read or written.

CREATE TABLE wedding_projects (
    id UUID PRIMARY KEY,
    project_id UUID NOT NULL,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX wedding_projects_owner_idx
    ON wedding_projects ((payload ->> 'ownerUserId'));

-- Child aggregates: one table per feature area, FK to the project so a
-- project delete can never orphan planning rows.
CREATE TABLE wedding_events (
    id UUID PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES wedding_projects (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX wedding_events_project_idx ON wedding_events (project_id);

CREATE TABLE project_members (
    id UUID PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES wedding_projects (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX project_members_project_idx ON project_members (project_id);
CREATE INDEX project_members_user_idx ON project_members ((payload ->> 'userId'));

CREATE TABLE checklist_items (
    id UUID PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES wedding_projects (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX checklist_items_project_idx ON checklist_items (project_id);

CREATE TABLE budget_items (
    id UUID PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES wedding_projects (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX budget_items_project_idx ON budget_items (project_id);

CREATE TABLE guest_households (
    id UUID PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES wedding_projects (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX guest_households_project_idx ON guest_households (project_id);

CREATE TABLE invitation_links (
    id UUID PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES wedding_projects (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX invitation_links_project_idx ON invitation_links (project_id);
-- Invitation tokens are stored only as SHA-256 hashes (feature #22).
CREATE UNIQUE INDEX invitation_links_token_hash_idx
    ON invitation_links ((payload ->> 'tokenHash'));

CREATE TABLE wedding_websites (
    id UUID PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES wedding_projects (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX wedding_websites_project_idx ON wedding_websites (project_id);
CREATE UNIQUE INDEX wedding_websites_slug_idx
    ON wedding_websites ((payload ->> 'slug'))
    WHERE payload ->> 'slug' IS NOT NULL AND payload ->> 'slug' <> '';

CREATE TABLE wishes (
    id UUID PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES wedding_projects (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX wishes_project_idx ON wishes (project_id);

CREATE TABLE guest_photos (
    id UUID PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES wedding_projects (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX guest_photos_project_idx ON guest_photos (project_id);

CREATE TABLE table_plans (
    id UUID PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES wedding_projects (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX table_plans_project_idx ON table_plans (project_id);

CREATE TABLE gift_records (
    id UUID PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES wedding_projects (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX gift_records_project_idx ON gift_records (project_id);

CREATE TABLE run_of_show_items (
    id UUID PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES wedding_projects (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX run_of_show_items_project_idx ON run_of_show_items (project_id);

CREATE TABLE couple_documents (
    id UUID PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES wedding_projects (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX couple_documents_project_idx ON couple_documents (project_id);

CREATE TABLE moodboard_items (
    id UUID PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES wedding_projects (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX moodboard_items_project_idx ON moodboard_items (project_id);

CREATE TABLE vendor_trackings (
    id UUID PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES wedding_projects (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX vendor_trackings_project_idx ON vendor_trackings (project_id);

CREATE TABLE guest_checkins (
    id UUID PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES wedding_projects (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX guest_checkins_project_idx ON guest_checkins (project_id);

CREATE TABLE reminder_logs (
    id UUID PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES wedding_projects (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX reminder_logs_project_idx ON reminder_logs (project_id);

-- GĐ1 reference rows: region checklist templates and notification
-- templates used by reminders / project invitations (features #17, #28).
INSERT INTO checklist_templates (code, name_vi, region, items) VALUES
    ('chuan-mien-trung', 'Checklist cưới chuẩn miền Trung', 'mien-trung', '[{"title": "Chốt ngày dạm ngõ, ăn hỏi, cưới", "daysBefore": 180}, {"title": "Đặt studio chụp ảnh cưới", "daysBefore": 150}, {"title": "Đặt nhà hàng/sảnh tiệc", "daysBefore": 150}, {"title": "Chuẩn bị mâm quả theo phong tục miền Trung", "daysBefore": 30}, {"title": "Gửi thiệp mời và chốt RSVP", "daysBefore": 30}, {"title": "Chốt số bàn với nhà hàng", "daysBefore": 7}]'::jsonb),
    ('chuan-mien-nam', 'Checklist cưới chuẩn miền Nam', 'mien-nam', '[{"title": "Chốt ngày dạm ngõ, ăn hỏi, cưới", "daysBefore": 180}, {"title": "Đặt studio chụp ảnh cưới", "daysBefore": 150}, {"title": "Đặt nhà hàng/sảnh tiệc", "daysBefore": 150}, {"title": "Chuẩn bị mâm quả sáu/ tám quả và heo quay", "daysBefore": 30}, {"title": "Gửi thiệp mời và chốt RSVP", "daysBefore": 30}, {"title": "Chốt số bàn với nhà hàng", "daysBefore": 7}]'::jsonb)
ON CONFLICT (code) DO NOTHING;

INSERT INTO notification_templates (event_type, channel, subject_template, body_template) VALUES
    ('planning_reminder', 'in_app', 'Nhắc việc cưới: {{title}}', 'Việc "{{title}}" đến hạn {{dueDate}}. Mở Wedding Hub để xem chi tiết và cập nhật tiến độ.'),
    ('planning_reminder', 'email', 'Nhắc việc cưới: {{title}}', 'Việc "{{title}}" đến hạn {{dueDate}}. Mở Wedding Hub để xem chi tiết và cập nhật tiến độ.'),
    ('project_member_invited', 'in_app', 'Bạn được mời vào hồ sơ cưới {{projectTitle}}', 'Xin chào {{name}}, bạn vừa được thêm vào hồ sơ cưới {{projectTitle}} với vai trò {{role}}.'),
    ('project_member_invited', 'email', 'Bạn được mời vào hồ sơ cưới {{projectTitle}}', 'Xin chào {{name}}, bạn vừa được thêm vào hồ sơ cưới {{projectTitle}} với vai trò {{role}}.')
ON CONFLICT (event_type, channel) DO NOTHING;
