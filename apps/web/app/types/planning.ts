/**
 * Wedding planning contract (GĐ1, features 15–34).
 * Money is integer VND; dates are ISO strings. Fields the contract does
 * not mark required are modelled nullable so pages render honestly
 * whatever the backend returns instead of assuming values exist.
 */

export type PermissionLevel = 'none' | 'view' | 'edit';

export interface ProjectPermissions {
  guests?: PermissionLevel | string;
  checklist?: PermissionLevel | string;
  schedule?: PermissionLevel | string;
  budget?: PermissionLevel | string;
  giftBook?: PermissionLevel | string;
  documents?: PermissionLevel | string;
  [key: string]: string | undefined;
}

export type ProjectRole = 'owner' | 'partner' | 'family';

export interface WeddingProject {
  id: string;
  title: string;
  groomName: string;
  brideName: string;
  weddingDate?: string | null;
  region?: string | null;
  religion?: string | null;
  scale?: string | null;
  budgetTotal?: number | null;
  myRole?: ProjectRole | string | null;
  myPermissions?: ProjectPermissions | null;
  createdAt?: string | null;
}

export interface LunarDate {
  day: number;
  month: number;
  year: number;
  leap?: boolean;
}

export type EventKind =
  | 'dam_ngo'
  | 'an_hoi'
  | 'gia_tien'
  | 'ruoc_dau'
  | 'tiec_nha_gai'
  | 'tiec_nha_trai'
  | 'bao_hy'
  | 'lai_mat'
  | 'other';

export interface WeddingEvent {
  id: string;
  kind: EventKind | string;
  title: string;
  startsAt?: string | null;
  endsAt?: string | null;
  lunarDateText?: string | null;
  venueName?: string | null;
  address?: string | null;
  mapUrl?: string | null;
  notes?: string | null;
  sortOrder?: number | null;
}

export type ChecklistStatus = 'todo' | 'doing' | 'done';

export interface ChecklistItem {
  id: string;
  title: string;
  category?: string | null;
  dueDate?: string | null;
  status: ChecklistStatus | string;
  assigneeUserId?: string | null;
  assigneeName?: string | null;
  dependsOnId?: string | null;
  eventId?: string | null;
  notes?: string | null;
  daysBefore?: number | null;
  templateCode?: string | null;
}

export type BudgetPayer = 'groom_family' | 'bride_family' | 'couple' | 'shared';

export interface BudgetItem {
  id: string;
  category?: string | null;
  title: string;
  payer?: BudgetPayer | string | null;
  estimated?: number | null;
  quoted?: number | null;
  signed?: number | null;
  paid?: number | null;
  owed?: number | null;
  dueDate?: string | null;
  notes?: string | null;
  vendorTrackingId?: string | null;
}

export interface BudgetTotals {
  estimated?: number | null;
  quoted?: number | null;
  signed?: number | null;
  paid?: number | null;
  owed?: number | null;
}

export interface BudgetResponse {
  items: BudgetItem[];
  totals: BudgetTotals;
  byPayer?: Record<string, BudgetTotals> | null;
  budgetTotal?: number | null;
  overBudget?: boolean;
  warning?: string | null;
}

export type GuestSide = 'groom' | 'bride' | 'both';
export type GuestPriority = 'must' | 'should' | 'optional';
export type RsvpStatus = 'pending' | 'attending' | 'declined';

export interface HouseholdRsvp {
  eventId: string;
  status: RsvpStatus | string;
  attendingCount?: number | null;
  childrenCount?: number | null;
  vegetarianCount?: number | null;
  note?: string | null;
  respondedAt?: string | null;
}

export interface GuestHousehold {
  id: string;
  name: string;
  side?: GuestSide | string | null;
  relation?: string | null;
  priority?: GuestPriority | string | null;
  phone?: string | null;
  email?: string | null;
  address?: string | null;
  invitedCount?: number | null;
  plusOnes?: number | null;
  children?: number | null;
  vegetarianCount?: number | null;
  allergyNotes?: string | null;
  eventIds?: string[] | null;
  rsvps?: HouseholdRsvp[] | null;
  notes?: string | null;
}

export interface GuestImportRow {
  rowNumber: number;
  data: Record<string, unknown>;
  errors?: string[] | null;
  duplicateOf?: string | null;
}

export interface GuestImportPreview {
  headers: string[];
  rows: GuestImportRow[];
  validCount: number;
  errorCount: number;
  duplicateCount: number;
}

export interface GuestSummary {
  households: number;
  invitedPeople: number;
  bySide?: Record<string, number> | null;
  byEvent?: Array<{
    eventId: string;
    invitedHouseholds?: number;
    invitedPeople?: number;
    attending?: number;
    declined?: number;
    pending?: number;
  }> | null;
}

export interface ProjectMember {
  id: string;
  userId?: string | null;
  displayName?: string | null;
  email?: string | null;
  role: ProjectRole | string;
  permissions?: ProjectPermissions | null;
  status?: string | null;
}

export interface ProjectOverview {
  project: WeddingProject;
  events: WeddingEvent[];
  checklist: {
    total: number;
    done: number;
    overdue: number;
    upcoming?: ChecklistItem[] | null;
  };
  budget: {
    estimated?: number | null;
    quoted?: number | null;
    signed?: number | null;
    paid?: number | null;
    owed?: number | null;
    overBudget?: boolean;
  } | null;
  guests: {
    households?: number;
    invitedPeople?: number;
    rsvpByEvent?: GuestSummary['byEvent'];
  };
  vendors: {
    total?: number;
    withoutVendor?: Array<{ categoryCode?: string; categoryName?: string } | string> | null;
  };
  countdownDays?: number | null;
  lunarDate?: LunarDate | null;
}

export type WebsiteTemplate = 'classic' | 'modern' | 'floral';

export interface WeddingPartyMember {
  name: string;
  role?: string | null;
  side?: string | null;
  photoUrl?: string | null;
}

export interface WebsiteFaq {
  question: string;
  answer: string;
}

export interface GiftQr {
  enabled?: boolean;
  bankName?: string | null;
  accountName?: string | null;
  accountNumber?: string | null;
  qrImageUrl?: string | null;
  note?: string | null;
}

export interface WeddingWebsite {
  slug?: string | null;
  template?: WebsiteTemplate | string | null;
  published?: boolean;
  privacy?: 'public' | 'link_only' | string | null;
  headline?: string | null;
  loveStory?: string | null;
  albumUrls?: string[] | null;
  weddingParty?: WeddingPartyMember[] | null;
  dressCode?: string | null;
  faqs?: WebsiteFaq[] | null;
  saveTheDateText?: string | null;
  giftQr?: GiftQr | null;
}

export type ModerationStatus = 'pending' | 'approved' | 'hidden';

export interface WeddingWish {
  id: string;
  name: string;
  message: string;
  status: ModerationStatus | string;
  createdAt?: string | null;
}

export interface GuestPhoto {
  id: string;
  name?: string | null;
  imageUrl: string;
  caption?: string | null;
  status: ModerationStatus | string;
  createdAt?: string | null;
}

export interface InvitationLink {
  id: string;
  householdId: string;
  householdName?: string | null;
  token?: string | null;
  path?: string | null;
  createdAt?: string | null;
  revokedAt?: string | null;
  lastViewedAt?: string | null;
}

export type TableScenario = 'expected' | 'guaranteed' | 'reserve';

export interface PlanTable {
  id?: string | null;
  name: string;
  capacity: number;
  x?: number | null;
  y?: number | null;
  householdIds: string[];
}

export interface TablePlan {
  id: string;
  eventId?: string | null;
  name: string;
  scenario?: TableScenario | string | null;
  seatsPerTable?: number | null;
  tables: PlanTable[];
}

export interface TableScenarios {
  expected: { people: number; tables: number };
  guaranteed: { people: number; tables: number };
  reserve: { people: number; tables: number };
  basis?: string | null;
}

export type GiftKind = 'cash' | 'gold' | 'gift' | 'transfer';

export interface GiftRecord {
  id: string;
  householdId?: string | null;
  giverName: string;
  side?: GuestSide | string | null;
  kind: GiftKind | string;
  amount?: number | null;
  description?: string | null;
  eventId?: string | null;
  receivedAt?: string | null;
  notes?: string | null;
}

export interface GiftBookResponse {
  records: GiftRecord[];
  totals: {
    cashBySide?: Record<string, number> | null;
    totalCash?: number | null;
    count?: number | null;
  };
}

export interface RunOfShowItem {
  id?: string | null;
  time: string;
  title: string;
  cue?: string | null;
  ownerName?: string | null;
  fallback?: string | null;
  durationMinutes?: number | null;
  sortOrder?: number | null;
}

export interface RunOfShow {
  eventId: string;
  items: RunOfShowItem[];
}

export type DocumentKind = 'paperwork' | 'contract' | 'quote' | 'invoice' | 'other';
export type DocumentStatus = 'todo' | 'ready' | 'done';

export interface ProjectDocument {
  id: string;
  title: string;
  kind: DocumentKind | string;
  status: DocumentStatus | string;
  mediaId?: string | null;
  url?: string | null;
  notes?: string | null;
  dueDate?: string | null;
}

export type MoodboardKind = 'image' | 'color' | 'note' | 'decision';

export interface MoodboardItem {
  id: string;
  kind: MoodboardKind | string;
  title?: string | null;
  imageUrl?: string | null;
  colorHex?: string | null;
  note?: string | null;
  createdByName?: string | null;
}

export type VendorTrackingStatus =
  | 'todo'
  | 'shortlisted'
  | 'quoted'
  | 'booked'
  | 'done';

export interface VendorTracking {
  id: string;
  categoryCode?: string | null;
  categoryName?: string | null;
  vendorName?: string | null;
  status: VendorTrackingStatus | string;
  contactName?: string | null;
  phone?: string | null;
  notes?: string | null;
  budgetItemId?: string | null;
}

export interface ReminderItem {
  kind?: string | null;
  title: string;
  dueDate?: string | null;
  daysLeft?: number | null;
}

export interface LunarCalendarResponse {
  solar?: string | null;
  lunar: LunarDate;
  canChiYear?: string | null;
  note?: string | null;
}

/** Public wedding page payload (no auth). */
export interface PublicWeddingPage {
  project: {
    title?: string | null;
    groomName: string;
    brideName: string;
    weddingDate?: string | null;
  };
  website: WeddingWebsite;
  events: WeddingEvent[];
  wishes?: WeddingWish[] | null;
  photos?: GuestPhoto[] | null;
  countdownDays?: number | null;
}

export interface PublicInvitationEvent extends WeddingEvent {
  rsvp?: HouseholdRsvp | null;
  rsvpStatus?: RsvpStatus | string | null;
}

/** Personal invitation payload opened from a household link (no auth). */
export interface PublicInvitation {
  household: { name: string; invitedCount?: number | null };
  project: {
    title?: string | null;
    groomName: string;
    brideName: string;
    weddingDate?: string | null;
  };
  website?: (WeddingWebsite & { slug?: string | null }) | null;
  events: PublicInvitationEvent[];
}

export interface GuestCheckIn {
  id: string;
  householdId: string;
  householdName?: string;
  eventId: string;
  method?: string;
  arrivedCount?: number;
  clientId?: string;
  checkedInAt?: string;
  duplicate?: boolean;
}
