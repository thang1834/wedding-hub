/**
 * Marketplace contract (GĐ2, features 35+). Money is integer VND; dates
 * are ISO strings. Fields beyond the agreed contract are modelled
 * optional/nullable so pages render honestly whatever the backend
 * returns instead of assuming values exist. The API base URL already
 * includes `/api/v1`, so call sites use paths like `/marketplace/vendors`.
 */

export interface VendorCard {
  id: string;
  organizationId: string;
  slug: string;
  name: string;
  intro?: string | null;
  categories?: string[];
  province?: string | null;
  district?: string | null;
  serviceAreas?: string[];
  styles?: string[];
  priceFromVnd?: number | null;
  ratingAverage?: number | null;
  ratingCount?: number | null;
  verified?: boolean;
  /** Paid placement: the UI must label it "Quảng cáo". */
  featured?: boolean;
  /** Seed/demo listing: the UI must label it "Dữ liệu demo". */
  isDemo?: boolean;
  availabilityEnabled?: boolean;
  coverUrl?: string | null;
}

export interface VendorPackage {
  id: string;
  name: string;
  category?: string | null;
  priceFromVnd?: number | null;
  priceToVnd?: number | null;
  unit?: string | null;
  includes?: string[];
  excludes?: string[];
  surcharges?: Array<{ label: string; note?: string | null }>;
  description?: string | null;
  status?: string | null;
}

export interface Coupon {
  id?: string;
  code: string;
  title?: string | null;
  /** percent | fixed (backend enum, rendered defensively). */
  discountType?: string | null;
  discountValue?: number | null;
  maxDiscountVnd?: number | null;
  minAmountVnd?: number | null;
  minOrderVnd?: number | null;
  categories?: string[];
  provinces?: string[];
  active?: boolean;
  eventDateFrom?: string | null;
  eventDateTo?: string | null;
  usageLimit?: number | null;
  validFrom?: string | null;
  validUntil?: string | null;
  /** standard | empty_slot | ... (backend enum). */
  kind?: string | null;
  category?: string | null;
  province?: string | null;
  status?: string | null;
  quantity?: number | null;
  usedCount?: number | null;
}

export interface VendorReview {
  id: string;
  rating: number;
  body?: string | null;
  authorName?: string | null;
  reply?: string | null;
  createdAt?: string | null;
}

export interface VendorDetail extends VendorCard {
  description?: string | null;
  address?: string | null;
  openingHours?: string | null;
  cancellationSummary?: string | null;
  portfolio?: Array<{ url: string; caption?: string | null }>;
  packages?: VendorPackage[];
  coupons?: Coupon[];
  reviews?: VendorReview[];
}

export interface VendorListResponse {
  items: VendorCard[];
  total: number;
  page: number;
  pageSize: number;
}

export interface Recommendation {
  vendor: VendorCard;
  reasons?: string[];
}

export interface GuideSummary {
  slug: string;
  title: string;
  excerpt?: string | null;
  category?: string | null;
  region?: string | null;
  tags?: string[];
  publishedAt?: string | null;
  coverUrl?: string | null;
  isDemo?: boolean;
}

export interface GuideDetail extends GuideSummary {
  body?: string | null;
}

export interface CategoryProvinceLanding {
  category?: string | { code?: string; nameVi?: string; slug?: string } | null;
  province?: string | { code?: string; nameVi?: string; slug?: string } | null;
  vendors?: VendorCard[];
  guides?: GuideSummary[];
}

export interface FreelancerCard {
  id: string;
  slug: string;
  name: string;
  role?: string | null;
  intro?: string | null;
  province?: string | null;
  district?: string | null;
  styles?: string[];
  priceFromVnd?: number | null;
  experienceYears?: number | null;
  ratingAverage?: number | null;
  ratingCount?: number | null;
  verified?: boolean;
  featured?: boolean;
  isDemo?: boolean;
  coverUrl?: string | null;
  organizationId?: string | null;
}

export interface FreelancerDetail extends FreelancerCard {
  description?: string | null;
  serviceAreas?: string[];
  portfolio?: Array<{ url: string; caption?: string | null }>;
  packages?: VendorPackage[];
  reviews?: VendorReview[];
}

export interface Combo {
  id: string;
  title: string;
  description?: string | null;
  priceFromVnd?: number | null;
  members?: Array<{
    organizationId: string;
    name: string;
    slug?: string | null;
  }>;
}

export interface EmptySlotOffer {
  coupon: Coupon;
  vendor: VendorCard;
}

// --- Quote requests (RFQ), leads and quotes ------------------------------

export interface QuoteLineItem {
  label: string;
  quantity?: number | null;
  unitPriceVnd?: number | null;
  amountVnd?: number | null;
}

export interface Quote {
  id: string;
  leadId?: string | null;
  organizationId?: string | null;
  vendorName?: string | null;
  version?: number | null;
  status?: string | null;
  validUntil?: string | null;
  lineItems?: QuoteLineItem[];
  subtotalVnd?: number | null;
  vatIncluded?: boolean;
  vatRatePercent?: number | null;
  vatAmountVnd?: number | null;
  totalVnd?: number | null;
  terms?: string | null;
  excludes?: string[];
  createdAt?: string | null;
}

export interface QuoteLead {
  id: string;
  organizationId?: string | null;
  vendorName?: string | null;
  status?: string | null;
  createdAt?: string | null;
  respondedAt?: string | null;
  /** Vendor-side lead detail may embed the couple's request fields. */
  quoteRequestId?: string | null;
  category?: string | null;
  eventDate?: string | null;
  province?: string | null;
  venue?: string | null;
  guestCount?: number | null;
  budgetMinVnd?: number | null;
  budgetMaxVnd?: number | null;
  needs?: string | null;
  coupleName?: string | null;
  sharePhone?: boolean;
  phone?: string | null;
  quotes?: Quote[];
  request?: QuoteRequest | null;
  [key: string]: unknown;
}

export interface QuoteRequest {
  id: string;
  weddingProjectId?: string | null;
  category?: string | null;
  eventDate?: string | null;
  province?: string | null;
  venue?: string | null;
  guestCount?: number | null;
  budgetMinVnd?: number | null;
  budgetMaxVnd?: number | null;
  needs?: string | null;
  sharePhone?: boolean;
  coupleName?: string | null;
  phone?: string | null;
  status?: string | null;
  createdAt?: string | null;
  leads?: QuoteLead[];
  quotes?: Quote[];
}

export interface QuoteRequestDetail {
  request: QuoteRequest;
  leads?: QuoteLead[];
  quotes?: Quote[];
}

// --- Messages -------------------------------------------------------------

export interface MessageThread {
  id: string;
  leadId?: string | null;
  vendorName?: string | null;
  coupleName?: string | null;
  lastMessageAt?: string | null;
  lastMessagePreview?: string | null;
  unreadCount?: number | null;
}

export interface ThreadMessage {
  id: string;
  body: string;
  senderName?: string | null;
  senderUserId?: string | null;
  mine?: boolean;
  isMine?: boolean;
  createdAt?: string | null;
}

// --- Favorites / shortlist ------------------------------------------------

export interface Favorite {
  id: string;
  vendorOrganizationId?: string | null;
  note?: string | null;
  createdAt?: string | null;
  vendor?: VendorCard | null;
}

// --- Vendor organisation management ---------------------------------------

export interface VendorProfile {
  organizationId?: string;
  slug?: string | null;
  name?: string | null;
  intro?: string | null;
  description?: string | null;
  categories?: string[];
  province?: string | null;
  district?: string | null;
  address?: string | null;
  serviceAreas?: string[];
  styles?: string[];
  priceFromVnd?: number | null;
  coverUrl?: string | null;
  openingHours?: string | null;
  cancellationSummary?: string | null;
  availabilityEnabled?: boolean;
  verified?: boolean;
  verificationStatus?: string | null;
  featured?: boolean;
  isDemo?: boolean;
  status?: string | null;
  published?: boolean;
  publishedAt?: string | null;
  portfolio?: Array<{ url: string; caption?: string | null }>;
  [key: string]: unknown;
}

export interface LeadReport {
  profileViews?: number | null;
  rfqCount?: number | null;
  respondedCount?: number | null;
  responseRate?: number | null;
  quoteCount?: number | null;
  avgResponseHours?: number | null;
}

export interface CouponValidation {
  valid: boolean;
  discountVnd?: number | null;
  reason?: string | null;
}
