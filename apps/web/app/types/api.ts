/**
 * Backend API contract (GĐ0). Envelope for every response:
 * `{ data, meta: { requestId }, error: { code, message, details } }`.
 * Exactly one of `data` / `error` is meaningful per response.
 */
export interface ApiEnvelope<T> {
  data: T | null;
  meta?: { requestId?: string };
  error?: ApiErrorBody | null;
}

export interface ApiErrorBody {
  code: string;
  message: string;
  details?: unknown;
}

/** Field-level validation detail, per validation-rules.md §1.2. */
export interface ApiFieldError {
  field: string;
  code: string;
  message: string;
}

export interface User {
  id: string;
  email: string | null;
  phone: string | null;
  displayName: string;
  emailVerifiedAt: string | null;
  phoneVerifiedAt: string | null;
  platformRole: string | null;
  status: string;
  createdAt: string;
}

export interface AuthResponse {
  user: User;
  accessToken: string;
  refreshToken: string;
}

/**
 * Membership shape is still settling in GĐ0; fields beyond the ids/role are
 * optional so the dashboard renders whatever the backend already returns
 * instead of assuming a final schema.
 */
export interface Membership {
  id: string;
  organizationId: string;
  userId: string;
  /** VENDOR_OWNER | VENDOR_MANAGER | VENDOR_STAFF | FREELANCER */
  role: string;
  branchId: string | null;
  status: string;
  createdAt: string;
  /** Present only if /me enriches memberships with organization data. */
  organizationName?: string;
  organizationKind?: string | null;
  [key: string]: unknown;
}

export interface MeResponse {
  user: User;
  memberships: Membership[];
}

export interface ServiceCategory {
  code: string;
  nameVi: string;
  parentCode: string | null;
  sortOrder: number;
}

export interface Province {
  code: string;
  nameVi: string;
}

export interface Organization {
  id: string;
  name: string;
  slug: string;
  /** studio | venue | makeup | planner | other */
  kind: string;
  status: string;
  createdBy: string;
  createdAt: string;
  [key: string]: unknown;
}

/** Notification shape is likewise provisional in GĐ0; render defensively. */
export interface AppNotification {
  id: string;
  userId: string;
  organizationId: string | null;
  /** in_app | email */
  channel: string;
  eventType: string;
  title: string;
  body: string;
  /** queued | sent | failed | read */
  status: string;
  createdAt: string;
  sentAt: string | null;
  [key: string]: unknown;
}
