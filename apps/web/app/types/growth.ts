/**
 * GĐ5 growth/platform API shapes (subscription, sponsored placements,
 * partner referrals, AI assistant, integrations, loyalty, concierge,
 * admin platform). Fields the contract does not pin down stay optional
 * and pages render defensively instead of assuming a final schema.
 */

export interface PlanLimits {
  branches?: number | null;
  staff?: number | null;
  listings?: number | null;
  leadsPerMonth?: number | null;
  [key: string]: unknown;
}

export interface SubscriptionPlan {
  code: string;
  name: string;
  priceVnd: number;
  /** True while pricing is an assumed default, not a decided price. */
  priceAssumed?: boolean;
  billingPeriod?: string;
  limits?: PlanLimits;
  features?: string[];
  [key: string]: unknown;
}

export interface OrganizationSubscription {
  plan?: SubscriptionPlan | string | null;
  planCode?: string;
  status?: string;
  trialEndsAt?: string | null;
  currentPeriodEnd?: string | null;
  usage?: {
    branches?: number;
    staff?: number;
    listings?: number;
    leadsThisMonth?: number;
    [key: string]: unknown;
  };
  limits?: PlanLimits;
  [key: string]: unknown;
}

export interface SponsoredPlacement {
  id: string;
  placement?: string;
  title?: string;
  startsAt?: string;
  endsAt?: string;
  budgetVnd?: number;
  status?: string;
  [key: string]: unknown;
}

export interface ReferralCode {
  id: string;
  code?: string;
  label?: string;
  url?: string;
  clicks?: number;
  conversions?: number;
  createdAt?: string;
  [key: string]: unknown;
}

export interface PartnerCommission {
  id: string;
  amountVnd?: number;
  commissionVnd?: number;
  status?: string;
  description?: string;
  referralCode?: string;
  createdAt?: string;
  [key: string]: unknown;
}

export interface PlatformCampaign {
  id: string;
  title?: string;
  name?: string;
  description?: string;
  startsAt?: string;
  endsAt?: string;
  status?: string;
  [key: string]: unknown;
}

export interface AiAssistantReply {
  reply: string;
  basis?: string[];
  /** True when the answer comes from local heuristics, not external AI. */
  localHeuristic?: boolean;
  [key: string]: unknown;
}

export type ImportSuggestionKind = 'guests' | 'quote' | 'seating' | 'budget';

export interface ImportSuggestion {
  id: string;
  kind: ImportSuggestionKind | string;
  status: string;
  items?: unknown[];
  [key: string]: unknown;
}

export interface ApiKeyRecord {
  id: string;
  name?: string;
  label?: string;
  prefix?: string;
  scopes?: string[];
  lastUsedAt?: string | null;
  createdAt?: string;
  /** Full secret, present only in the create response (shown once). */
  apiKey?: string;
  [key: string]: unknown;
}

export interface WebhookEndpoint {
  id: string;
  url?: string;
  events?: string[];
  status?: string;
  createdAt?: string;
  [key: string]: unknown;
}

export interface WebhookDelivery {
  id: string;
  endpointId?: string;
  eventType?: string;
  status?: string;
  statusCode?: number;
  attemptedAt?: string;
  createdAt?: string;
  [key: string]: unknown;
}

export interface LoyaltyAccount {
  points?: number;
  tier?: string;
  expiring?: number | { points?: number; expiresAt?: string } | null;
  [key: string]: unknown;
}

export interface ConciergeRequest {
  id: string;
  projectId?: string | null;
  topic?: string;
  detail?: string;
  status?: string;
  createdAt?: string;
  [key: string]: unknown;
}

export interface PartnerOffer {
  id: string;
  kind?: string;
  title?: string;
  name?: string;
  description?: string;
  partnerName?: string;
  url?: string;
  discountText?: string;
  validUntil?: string;
  [key: string]: unknown;
}

export interface FraudSignal {
  id: string;
  kind?: string;
  type?: string;
  severity?: string;
  status?: string;
  title?: string;
  description?: string;
  subjectType?: string;
  subjectId?: string;
  createdAt?: string;
  [key: string]: unknown;
}

export interface FeatureFlag {
  key: string;
  enabled: boolean;
  description?: string;
  [key: string]: unknown;
}
