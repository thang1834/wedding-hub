-- Wedding Hub GĐ4 vendor operations schema (features #73-#94).
-- Same JSONB aggregate pattern as 0003-0005: scope_id is the vendor
-- organization; booking-scoped kinds carry payload.bookingId.
-- Money rates (compensation, extra-photo, overtime, deposits) are
-- vendor configuration in payloads, never seeded market standards.

-- CRM pipeline leads (#73); platform RFQ leads stay in vendor_leads with crmStatus.
CREATE TABLE crm_leads (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX crm_leads_scope_idx ON crm_leads (scope_id, created_at DESC);
CREATE INDEX crm_leads_booking_idx ON crm_leads ((payload ->> 'bookingId'));

-- Staff/freelancer profiles (#75), payload.resourceId links GĐ3 resource.
CREATE TABLE staff_profiles (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX staff_profiles_scope_idx ON staff_profiles (scope_id, created_at DESC);
CREATE INDEX staff_profiles_booking_idx ON staff_profiles ((payload ->> 'bookingId'));

-- Crew assignment per booking (#76): invited/confirmed/declined/replaced/completed/absent.
CREATE TABLE crew_assignments (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX crew_assignments_scope_idx ON crew_assignments (scope_id, created_at DESC);
CREATE INDEX crew_assignments_booking_idx ON crew_assignments ((payload ->> 'bookingId'));

-- Shifts (#77) with per-staff day limit + minimum rest enforced in API.
CREATE TABLE staff_shifts (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX staff_shifts_scope_idx ON staff_shifts (scope_id, created_at DESC);
CREATE INDEX staff_shifts_booking_idx ON staff_shifts ((payload ->> 'bookingId'));

-- Leave requests (#77); approved leave also writes a blackout period.
CREATE TABLE leave_requests (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX leave_requests_scope_idx ON leave_requests (scope_id, created_at DESC);
CREATE INDEX leave_requests_booking_idx ON leave_requests ((payload ->> 'bookingId'));

-- Check-in/out (#77); overtime vs linked shift planned end.
CREATE TABLE attendances (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX attendances_scope_idx ON attendances (scope_id, created_at DESC);
CREATE INDEX attendances_booking_idx ON attendances ((payload ->> 'bookingId'));

-- Vendor-configured per-job/percent/per-shift pay rules (#78).
CREATE TABLE compensation_rules (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX compensation_rules_scope_idx ON compensation_rules (scope_id, created_at DESC);
CREATE INDEX compensation_rules_booking_idx ON compensation_rules ((payload ->> 'bookingId'));

-- Payroll periods (#78); locking generates payslip inputs.
CREATE TABLE payroll_periods (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX payroll_periods_scope_idx ON payroll_periods (scope_id, created_at DESC);
CREATE INDEX payroll_periods_booking_idx ON payroll_periods ((payload ->> 'bookingId'));

-- Payslip inputs (#78) with reversal lines for cancelled bookings.
CREATE TABLE payslips (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX payslips_scope_idx ON payslips (scope_id, created_at DESC);
CREATE INDEX payslips_booking_idx ON payslips ((payload ->> 'bookingId'));

-- Individual garments by serial (#79) with status history.
CREATE TABLE garment_units (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX garment_units_scope_idx ON garment_units (scope_id, created_at DESC);
CREATE INDEX garment_units_booking_idx ON garment_units ((payload ->> 'bookingId'));

-- Fittings + measurements (#80).
CREATE TABLE fitting_appointments (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX fitting_appointments_scope_idx ON fitting_appointments (scope_id, created_at DESC);
CREATE INDEX fitting_appointments_booking_idx ON fitting_appointments ((payload ->> 'bookingId'));

-- Garment checkout/return (#80): deposit, evidence, cleaning outcome.
CREATE TABLE garment_handovers (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX garment_handovers_scope_idx ON garment_handovers (scope_id, created_at DESC);
CREATE INDEX garment_handovers_booking_idx ON garment_handovers ((payload ->> 'bookingId'));

-- Equipment/decor/tray-shell units (#81) with maintenance history.
CREATE TABLE equipment_units (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX equipment_units_scope_idx ON equipment_units (scope_id, created_at DESC);
CREATE INDEX equipment_units_booking_idx ON equipment_units ((payload ->> 'bookingId'));

-- Equipment rental handover/return (#81) with deposit + checklists.
CREATE TABLE equipment_rentals (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX equipment_rentals_scope_idx ON equipment_rentals (scope_id, created_at DESC);
CREATE INDEX equipment_rentals_booking_idx ON equipment_rentals ((payload ->> 'bookingId'));

-- Shoot session, shot list, ingest/backup checklist (#82).
CREATE TABLE photo_sessions (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX photo_sessions_scope_idx ON photo_sessions (scope_id, created_at DESC);
CREATE INDEX photo_sessions_booking_idx ON photo_sessions ((payload ->> 'bookingId'));

-- Proofing gallery (#83): token hash, selection, extra-photo pricing config.
CREATE TABLE photo_galleries (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX photo_galleries_scope_idx ON photo_galleries (scope_id, created_at DESC);
CREATE INDEX photo_galleries_booking_idx ON photo_galleries ((payload ->> 'bookingId'));

-- Retouch rounds (#84).
CREATE TABLE retouch_jobs (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX retouch_jobs_scope_idx ON retouch_jobs (scope_id, created_at DESC);
CREATE INDEX retouch_jobs_booking_idx ON retouch_jobs ((payload ->> 'bookingId'));

-- Album design versions + print order (#84).
CREATE TABLE album_designs (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX album_designs_scope_idx ON album_designs (scope_id, created_at DESC);
CREATE INDEX album_designs_booking_idx ON album_designs ((payload ->> 'bookingId'));

-- File/album delivery links with expiry + retention config (#84).
CREATE TABLE deliveries (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX deliveries_scope_idx ON deliveries (scope_id, created_at DESC);
CREATE INDEX deliveries_booking_idx ON deliveries ((payload ->> 'bookingId'));

-- Venue halls/shifts (#85), payload.resourceId links GĐ3 resource.
CREATE TABLE halls (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX halls_scope_idx ON halls (scope_id, created_at DESC);
CREATE INDEX halls_booking_idx ON halls ((payload ->> 'bookingId'));

-- Menu + minimum/expected/guaranteed/reserve/actual tables (#85).
CREATE TABLE banquet_details (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX banquet_details_scope_idx ON banquet_details (scope_id, created_at DESC);
CREATE INDEX banquet_details_booking_idx ON banquet_details ((payload ->> 'bookingId'));

-- Menu tastings (#85).
CREATE TABLE food_tastings (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX food_tastings_scope_idx ON food_tastings (scope_id, created_at DESC);
CREATE INDEX food_tastings_booking_idx ON food_tastings ((payload ->> 'bookingId'));

-- BEO operating sheet (#86) refreshed from banquet + extras on read.
CREATE TABLE beo_documents (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX beo_documents_scope_idx ON beo_documents (scope_id, created_at DESC);
CREATE INDEX beo_documents_booking_idx ON beo_documents ((payload ->> 'bookingId'));

-- Makeup per face (#87) with artist overlap guard.
CREATE TABLE makeup_subjects (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX makeup_subjects_scope_idx ON makeup_subjects (scope_id, created_at DESC);
CREATE INDEX makeup_subjects_booking_idx ON makeup_subjects ((payload ->> 'bookingId'));

-- Makeup trials: tone, allergies, products (#87).
CREATE TABLE makeup_trials (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX makeup_trials_scope_idx ON makeup_trials (scope_id, created_at DESC);
CREATE INDEX makeup_trials_booking_idx ON makeup_trials ((payload ->> 'bookingId'));

-- Wedding cars (#88), payload.resourceId links GĐ3 resource.
CREATE TABLE vehicles (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX vehicles_scope_idx ON vehicles (scope_id, created_at DESC);
CREATE INDEX vehicles_booking_idx ON vehicles ((payload ->> 'bookingId'));

-- Route/driver/km-hours overtime from vendor rates (#88).
CREATE TABLE transport_details (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX transport_details_scope_idx ON transport_details (scope_id, created_at DESC);
CREATE INDEX transport_details_booking_idx ON transport_details ((payload ->> 'bookingId'));

-- Tráp set configuration by region + carrier team (#89).
CREATE TABLE tray_sets (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX tray_sets_scope_idx ON tray_sets (scope_id, created_at DESC);
CREATE INDEX tray_sets_booking_idx ON tray_sets ((payload ->> 'bookingId'));

-- Tráp handover / shell return with acceptance photos (#89).
CREATE TABLE tray_deliveries (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX tray_deliveries_scope_idx ON tray_deliveries (scope_id, created_at DESC);
CREATE INDEX tray_deliveries_booking_idx ON tray_deliveries ((payload ->> 'bookingId'));

-- Internal tasks + handover (#90).
CREATE TABLE internal_tasks (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX internal_tasks_scope_idx ON internal_tasks (scope_id, created_at DESC);
CREATE INDEX internal_tasks_booking_idx ON internal_tasks ((payload ->> 'bookingId'));

-- Versioned vendor templates (#92).
CREATE TABLE vendor_templates (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX vendor_templates_scope_idx ON vendor_templates (scope_id, created_at DESC);
CREATE INDEX vendor_templates_booking_idx ON vendor_templates ((payload ->> 'bookingId'));

-- Branch transfers of garments/equipment/staff (#93).
CREATE TABLE resource_transfers (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX resource_transfers_scope_idx ON resource_transfers (scope_id, created_at DESC);
CREATE INDEX resource_transfers_booking_idx ON resource_transfers ((payload ->> 'bookingId'));

-- Import runs (#94): preview errors + created count, no silent overwrite.
CREATE TABLE vendor_imports (
    id UUID PRIMARY KEY,
    scope_id UUID REFERENCES organizations (id) ON DELETE CASCADE,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX vendor_imports_scope_idx ON vendor_imports (scope_id, created_at DESC);
CREATE INDEX vendor_imports_booking_idx ON vendor_imports ((payload ->> 'bookingId'));

CREATE UNIQUE INDEX garment_units_serial_idx ON garment_units (scope_id, (payload ->> 'serial'));
CREATE UNIQUE INDEX equipment_units_serial_idx ON equipment_units (scope_id, (payload ->> 'serial'));
CREATE UNIQUE INDEX photo_galleries_token_idx ON photo_galleries ((payload ->> 'tokenHash')) WHERE payload ->> 'tokenHash' IS NOT NULL;

INSERT INTO notification_templates (event_type, channel, subject_template, body_template) VALUES
    ('crew_invited', 'in_app', 'Phân công ekip mới', '{{detail}}'),
    ('crew_invited', 'email', 'Phân công ekip mới', '{{detail}}'),
    ('delivery_ready', 'in_app', 'Đã giao file/album', '{{detail}}'),
    ('delivery_ready', 'email', 'Đã giao file/album', '{{detail}}')
ON CONFLICT (event_type, channel) DO NOTHING;
