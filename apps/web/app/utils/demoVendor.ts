/**
 * Vendor / admin demo mock data (NUXT_PUBLIC_DEMO_MODE=true only).
 *
 * Answers the API routes used by the vendor dashboards
 * (nha-cung-cap/quan-ly, dat-lich, van-hanh, tang-truong), the platform
 * admin pages (quan-tri/*), partner referrals (doi-tac), loyalty /
 * concierge / offers (uu-dai) and the dashboard shell
 * (bang-dieu-khien) with labelled sample data, so the static demo
 * preview renders rich screens without a backend.
 *
 * Everything is coherent around one vendor — Studio Ánh Sáng (demo),
 * organisation `demo-org-studio` (the same vendor as utils/demoData) —
 * with the demo couple Minh & Anh (demo) as a client. Dates are
 * relative to today, money is integer VND, names carry "(demo)" and
 * records carry `isDemo: true`. No external images: gallery photos are
 * inline SVG placeholders. Mutations echo a simulated success merged
 * with the request body; nothing is persisted, so a reload returns to
 * the seeded state. Unknown routes return `undefined` so the caller
 * can fall through to its own fallback.
 */

type Rec = Record<string, unknown>;

const ORG_ID = 'demo-org-studio';
const VENDOR_NAME = 'Studio Ánh Sáng (demo)';
const DEMO_NOTE = 'Dữ liệu demo — số liệu mẫu, không phải giao dịch thật.';

// --- Date helpers (relative to today) ---------------------------------------

function at(daysFromNow: number, hour = 9, minute = 0): string {
  const date = new Date();
  date.setDate(date.getDate() + daysFromNow);
  date.setHours(hour, minute, 0, 0);
  return date.toISOString();
}

function dateOnly(daysFromNow: number): string {
  const date = new Date();
  date.setDate(date.getDate() + daysFromNow);
  const pad = (value: number) => String(value).padStart(2, '0');
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

/** A day-of-month in a month offset from the current month (clamped). */
function monthAt(monthOffset: number, day: number, hour = 9): string {
  const now = new Date();
  const lastDay = new Date(
    now.getFullYear(),
    now.getMonth() + monthOffset + 1,
    0,
  ).getDate();
  const date = new Date(
    now.getFullYear(),
    now.getMonth() + monthOffset,
    Math.min(day, lastDay),
    hour,
    0,
    0,
    0,
  );
  return date.toISOString();
}

function periodOf(monthOffset = 0): string {
  const now = new Date();
  const date = new Date(now.getFullYear(), now.getMonth() + monthOffset, 1);
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}`;
}

function isCurrentMonth(iso: string): boolean {
  const date = new Date(iso);
  const now = new Date();
  return (
    date.getFullYear() === now.getFullYear() &&
    date.getMonth() === now.getMonth()
  );
}

// --- Small shared helpers -----------------------------------------------------

function list<T>(items: T[]): { items: T[]; total: number; isDemo: true } {
  return { items, total: items.length, isDemo: true };
}

function asRecord(body: unknown): Rec {
  return body && typeof body === 'object' && !Array.isArray(body)
    ? (body as Rec)
    : {};
}

let createSeq = 0;

/** Simulated mutation success: seeded defaults merged with the body. */
function echo(id: string, body: unknown, defaults: Rec = {}): Rec {
  return {
    ...defaults,
    ...asRecord(body),
    id,
    isDemo: true,
    updatedAt: at(0, new Date().getHours()),
  };
}

function createdId(prefix: string): string {
  createSeq += 1;
  return `demo-${prefix}-new-${createSeq}`;
}

function sumBy<T>(items: T[], pick: (item: T) => number): number {
  return items.reduce((sum, item) => sum + pick(item), 0);
}

function countBy<T>(items: T[], pick: (item: T) => string): Rec {
  const counts: Rec = {};
  for (const item of items) {
    const key = pick(item);
    counts[key] = (typeof counts[key] === 'number' ? counts[key] : 0) + 1;
  }
  return counts;
}

// --- Core coherent dataset ------------------------------------------------------

/** Demo couples; index 0 is Minh & Anh (demo), the demoData couple. */
const COUPLES = [
  { name: 'Minh & Anh (demo)', province: 'ha-noi', venue: 'Nhà hàng mẫu, Cầu Giấy (demo)', guests: 320, budgetMaxVnd: 25_000_000, eventInDays: 74 },
  { name: 'Tuấn & Linh (demo)', province: 'ha-noi', venue: 'Tư gia nhà gái (demo)', guests: 180, budgetMaxVnd: 15_000_000, eventInDays: 41 },
  { name: 'Hùng & Mai (demo)', province: 'bac-ninh', venue: 'Trung tâm tiệc mẫu, TP. Bắc Ninh (demo)', guests: 450, budgetMaxVnd: 30_000_000, eventInDays: 96 },
  { name: 'Đức & Thảo (demo)', province: 'ha-noi', venue: 'Khách sạn mẫu, Hoàn Kiếm (demo)', guests: 260, budgetMaxVnd: 20_000_000, eventInDays: 58 },
  { name: 'Nam & Phương (demo)', province: 'hung-yen', venue: 'Nhà văn hóa mẫu (demo)', guests: 220, budgetMaxVnd: 12_000_000, eventInDays: 33 },
  { name: 'Khoa & Vy (demo)', province: 'ha-noi', venue: 'Sảnh tiệc mẫu, Thanh Xuân (demo)', guests: 380, budgetMaxVnd: 28_000_000, eventInDays: 121 },
  { name: 'Long & Trang (demo)', province: 'hai-phong', venue: 'Nhà hàng mẫu, Ngô Quyền (demo)', guests: 300, budgetMaxVnd: 18_000_000, eventInDays: 67 },
  { name: 'Phúc & Hà (demo)', province: 'ha-noi', venue: 'Resort mẫu, Sóc Sơn (demo)', guests: 150, budgetMaxVnd: 22_000_000, eventInDays: 88 },
  { name: 'Sơn & Ngọc (demo)', province: 'bac-ninh', venue: 'Tư gia nhà trai (demo)', guests: 200, budgetMaxVnd: 14_000_000, eventInDays: 49 },
  { name: 'Việt & Chi (demo)', province: 'ha-noi', venue: 'Sảnh tiệc mẫu, Cầu Giấy (demo)', guests: 340, budgetMaxVnd: 26_000_000, eventInDays: 105 },
  { name: 'An & Bình (demo)', province: 'da-nang', venue: 'Khách sạn mẫu, Hải Châu (demo)', guests: 240, budgetMaxVnd: 19_000_000, eventInDays: 79 },
  { name: 'Dũng & Hằng (demo)', province: 'ha-noi', venue: 'Nhà hàng mẫu, Đống Đa (demo)', guests: 280, budgetMaxVnd: 16_000_000, eventInDays: 52 },
] as const;

const LEAD_STATUSES = [
  'accepted', 'new', 'seen', 'responded', 'quoted', 'new',
  'seen', 'quoted', 'accepted', 'quoted', 'responded', 'declined',
] as const;

const CRM_STATUSES = [
  'won', 'new', 'contacted', 'consulting', 'quoted', 'new',
  'contacted', 'quoted', 'won', 'consulting', 'consulting', 'lost',
] as const;

const CRM_SOURCES = [
  'marketplace', 'facebook', 'marketplace', 'referral', 'marketplace',
  'walk_in', 'facebook', 'marketplace', 'referral', 'marketplace',
  'facebook', 'marketplace',
] as const;

function demoPhone(index: number): string {
  return `09000000${String(index + 1).padStart(2, '0')}`;
}

interface DemoQuote extends Rec {
  id: string;
  leadId: string;
  totalVnd: number;
}

function buildQuote(
  leadIndex: number,
  status: string,
  totalVnd: number,
  version = 1,
): DemoQuote {
  const main = Math.round(totalVnd * 0.7);
  return {
    id: `demo-quote-${leadIndex + 1}${version > 1 ? `-v${version}` : ''}`,
    leadId: `demo-lead-${leadIndex + 1}`,
    organizationId: ORG_ID,
    vendorName: VENDOR_NAME,
    version,
    status,
    validUntil: dateOnly(21),
    lineItems: [
      { label: 'Chụp phóng sự ngày cưới (demo)', quantity: 1, unitPriceVnd: main, amountVnd: main },
      { label: 'Album + file chỉnh sửa (demo)', quantity: 1, unitPriceVnd: totalVnd - main, amountVnd: totalVnd - main },
    ],
    subtotalVnd: totalVnd,
    vatIncluded: true,
    vatRatePercent: 8,
    vatAmountVnd: Math.round((totalVnd * 8) / 108),
    totalVnd,
    terms: 'Điều khoản mẫu (demo): đặt cọc 30%, đổi lịch miễn phí trước 14 ngày.',
    excludes: ['Chi phí di chuyển ngoài Hà Nội (demo)'],
    createdAt: at(-(leadIndex + 2), 10),
    isDemo: true,
  };
}

/** Six quotes spread over the quoted / accepted / responded leads. */
function buildQuotes(): DemoQuote[] {
  return [
    buildQuote(0, 'accepted', 14_900_000),
    buildQuote(3, 'sent', 12_900_000),
    buildQuote(4, 'viewed', 8_900_000),
    buildQuote(7, 'sent', 18_900_000),
    buildQuote(8, 'accepted', 11_900_000),
    buildQuote(9, 'sent', 16_900_000),
  ];
}

function buildLeads(): Rec[] {
  const quotes = buildQuotes();
  return COUPLES.map((couple, index) => {
    const status = LEAD_STATUSES[index] ?? 'new';
    const leadQuotes = quotes.filter(
      (quote) => quote.leadId === `demo-lead-${index + 1}`,
    );
    const request = {
      id: `demo-quote-request-${index + 1}`,
      weddingProjectId: `demo-project-${index + 1}`,
      category: index % 3 === 2 ? 'photo-video' : 'studio',
      eventDate: dateOnly(couple.eventInDays),
      province: couple.province,
      venue: couple.venue,
      guestCount: couple.guests,
      budgetMinVnd: Math.round(couple.budgetMaxVnd * 0.6),
      budgetMaxVnd: couple.budgetMaxVnd,
      needs:
        'Nhu cầu mẫu (demo): chụp phóng sự tự nhiên, album 30 trang, ' +
        'file gốc đã chỉnh màu, ekip đến sớm 1 giờ.',
      sharePhone: index % 4 !== 1,
      coupleName: couple.name,
      phone: index % 4 !== 1 ? demoPhone(index) : null,
      status: status === 'accepted' ? 'booked' : 'open',
      createdAt: at(-(index + 1), 9),
    };
    return {
      id: `demo-lead-${index + 1}`,
      organizationId: ORG_ID,
      vendorName: VENDOR_NAME,
      status,
      createdAt: at(-(index + 1), 9),
      respondedAt:
        status === 'new' || status === 'seen' ? null : at(-index, 14),
      quoteRequestId: request.id,
      category: request.category,
      eventDate: request.eventDate,
      province: couple.province,
      venue: couple.venue,
      guestCount: couple.guests,
      budgetMinVnd: request.budgetMinVnd,
      budgetMaxVnd: couple.budgetMaxVnd,
      needs: request.needs,
      coupleName: couple.name,
      sharePhone: request.sharePhone,
      phone: request.phone,
      quotes: leadQuotes,
      request,
      isDemo: true,
    };
  });
}

function buildCrmLeads(): Rec[] {
  return COUPLES.map((couple, index) => ({
    id: `demo-crm-lead-${index + 1}`,
    organizationId: ORG_ID,
    customerName: couple.name,
    phone: demoPhone(index),
    weddingDate: dateOnly(couple.eventInDays),
    source: CRM_SOURCES[index] ?? 'marketplace',
    status: CRM_STATUSES[index] ?? 'new',
    budgetMaxVnd: couple.budgetMaxVnd,
    needs: 'Ghi chú CRM mẫu (demo): quan tâm gói phóng sự + album.',
    lostReason:
      CRM_STATUSES[index] === 'lost' ? 'Khách chọn nơi khác (demo)' : null,
    ownerStaffId: 'demo-staff-2',
    nextFollowUpAt: at(index % 5, 10),
    createdAt: at(-(index + 3), 9),
    updatedAt: at(-(index % 4), 15),
    isDemo: true,
  }));
}

interface DemoBooking extends Rec {
  id: string;
  status: string;
  startsAt: string;
  totalVnd: number;
  paidVnd: number;
  coupleName: string;
}

/**
 * Twelve bookings: eight starting in the current month, two completed
 * last month and two confirmed next month.
 */
function buildBookings(): DemoBooking[] {
  const rows: Array<{
    couple: number;
    monthOffset: number;
    day: number;
    status: string;
    totalVnd: number;
    paidRatio: number;
  }> = [
    { couple: 0, monthOffset: 0, day: 6, status: 'confirmed', totalVnd: 14_900_000, paidRatio: 0.3 },
    { couple: 8, monthOffset: 0, day: 9, status: 'confirmed', totalVnd: 11_900_000, paidRatio: 0.5 },
    { couple: 3, monthOffset: 0, day: 12, status: 'deposit_pending', totalVnd: 12_900_000, paidRatio: 0 },
    { couple: 4, monthOffset: 0, day: 15, status: 'confirmed', totalVnd: 8_900_000, paidRatio: 1 },
    { couple: 7, monthOffset: 0, day: 18, status: 'held', totalVnd: 18_900_000, paidRatio: 0 },
    { couple: 9, monthOffset: 0, day: 21, status: 'confirmed', totalVnd: 16_900_000, paidRatio: 0.3 },
    { couple: 1, monthOffset: 0, day: 24, status: 'inquiry', totalVnd: 9_900_000, paidRatio: 0 },
    { couple: 6, monthOffset: 0, day: 27, status: 'in_progress', totalVnd: 13_900_000, paidRatio: 0.8 },
    { couple: 2, monthOffset: -1, day: 14, status: 'completed', totalVnd: 21_900_000, paidRatio: 1 },
    { couple: 5, monthOffset: -1, day: 22, status: 'completed', totalVnd: 19_900_000, paidRatio: 1 },
    { couple: 10, monthOffset: 1, day: 8, status: 'confirmed', totalVnd: 15_900_000, paidRatio: 0.3 },
    { couple: 11, monthOffset: 1, day: 19, status: 'deposit_pending', totalVnd: 10_900_000, paidRatio: 0 },
  ];
  return rows.map((row, index) => {
    const couple = COUPLES[row.couple] ?? COUPLES[0];
    const startsAt = monthAt(row.monthOffset, row.day, 7);
    return {
      id: `demo-booking-${index + 1}`,
      organizationId: ORG_ID,
      vendorName: VENDOR_NAME,
      weddingProjectId: `demo-project-${row.couple + 1}`,
      quoteId: index === 0 ? 'demo-quote-1' : null,
      coupleName: couple.name,
      status: row.status,
      startsAt,
      endsAt: monthAt(row.monthOffset, row.day, 15),
      totalVnd: row.totalVnd,
      paidVnd: Math.round(row.totalVnd * row.paidRatio),
      location: couple.venue,
      createdAt: at(-(20 + index), 10),
      isDemo: true,
    };
  });
}

function bookingsThisMonth(): DemoBooking[] {
  return buildBookings().filter((booking) => isCurrentMonth(booking.startsAt));
}

function revenueThisMonthVnd(): number {
  return sumBy(bookingsThisMonth(), (booking) => booking.totalVnd);
}

function collectedThisMonthVnd(): number {
  return sumBy(bookingsThisMonth(), (booking) => booking.paidVnd);
}

// --- Vendor profile, packages, coupons, lead report ----------------------------

function buildProfile(): Rec {
  return {
    organizationId: ORG_ID,
    slug: 'studio-anh-cuoi-demo',
    name: VENDOR_NAME,
    intro:
      'Hồ sơ mẫu: studio chụp ảnh cưới phong cách tự nhiên, ekip đi tỉnh. ' +
      'Đây là dữ liệu demo, không phải nhà cung cấp thật.',
    description:
      'Trang mẫu để xem trước giao diện quản lý gian hàng: hồ sơ, gói ' +
      'dịch vụ, mã ưu đãi và yêu cầu báo giá đều là dữ liệu demo.',
    categories: ['studio', 'photo-video'],
    province: 'ha-noi',
    district: 'Cầu Giấy',
    address: 'Địa chỉ mẫu, Cầu Giấy',
    serviceAreas: ['ha-noi', 'bac-ninh', 'hung-yen'],
    styles: ['natural', 'editorial'],
    priceFromVnd: 8_900_000,
    coverUrl: null,
    openingHours: '08:00–20:00 hằng ngày (mẫu)',
    cancellationSummary: 'Chính sách mẫu: đổi lịch miễn phí trước 14 ngày.',
    availabilityEnabled: true,
    verified: false,
    verificationStatus: 'pending',
    featured: true,
    isDemo: true,
    status: 'published',
    published: true,
    publishedAt: at(-90, 9),
    ratingAverage: 4.8,
    ratingCount: 12,
    portfolio: [],
  };
}

function buildPackages(): Rec[] {
  return [
    {
      id: 'demo-pkg-studio-1',
      name: 'Gói chụp studio (demo)',
      category: 'studio',
      priceFromVnd: 8_900_000,
      priceToVnd: 12_900_000,
      unit: 'gói',
      includes: ['2 trang phục', 'Album 30 trang', 'File gốc đã chỉnh màu'],
      excludes: ['Chi phí di chuyển ngoài Hà Nội'],
      surcharges: [{ label: 'Chụp thêm buổi tối', note: 'Giá mẫu (demo)' }],
      description: 'Giá mẫu minh họa, chưa phải báo giá thật.',
      status: 'active',
      isDemo: true,
    },
    {
      id: 'demo-pkg-studio-2',
      name: 'Gói phóng sự ngày cưới (demo)',
      category: 'photo-video',
      priceFromVnd: 14_900_000,
      priceToVnd: 19_900_000,
      unit: 'ngày',
      includes: ['1 quay phim + 1 chụp ảnh', 'Video highlight 3–5 phút'],
      excludes: ['In ấn phát sinh'],
      surcharges: [],
      description: 'Giá mẫu minh họa, chưa phải báo giá thật.',
      status: 'active',
      isDemo: true,
    },
    {
      id: 'demo-pkg-studio-3',
      name: 'Gói pre-wedding ngoại cảnh (demo)',
      category: 'studio',
      priceFromVnd: 11_900_000,
      priceToVnd: 16_900_000,
      unit: 'gói',
      includes: ['3 trang phục', 'Xe di chuyển trong ngày', 'Album 25 trang'],
      excludes: ['Vé vào điểm chụp'],
      surcharges: [{ label: 'Chụp bình minh', note: 'Giá mẫu (demo)' }],
      description: 'Giá mẫu minh họa, chưa phải báo giá thật.',
      status: 'active',
      isDemo: true,
    },
    {
      id: 'demo-pkg-studio-4',
      name: 'Gói quay highlight + flycam (demo)',
      category: 'photo-video',
      priceFromVnd: 9_900_000,
      priceToVnd: 13_900_000,
      unit: 'ngày',
      includes: ['2 quay phim', 'Flycam (nơi được phép bay)', 'Video 5–7 phút'],
      excludes: ['Giấy phép bay khu vực hạn chế'],
      surcharges: [],
      description: 'Giá mẫu minh họa, chưa phải báo giá thật.',
      status: 'active',
      isDemo: true,
    },
  ];
}

function buildCoupons(): Rec[] {
  return [
    {
      id: 'demo-coupon-1',
      code: 'DEMO10',
      title: 'Mã mẫu giảm 10% (demo)',
      discountType: 'percent',
      discountValue: 10,
      maxDiscountVnd: 1_500_000,
      minAmountVnd: 8_000_000,
      minOrderVnd: 8_000_000,
      categories: ['studio'],
      provinces: ['ha-noi'],
      active: true,
      kind: 'standard',
      category: 'studio',
      province: 'ha-noi',
      status: 'active',
      usageLimit: 50,
      quantity: 50,
      usedCount: 7,
      validFrom: dateOnly(-30),
      validUntil: dateOnly(60),
      isDemo: true,
    },
    {
      id: 'demo-coupon-2',
      code: 'DEMO-LICHTRONG',
      title: 'Ưu đãi lịch trống ngày thường (demo)',
      discountType: 'fixed',
      discountValue: 1_000_000,
      maxDiscountVnd: 1_000_000,
      minAmountVnd: 10_000_000,
      minOrderVnd: 10_000_000,
      categories: ['photo-video'],
      provinces: ['ha-noi', 'bac-ninh'],
      active: true,
      kind: 'empty_slot',
      category: 'photo-video',
      province: 'ha-noi',
      status: 'active',
      usageLimit: 10,
      quantity: 10,
      usedCount: 3,
      validFrom: dateOnly(-7),
      validUntil: dateOnly(30),
      eventDateFrom: dateOnly(7),
      eventDateTo: dateOnly(45),
      isDemo: true,
    },
    {
      id: 'demo-coupon-3',
      code: 'DEMO500K',
      title: 'Mã mẫu giảm 500.000 ₫ đơn đầu (demo)',
      discountType: 'fixed',
      discountValue: 500_000,
      maxDiscountVnd: 500_000,
      minAmountVnd: 5_000_000,
      minOrderVnd: 5_000_000,
      categories: ['studio', 'photo-video'],
      provinces: ['ha-noi'],
      active: false,
      kind: 'first_order',
      category: 'studio',
      province: 'ha-noi',
      status: 'paused',
      usageLimit: 100,
      quantity: 100,
      usedCount: 18,
      validFrom: dateOnly(-90),
      validUntil: dateOnly(15),
      isDemo: true,
    },
  ];
}

function buildLeadReport(): Rec {
  const leads = buildLeads();
  const responded = leads.filter((lead) =>
    ['responded', 'quoted', 'accepted'].includes(String(lead.status)),
  ).length;
  return {
    profileViews: 1_248,
    rfqCount: leads.length,
    respondedCount: responded,
    responseRate: Math.round((responded / leads.length) * 1000) / 1000,
    quoteCount: buildQuotes().length,
    avgResponseHours: 3.5,
    bookingsThisMonth: bookingsThisMonth().length,
    revenueThisMonthVnd: revenueThisMonthVnd(),
    collectedThisMonthVnd: collectedThisMonthVnd(),
    leadsByStatus: countBy(leads, (lead) => String(lead.status)),
    currency: 'VND',
    period: periodOf(),
    note: DEMO_NOTE,
    isDemo: true,
  };
}

// --- Staff, inventory and operations collections --------------------------------

const STAFF = [
  { name: 'Quản lý Studio (demo)', roles: ['manager'], type: 'employee' },
  { name: 'Nhiếp ảnh gia chính (demo)', roles: ['photographer'], type: 'employee' },
  { name: 'Nhiếp ảnh gia phụ (demo)', roles: ['photographer', 'retoucher'], type: 'employee' },
  { name: 'Quay phim chính (demo)', roles: ['videographer'], type: 'employee' },
  { name: 'Chuyên viên retouch (demo)', roles: ['retoucher'], type: 'employee' },
  { name: 'Tư vấn viên (demo)', roles: ['sales', 'consultant'], type: 'employee' },
  { name: 'Trợ lý ekip (demo)', roles: ['assistant'], type: 'contractor' },
] as const;

function buildStaff(): Rec[] {
  return STAFF.map((staff, index) => ({
    id: `demo-staff-${index + 1}`,
    organizationId: ORG_ID,
    displayName: staff.name,
    roles: [...staff.roles],
    employmentType: staff.type,
    status: 'active',
    phone: demoPhone(20 + index),
    email: `staff${index + 1}.demo@example.com`,
    branchId: 'demo-branch-1',
    maxShiftsPerDay: 2,
    minRestHours: 8,
    createdAt: at(-(120 - index * 7), 9),
    isDemo: true,
  }));
}

function buildShifts(): Rec[] {
  return buildBookings()
    .slice(0, 8)
    .map((booking, index) => {
      const staff = STAFF[(index % 6) + 1] ?? STAFF[1];
      return {
        id: `demo-shift-${index + 1}`,
        organizationId: ORG_ID,
        staffId: `demo-staff-${(index % 6) + 2}`,
        staffName: staff.name,
        role: staff.roles[0],
        bookingId: booking.id,
        title: `Ca chụp ${booking.coupleName}`,
        startsAt: booking.startsAt,
        endsAt: booking.endsAt,
        status: index % 3 === 2 ? 'scheduled' : 'confirmed',
        isDemo: true,
      };
    });
}

function buildLeaveRequests(): Rec[] {
  return [
    { id: 'demo-leave-1', staffId: 'demo-staff-5', staffName: STAFF[4].name, startsAt: at(12, 8), endsAt: at(13, 18), reason: 'Việc gia đình (demo)', status: 'approved' },
    { id: 'demo-leave-2', staffId: 'demo-staff-7', staffName: STAFF[6].name, startsAt: at(20, 8), endsAt: at(20, 18), reason: 'Nghỉ phép năm (demo)', status: 'pending' },
    { id: 'demo-leave-3', staffId: 'demo-staff-3', staffName: STAFF[2].name, startsAt: at(-9, 8), endsAt: at(-8, 18), reason: 'Nghỉ ốm (demo)', status: 'approved' },
  ].map((row) => ({ ...row, organizationId: ORG_ID, isDemo: true }));
}

function buildCompensationRules(): Rec[] {
  return [
    { id: 'demo-comp-1', kind: 'per_job_fixed', role: 'photographer', fixedAmountVnd: 1_500_000, percent: null },
    { id: 'demo-comp-2', kind: 'per_job_fixed', role: 'videographer', fixedAmountVnd: 1_800_000, percent: null },
    { id: 'demo-comp-3', kind: 'commission_percent', role: 'sales', fixedAmountVnd: null, percent: 3 },
    { id: 'demo-comp-4', kind: 'per_job_fixed', role: 'retoucher', fixedAmountVnd: 600_000, percent: null },
  ].map((row) => ({ ...row, organizationId: ORG_ID, status: 'active', isDemo: true }));
}

function buildPayrollPeriods(): Rec[] {
  const payslips = (base: number) =>
    STAFF.slice(0, 5).map((staff, index) => ({
      id: `demo-payslip-${base}-${index + 1}`,
      staffId: `demo-staff-${index + 1}`,
      staffName: staff.name,
      jobs: 4 + index,
      grossVnd: 9_000_000 + index * 1_200_000,
      deductionsVnd: 500_000,
      netVnd: 8_500_000 + index * 1_200_000,
      status: 'paid',
    }));
  return [
    {
      id: 'demo-payroll-1',
      label: `Kỳ lương ${periodOf(-1)} (demo)`,
      startsAt: monthAt(-1, 1, 0),
      endsAt: monthAt(-1, 28, 23),
      status: 'locked',
      payslips: payslips(1),
      totalNetVnd: sumBy(payslips(1), (slip) => slip.netVnd),
    },
    {
      id: 'demo-payroll-2',
      label: `Kỳ lương ${periodOf()} (demo)`,
      startsAt: monthAt(0, 1, 0),
      endsAt: monthAt(0, 28, 23),
      status: 'open',
      payslips: payslips(2),
      totalNetVnd: sumBy(payslips(2), (slip) => slip.netVnd),
    },
  ].map((row) => ({ ...row, organizationId: ORG_ID, isDemo: true }));
}

function buildGarments(): Rec[] {
  const rows = [
    ['Váy cưới đuôi cá (demo)', 'M', 'Trắng ngà', 'available', 2_900_000],
    ['Váy cưới công chúa (demo)', 'S', 'Trắng', 'rented_out', 3_500_000],
    ['Váy cưới tối giản (demo)', 'M', 'Trắng', 'available', 2_500_000],
    ['Áo dài ăn hỏi (demo)', 'M', 'Đỏ', 'reserved', 1_200_000],
    ['Áo dài cặp (demo)', 'L', 'Hồng pastel', 'cleaning', 1_500_000],
    ['Vest chú rể (demo)', 'L', 'Đen', 'available', 900_000],
    ['Váy dạ hội (demo)', 'S', 'Champagne', 'alteration', 1_800_000],
    ['Váy cưới ren cổ điển (demo)', 'M', 'Kem', 'maintenance', 3_200_000],
  ] as const;
  return rows.map((row, index) => ({
    id: `demo-garment-${index + 1}`,
    organizationId: ORG_ID,
    serial: `DEMO-VAY-${String(index + 1).padStart(2, '0')}`,
    name: row[0],
    size: row[1],
    color: row[2],
    status: row[3],
    rentalPriceVnd: row[4],
    assetDepositVnd: row[4] * 2,
    branchId: 'demo-branch-1',
    isDemo: true,
  }));
}

function buildEquipment(): Rec[] {
  const rows = [
    ['Máy ảnh full-frame A (demo)', 'camera', 'available', 40_000_000],
    ['Máy ảnh full-frame B (demo)', 'camera', 'in_use', 40_000_000],
    ['Ống kính 24-70mm (demo)', 'lens', 'available', 25_000_000],
    ['Ống kính 85mm (demo)', 'lens', 'available', 18_000_000],
    ['Đèn flash + trigger (demo)', 'lighting', 'available', 6_000_000],
    ['Gimbal chống rung (demo)', 'stabilizer', 'in_use', 12_000_000],
    ['Flycam (demo)', 'drone', 'maintenance', 20_000_000],
    ['Bộ đèn studio (demo)', 'lighting', 'available', 15_000_000],
  ] as const;
  return rows.map((row, index) => ({
    id: `demo-equipment-${index + 1}`,
    organizationId: ORG_ID,
    serial: `DEMO-TB-${String(index + 1).padStart(2, '0')}`,
    name: row[0],
    kind: row[1],
    status: row[2],
    assetDepositVnd: row[3],
    branchId: 'demo-branch-1',
    isDemo: true,
  }));
}

function buildEquipmentRentals(): Rec[] {
  return buildEquipment()
    .slice(0, 4)
    .map((unit, index) => ({
      id: `demo-equipment-rental-${index + 1}`,
      organizationId: ORG_ID,
      equipmentUnitId: unit.id,
      serial: unit.serial,
      name: unit.name,
      bookingId: `demo-booking-${index + 1}`,
      startsAt: at(index * 3, 7),
      endsAt: at(index * 3, 18),
      status: index === 1 ? 'checked_out' : 'reserved',
      isDemo: true,
    }));
}

function buildOperationsCalendar(): Rec[] {
  const bookingEvents = buildBookings()
    .slice(0, 8)
    .map((booking, index) => ({
      id: `demo-calendar-booking-${index + 1}`,
      kind: 'booking',
      title: `Chụp cưới ${booking.coupleName}`,
      startsAt: booking.startsAt,
      endsAt: booking.endsAt,
      status: booking.status,
      bookingId: booking.id,
      staffName: STAFF[(index % 6) + 1]?.name,
      isDemo: true,
    }));
  const extras = [
    { id: 'demo-calendar-fitting-1', kind: 'fitting', title: 'Thử váy Minh & Anh (demo)', startsAt: at(2, 14), endsAt: at(2, 16), status: 'confirmed', bookingId: 'demo-booking-1' },
    { id: 'demo-calendar-consult-1', kind: 'consultation', title: 'Tư vấn Đức & Thảo (demo)', startsAt: at(1, 10), endsAt: at(1, 11), status: 'scheduled', bookingId: null },
    { id: 'demo-calendar-delivery-1', kind: 'delivery', title: 'Giao album Sơn & Ngọc (demo)', startsAt: at(4, 9), endsAt: at(4, 10), status: 'scheduled', bookingId: 'demo-booking-2' },
  ].map((row) => ({ ...row, isDemo: true }));
  return [...bookingEvents, ...extras].sort((a, b) =>
    String(a.startsAt).localeCompare(String(b.startsAt)),
  );
}

function buildInternalTasks(): Rec[] {
  const rows = [
    ['Sao lưu thẻ nhớ buổi chụp Minh & Anh (demo)', 'demo-staff-2', 1, 'in_progress', 'demo-booking-1'],
    ['Gửi gallery chọn ảnh cho Sơn & Ngọc (demo)', 'demo-staff-5', 2, 'todo', 'demo-booking-2'],
    ['Xác nhận lịch ekip cuối tuần (demo)', 'demo-staff-1', 3, 'todo', null],
    ['Giặt ủi váy DEMO-VAY-05 (demo)', 'demo-staff-7', 2, 'in_progress', null],
    ['Đối soát khoản cọc Đức & Thảo (demo)', 'demo-staff-6', 1, 'todo', 'demo-booking-3'],
    ['Chốt album bản 2 cho cặp đôi mẫu (demo)', 'demo-staff-5', -1, 'done', 'demo-booking-9'],
  ] as const;
  return rows.map((row, index) => ({
    id: `demo-task-${index + 1}`,
    organizationId: ORG_ID,
    title: row[0],
    assigneeStaffId: row[1],
    assigneeName: STAFF[Number(row[1].slice(-1)) - 1]?.name,
    dueAt: at(row[2], 17),
    status: row[3],
    bookingId: row[4],
    createdAt: at(-3, 9),
    isDemo: true,
  }));
}

function buildTemplates(): Rec[] {
  return [
    { id: 'demo-template-1', name: 'Mẫu báo giá studio (demo)', kind: 'quote', version: 3, body: 'Kính gửi {{customerName}}, Studio Ánh Sáng (demo) gửi báo giá mẫu…' },
    { id: 'demo-template-2', name: 'Mẫu hợp đồng chụp cưới (demo)', kind: 'contract', version: 2, body: 'Hợp đồng mẫu (demo) giữa {{vendorName}} và {{customerName}}…' },
    { id: 'demo-template-3', name: 'Kịch bản ngày cưới (demo)', kind: 'run_sheet', version: 4, body: 'Run sheet mẫu (demo): 07:00 ekip có mặt, 09:00 lễ gia tiên…' },
    { id: 'demo-template-4', name: 'Checklist sao lưu ảnh (demo)', kind: 'checklist', version: 2, body: 'Checklist mẫu (demo): ingest thẻ nhớ, sao lưu 2 bản, checksum…' },
  ].map((row) => ({ ...row, organizationId: ORG_ID, updatedAt: at(-14, 9), isDemo: true }));
}

function buildResourceTransfers(): Rec[] {
  return [
    { id: 'demo-transfer-1', resourceName: 'Váy cưới công chúa (demo)', fromBranch: 'Chi nhánh Cầu Giấy (demo)', toBranch: 'Chi nhánh Bắc Ninh (demo)', status: 'in_transit', startsAt: at(1, 8), endsAt: at(1, 12) },
    { id: 'demo-transfer-2', resourceName: 'Bộ đèn studio (demo)', fromBranch: 'Chi nhánh Bắc Ninh (demo)', toBranch: 'Chi nhánh Cầu Giấy (demo)', status: 'completed', startsAt: at(-4, 8), endsAt: at(-4, 12) },
    { id: 'demo-transfer-3', resourceName: 'Gimbal chống rung (demo)', fromBranch: 'Chi nhánh Cầu Giấy (demo)', toBranch: 'Chi nhánh Hưng Yên (demo)', status: 'scheduled', startsAt: at(5, 8), endsAt: at(5, 12) },
  ].map((row) => ({ ...row, organizationId: ORG_ID, isDemo: true }));
}

function buildHalls(): Rec[] {
  return [
    { id: 'demo-hall-1', name: 'Phòng studio A (demo)', capacityTables: 0, capacityGuests: 20, status: 'active' },
    { id: 'demo-hall-2', name: 'Sảnh tiệc mẫu Hoa Sen (demo)', capacityTables: 40, capacityGuests: 400, status: 'active' },
  ].map((row) => ({ ...row, organizationId: ORG_ID, isDemo: true }));
}

function buildVehicles(): Rec[] {
  return [
    { id: 'demo-vehicle-1', name: 'Xe cưới sedan (demo)', plate: '30A-000.01 (demo)', seats: 4, status: 'available' },
    { id: 'demo-vehicle-2', name: 'Xe ekip 7 chỗ (demo)', plate: '30A-000.02 (demo)', seats: 7, status: 'available' },
  ].map((row) => ({ ...row, organizationId: ORG_ID, isDemo: true }));
}

function buildResources(): Rec[] {
  return [
    { id: 'demo-resource-1', name: 'Phòng studio A (demo)', kind: 'studio_room', capacity: 20, bufferBeforeMinutes: 30, bufferAfterMinutes: 30, active: true },
    { id: 'demo-resource-2', name: 'Ekip chụp chính (demo)', kind: 'staff', capacity: 3, bufferBeforeMinutes: 60, bufferAfterMinutes: 60, active: true },
    { id: 'demo-resource-3', name: 'Ekip quay phim (demo)', kind: 'staff', capacity: 2, bufferBeforeMinutes: 60, bufferAfterMinutes: 60, active: true },
    { id: 'demo-resource-4', name: 'Kho váy cưới (demo)', kind: 'dress', capacity: 8, bufferBeforeMinutes: 0, bufferAfterMinutes: 1440, active: true },
    { id: 'demo-resource-5', name: 'Xe cưới sedan (demo)', kind: 'car', capacity: 4, bufferBeforeMinutes: 30, bufferAfterMinutes: 30, active: true },
    { id: 'demo-resource-6', name: 'Sảnh tiệc mẫu Hoa Sen (demo)', kind: 'hall', capacity: 400, bufferBeforeMinutes: 120, bufferAfterMinutes: 120, active: false },
  ].map((row) => ({ ...row, organizationId: ORG_ID, isDemo: true }));
}

function buildBlackouts(): Rec[] {
  return [
    { id: 'demo-blackout-1', resourceId: 'demo-resource-1', startsAt: at(16, 0), endsAt: at(17, 23), reason: 'Bảo trì phòng studio (demo)' },
    { id: 'demo-blackout-2', resourceId: null, startsAt: at(40, 0), endsAt: at(42, 23), reason: 'Studio nghỉ lễ (demo)' },
    { id: 'demo-blackout-3', resourceId: 'demo-resource-5', startsAt: at(9, 0), endsAt: at(9, 23), reason: 'Xe đi bảo dưỡng (demo)' },
  ].map((row) => ({ ...row, organizationId: ORG_ID, isDemo: true }));
}

// --- Vendor money: receivables, reconciliation, commissions, payouts -----------

function buildReceivables(): Rec[] {
  const rows: Rec[] = [];
  for (const booking of buildBookings().slice(0, 10)) {
    if (booking.paidVnd > 0) {
      rows.push({
        id: `demo-receivable-deposit-${booking.id.slice(-2)}`,
        bookingId: booking.id,
        organizationId: ORG_ID,
        kind: 'deposit',
        label: `Đặt cọc ${booking.coupleName}`,
        amountVnd: booking.paidVnd,
        paidVnd: booking.paidVnd,
        status: 'paid',
        dueAt: at(-14, 17),
        reconciliationCode: `DEMO-COC-${booking.id.slice(-1)}`,
        vendorName: VENDOR_NAME,
        isDemo: true,
      });
    }
    if (booking.paidVnd < booking.totalVnd) {
      rows.push({
        id: `demo-receivable-remaining-${booking.id.slice(-2)}`,
        bookingId: booking.id,
        organizationId: ORG_ID,
        kind: 'remaining',
        label: `Phần còn lại ${booking.coupleName}`,
        amountVnd: booking.totalVnd - booking.paidVnd,
        paidVnd: 0,
        status: booking.status === 'deposit_pending' ? 'overdue' : 'pending',
        dueAt: booking.startsAt,
        reconciliationCode: `DEMO-CONLAI-${booking.id.slice(-1)}`,
        vendorName: VENDOR_NAME,
        isDemo: true,
      });
    }
  }
  return rows;
}

function buildBankTransactions(): Rec[] {
  const paid = buildBookings().filter((booking) => booking.paidVnd > 0);
  const matched = paid.slice(0, 5).map((booking, index) => ({
    id: `demo-bank-tx-${index + 1}`,
    organizationId: ORG_ID,
    amountVnd: booking.paidVnd,
    content: `DEMO-COC-${booking.id.slice(-1)} dat coc chup cuoi (demo)`,
    bankRef: `DEMO-TX-${1001 + index}`,
    occurredAt: at(-(12 - index * 2), 11),
    status: 'matched',
    matchedReceivableId: `demo-receivable-deposit-${booking.id.slice(-2)}`,
    isDemo: true,
  }));
  return [
    ...matched,
    {
      id: 'demo-bank-tx-6',
      organizationId: ORG_ID,
      amountVnd: 3_900_000,
      content: 'Chuyen khoan dat coc chua ghi ma (demo)',
      bankRef: 'DEMO-TX-1006',
      occurredAt: at(-1, 16),
      status: 'unmatched',
      matchedReceivableId: null,
      isDemo: true,
    },
  ];
}

function buildReconciliationCases(): Rec[] {
  return [
    {
      id: 'demo-recon-1',
      organizationId: ORG_ID,
      bankTransactionId: 'demo-bank-tx-6',
      amountVnd: 3_900_000,
      content: 'Chuyen khoan dat coc chua ghi ma (demo)',
      status: 'needs_review',
      reason: 'Nội dung chuyển khoản thiếu mã đối soát (demo)',
      suggestedReceivableId: 'demo-receivable-remaining-03',
      createdAt: at(-1, 17),
      isDemo: true,
    },
    {
      id: 'demo-recon-2',
      organizationId: ORG_ID,
      bankTransactionId: 'demo-bank-tx-5',
      amountVnd: 1_000_000,
      content: 'Chuyen thua 1.000.000 so voi khoan phai thu (demo)',
      status: 'open',
      reason: 'Số tiền lệch so với khoản phải thu (demo)',
      suggestedReceivableId: 'demo-receivable-remaining-06',
      createdAt: at(-3, 10),
      isDemo: true,
    },
  ];
}

function buildCommissions(period: string): Rec[] {
  return bookingsThisMonth().map((booking, index) => {
    const commissionVnd = Math.round(booking.totalVnd * 0.05);
    return {
      id: `demo-commission-${index + 1}`,
      bookingId: booking.id,
      organizationId: ORG_ID,
      grossVnd: booking.totalVnd,
      commissionVnd,
      clawbackVnd: 0,
      netVnd: booking.totalVnd - commissionVnd,
      status: index < 5 ? 'confirmed' : 'pending',
      period,
      createdAt: at(-(index + 1), 12),
      note: 'Hoa hồng mẫu 5% (demo) — tỷ lệ giả định, chờ chốt.',
      isDemo: true,
    };
  });
}

function buildCommissionStatement(period: string): Rec {
  const items = buildCommissions(period);
  const grossVnd = sumBy(items, (item) => Number(item.grossVnd ?? 0));
  const commissionVnd = sumBy(items, (item) => Number(item.commissionVnd ?? 0));
  return {
    period,
    grossVnd,
    commissionVnd,
    clawbackVnd: 0,
    netVnd: grossVnd - commissionVnd,
    items,
    currency: 'VND',
    note: DEMO_NOTE,
    isDemo: true,
  };
}

function buildPayouts(): Rec[] {
  return [
    { id: 'demo-payout-1', amountVnd: 38_000_000, status: 'paid', bankRef: 'DEMO-PAYOUT-01', period: periodOf(-1), note: 'Chi trả kỳ trước (demo)', createdAt: at(-18, 10) },
    { id: 'demo-payout-2', amountVnd: 24_500_000, status: 'processing', bankRef: null, period: periodOf(), note: 'Chi trả kỳ này (demo)', createdAt: at(-2, 10) },
  ].map((row) => ({ ...row, organizationId: ORG_ID, isDemo: true }));
}

function buildBookingPolicy(): Rec {
  return {
    organizationId: ORG_ID,
    depositPercent: 30,
    holdHours: 48,
    cancellationTiers: [
      { minDaysBefore: 30, refundPercent: 100 },
      { minDaysBefore: 14, refundPercent: 50 },
      { minDaysBefore: 7, refundPercent: 25 },
      { minDaysBefore: 0, refundPercent: 0 },
    ],
    commissionPercent: 5,
    fourEyesThresholdVnd: 10_000_000,
    assetDepositPercent: 50,
    bankBin: '000000',
    bankAccountNo: '0000000000',
    bankAccountName: 'STUDIO ANH SANG DEMO',
    assumedDefaults: true,
    note: 'Mặc định giả định — chờ chốt (demo).',
    isDemo: true,
  };
}

// --- Galleries (inline SVG placeholders, no external images) ---------------------

function demoPhotoUrl(index: number, label: string): string {
  const hues = [340, 24, 200, 150, 280, 45, 190, 320];
  const hue = hues[index % hues.length] ?? 340;
  const svg =
    `<svg xmlns="http://www.w3.org/2000/svg" width="800" height="600">` +
    `<defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1">` +
    `<stop offset="0" stop-color="hsl(${hue},60%,82%)"/>` +
    `<stop offset="1" stop-color="hsl(${(hue + 40) % 360},55%,62%)"/>` +
    `</linearGradient></defs>` +
    `<rect width="800" height="600" fill="url(#g)"/>` +
    `<text x="400" y="300" font-family="sans-serif" font-size="42" ` +
    `fill="rgba(255,255,255,0.9)" text-anchor="middle">${label}</text></svg>`;
  return `data:image/svg+xml;utf8,${encodeURIComponent(svg)}`;
}

function buildGallery(index: number): Rec {
  const booking = buildBookings()[index] ?? buildBookings()[0]!;
  const photos = Array.from({ length: 8 }, (_, photoIndex) => ({
    id: `demo-photo-${index + 1}-${photoIndex + 1}`,
    url: demoPhotoUrl(photoIndex + index, `Ảnh demo ${photoIndex + 1}`),
    caption: `Ảnh mẫu ${photoIndex + 1} — ${booking.coupleName}`,
    watermark: true,
  }));
  const selection = photos.slice(0, 6).map((photo) => photo.id);
  return {
    id: `demo-gallery-${index + 1}`,
    bookingId: booking.id,
    coupleName: booking.coupleName,
    title: `Gallery chọn ảnh ${booking.coupleName}`,
    photos,
    includedSelectionCount: 5,
    maxSelectionCount: 8,
    extraPhotoPriceVnd: 150_000,
    selection,
    comments: { [photos[0]!.id]: 'Giữ tông màu tự nhiên (demo)' },
    selectedCount: selection.length,
    extraCount: 1,
    extraChargeVnd: 150_000,
    expiresAt: at(30, 23),
    galleryToken: `demo-gallery-token-${index + 1}`,
    galleryPath: `/gallery/demo-gallery-token-${index + 1}`,
    status: 'published',
    createdAt: at(-(index + 2), 15),
    isDemo: true,
  };
}

function buildGalleries(): Rec[] {
  return [buildGallery(0), buildGallery(1), buildGallery(2)];
}

// --- Booking-scoped operations (van-hanh studio / venue / services) ---------------

function bookingScopedList(kind: string, bookingId: string): Rec[] {
  const booking =
    buildBookings().find((item) => item.id === bookingId) ??
    buildBookings()[0]!;
  const couple = booking.coupleName;
  const tables: Record<string, Rec[]> = {
    'crew-assignments': STAFF.slice(1, 5).map((staff, index) => ({
      id: `demo-crew-${index + 1}`,
      bookingId,
      staffId: `demo-staff-${index + 2}`,
      staffName: staff.name,
      role: staff.roles[0],
      status: index === 3 ? 'invited' : 'confirmed',
      startsAt: booking.startsAt,
      endsAt: booking.endsAt,
      isDemo: true,
    })),
    'fitting-appointments': [0, 1, 2].map((index) => ({
      id: `demo-fitting-${index + 1}`,
      bookingId,
      title: `Thử trang phục lần ${index + 1} — ${couple}`,
      startsAt: at(2 + index * 7, 14),
      endsAt: at(2 + index * 7, 16),
      status: index === 0 ? 'confirmed' : 'scheduled',
      garmentUnitId: `demo-garment-${index + 1}`,
      isDemo: true,
    })),
    'garment-handovers': buildGarments()
      .slice(0, 3)
      .map((unit, index) => ({
        id: `demo-handover-${index + 1}`,
        bookingId,
        garmentUnitId: unit.id,
        serial: unit.serial,
        name: unit.name,
        assetDepositVnd: unit.assetDepositVnd,
        startsAt: at(index, 8),
        endsAt: at(index + 2, 18),
        status: index === 0 ? 'handed_over' : 'reserved',
        isDemo: true,
      })),
    'retouch-jobs': [1, 2, 3].map((round) => ({
      id: `demo-retouch-${round}`,
      bookingId,
      round,
      status: round === 1 ? 'completed' : round === 2 ? 'in_progress' : 'queued',
      photoCount: 30,
      assigneeStaffId: 'demo-staff-5',
      dueAt: at(round * 4, 17),
      isDemo: true,
    })),
    'album-designs': [1, 2].map((version) => ({
      id: `demo-album-${version}`,
      bookingId,
      version,
      status: version === 1 ? 'superseded' : 'in_review',
      pages: 30,
      updatedAt: at(-version, 15),
      isDemo: true,
    })),
    deliveries: [
      { id: 'demo-delivery-1', kind: 'files', status: 'delivered', expiresAt: at(60, 23), retentionDays: 365 },
      { id: 'demo-delivery-2', kind: 'album', status: 'printing', expiresAt: at(90, 23), retentionDays: 365 },
      { id: 'demo-delivery-3', kind: 'highlight_video', status: 'delivered', expiresAt: at(60, 23), retentionDays: 365 },
    ].map((row) => ({ ...row, bookingId, isDemo: true })),
    'food-tastings': [0, 1].map((index) => ({
      id: `demo-tasting-${index + 1}`,
      bookingId,
      title: `Thử món lần ${index + 1} — ${couple}`,
      startsAt: at(5 + index * 10, 11),
      endsAt: at(5 + index * 10, 13),
      guests: 4,
      status: index === 0 ? 'completed' : 'scheduled',
      isDemo: true,
    })),
    'makeup-subjects': ['Cô dâu (demo)', 'Mẹ cô dâu (demo)', 'Phù dâu (demo)'].map(
      (subjectName, index) => ({
        id: `demo-makeup-subject-${index + 1}`,
        bookingId,
        subjectName,
        artistStaffId: 'demo-staff-3',
        startsAt: at(6, 5 + index),
        endsAt: at(6, 6 + index),
        allergies: index === 0 ? 'Da nhạy cảm (demo)' : '',
        status: 'scheduled',
        isDemo: true,
      }),
    ),
    'makeup-trials': [0, 1].map((index) => ({
      id: `demo-makeup-trial-${index + 1}`,
      bookingId,
      subjectName: index === 0 ? 'Cô dâu (demo)' : 'Mẹ cô dâu (demo)',
      startsAt: at(3 + index * 4, 9),
      endsAt: at(3 + index * 4, 11),
      status: index === 0 ? 'completed' : 'scheduled',
      isDemo: true,
    })),
    'tray-deliveries': [
      { id: 'demo-tray-delivery-1', direction: 'deliver', shellCount: 7, status: 'scheduled', startsAt: at(6, 7) },
      { id: 'demo-tray-delivery-2', direction: 'return_shells', shellCount: 7, status: 'pending', startsAt: at(8, 9) },
    ].map((row) => ({ ...row, bookingId, isDemo: true })),
    disputes: buildDisputes().filter((row) => row.bookingId === bookingId),
    'onsite-extras': [
      { id: 'demo-extra-1', name: 'Chụp thêm 1 giờ (demo)', quantity: 1, unitPriceVnd: 1_500_000, status: 'confirmed', confirmedAt: at(-1, 12) },
      { id: 'demo-extra-2', name: 'In thêm album phụ huynh (demo)', quantity: 2, unitPriceVnd: 900_000, status: 'pending', confirmedAt: null },
    ].map((row) => ({ ...row, bookingId, isDemo: true })),
  };
  return tables[kind] ?? [];
}

function bookingScopedSingle(kind: string, bookingId: string): Rec {
  const booking =
    buildBookings().find((item) => item.id === bookingId) ??
    buildBookings()[0]!;
  const singles: Record<string, Rec> = {
    'photo-session': {
      id: 'demo-photo-session-1',
      bookingId,
      status: 'proofing',
      shotList: ['Lễ gia tiên (demo)', 'Tiệc cưới (demo)', 'Chụp cùng gia đình (demo)'],
      ingestChecklist: [
        { label: 'Ingest thẻ nhớ', done: true },
        { label: 'Sao lưu 2 bản', done: true },
        { label: 'Checksum', done: true },
      ],
      backupComplete: true,
      photoCount: 1_240,
      isDemo: true,
    },
    'banquet-detail': {
      id: 'demo-banquet-1',
      bookingId,
      tablesMinimum: 28,
      tablesExpected: 32,
      tablesGuaranteed: 30,
      tablesReserve: 2,
      guestsExpected: 320,
      menu: [
        { name: 'Khai vị mẫu (demo)' },
        { name: 'Món chính mẫu (demo)' },
        { name: 'Tráng miệng mẫu (demo)' },
      ],
      status: 'confirmed',
      isDemo: true,
    },
    beo: {
      id: 'demo-beo-1',
      bookingId,
      status: 'final',
      title: `BEO tiệc cưới ${booking.coupleName}`,
      timeline: [
        { time: '10:30', item: 'Đón khách (demo)' },
        { time: '11:00', item: 'Lễ thành hôn (demo)' },
        { time: '11:30', item: 'Khai tiệc (demo)' },
      ],
      tablesExpected: 32,
      note: DEMO_NOTE,
      isDemo: true,
    },
    'transport-detail': {
      id: 'demo-transport-1',
      bookingId,
      plate: '30A-000.01 (demo)',
      route: ['Nhà trai (demo)', 'Nhà gái (demo)', 'Nhà hàng mẫu (demo)'],
      includedKm: 50,
      actualKm: 62,
      extraKmRateVnd: 15_000,
      includedHours: 4,
      actualHours: 5,
      extraHourRateVnd: 300_000,
      overtimeVnd: 480_000,
      status: 'confirmed',
      isDemo: true,
    },
    'tray-set': {
      id: 'demo-tray-set-1',
      bookingId,
      region: 'bac',
      shellCount: 7,
      items: [
        { name: 'Trầu cau (demo)' },
        { name: 'Rượu thuốc lá (demo)' },
        { name: 'Bánh phu thê (demo)' },
        { name: 'Hoa quả (demo)' },
        { name: 'Heo quay (demo)' },
      ],
      carrierTeam: ['Bê tráp 1 (demo)', 'Bê tráp 2 (demo)', 'Bê tráp 3 (demo)'],
      status: 'confirmed',
      isDemo: true,
    },
  };
  return singles[kind] ?? { id: `demo-${kind}-1`, bookingId, isDemo: true };
}

// --- Organisation reports ---------------------------------------------------------

function buildOrgReport(kind: string): Rec {
  const bookings = buildBookings();
  const month = bookingsThisMonth();
  const crm = buildCrmLeads();
  const garments = buildGarments();
  const equipment = buildEquipment();
  const receivables = buildReceivables();
  const outstanding = receivables.filter((row) => row.status !== 'paid');
  const base: Rec = {
    kind,
    organizationId: ORG_ID,
    vendorName: VENDOR_NAME,
    period: periodOf(),
    generatedAt: at(0, new Date().getHours()),
    currency: 'VND',
    note: DEMO_NOTE,
    isDemo: true,
  };
  const reports: Record<string, Rec> = {
    revenue: {
      ...base,
      revenueThisMonthVnd: revenueThisMonthVnd(),
      collectedThisMonthVnd: collectedThisMonthVnd(),
      bookingsThisMonth: month.length,
      averageBookingValueVnd: Math.round(
        revenueThisMonthVnd() / Math.max(month.length, 1),
      ),
      revenueLastMonthVnd: sumBy(
        bookings.filter((booking) => !isCurrentMonth(booking.startsAt)),
        (booking) => booking.totalVnd,
      ),
      byStatus: countBy(bookings, (booking) => booking.status),
      monthly: [-2, -1, 0].map((offset) => ({
        period: periodOf(offset),
        revenueVnd: offset === 0 ? revenueThisMonthVnd() : 86_500_000 + offset * 9_000_000,
        bookings: offset === 0 ? month.length : 7 + offset,
      })),
    },
    receivables: {
      ...base,
      outstandingVnd: sumBy(outstanding, (row) => Number(row.amountVnd ?? 0)),
      overdueVnd: sumBy(
        outstanding.filter((row) => row.status === 'overdue'),
        (row) => Number(row.amountVnd ?? 0),
      ),
      collectedVnd: sumBy(
        receivables.filter((row) => row.status === 'paid'),
        (row) => Number(row.paidVnd ?? 0),
      ),
      openCount: outstanding.length,
      items: outstanding,
    },
    resources: {
      ...base,
      resourceCount: buildResources().length,
      activeCount: buildResources().filter((row) => row.active).length,
      bookingsThisMonth: month.length,
      utilizationPercent: 68,
      blackoutCount: buildBlackouts().length,
      byKind: countBy(buildResources(), (row) => String(row.kind)),
    },
    sales: {
      ...base,
      leadsThisMonth: buildLeads().length,
      quotesSent: buildQuotes().length,
      bookingsThisMonth: month.length,
      conversionRate: 0.42,
      pipeline: countBy(crm, (row) => String(row.status)),
      pipelineValueVnd: sumBy(crm, (row) => Number(row.budgetMaxVnd ?? 0)),
      bySource: countBy(crm, (row) => String(row.source)),
    },
    staff: {
      ...base,
      staffCount: buildStaff().length,
      shiftsThisMonth: buildShifts().length,
      payrollNetVnd: Number(buildPayrollPeriods()[1]?.totalNetVnd ?? 0),
      leaveRequests: buildLeaveRequests().length,
      byRole: { photographer: 2, videographer: 1, retoucher: 2, sales: 1, manager: 1 },
    },
    inventory: {
      ...base,
      garmentCount: garments.length,
      equipmentCount: equipment.length,
      garmentsByStatus: countBy(garments, (row) => String(row.status)),
      equipmentByStatus: countBy(equipment, (row) => String(row.status)),
      assetValueVnd:
        sumBy(garments, (row) => Number(row.assetDepositVnd ?? 0)) +
        sumBy(equipment, (row) => Number(row.assetDepositVnd ?? 0)),
    },
  };
  return (
    reports[kind] ?? {
      ...base,
      bookingsThisMonth: month.length,
      revenueThisMonthVnd: revenueThisMonthVnd(),
      leadsThisMonth: buildLeads().length,
    }
  );
}

// --- Growth: subscription, sponsored, API keys, webhooks, storefront --------------

function buildPlans(): Rec[] {
  return [
    { code: 'free', name: 'Miễn phí (demo)', priceVnd: 0, limits: { branches: 1, staff: 2, listings: 1, leadsPerMonth: 10 }, features: ['Hồ sơ nhà cung cấp công khai', 'Nhận yêu cầu báo giá cơ bản'] },
    { code: 'starter', name: 'Khởi đầu (demo)', priceVnd: 199_000, limits: { branches: 1, staff: 5, listings: 5, leadsPerMonth: 50 }, features: ['Mọi tính năng Miễn phí', 'Mã ưu đãi & giờ trống', 'Báo cáo lead'] },
    { code: 'pro', name: 'Chuyên nghiệp — gói tăng trưởng (demo)', priceVnd: 499_000, limits: { branches: 3, staff: 15, listings: 20, leadsPerMonth: 200 }, features: ['Mọi tính năng Khởi đầu', 'Vị trí quảng cáo tài trợ', 'API & webhook tích hợp'] },
    { code: 'business', name: 'Doanh nghiệp (demo)', priceVnd: 999_000, limits: { branches: 10, staff: 50, listings: 100, leadsPerMonth: 1000 }, features: ['Mọi tính năng Chuyên nghiệp', 'Nhiều chi nhánh & phân quyền', 'Hỗ trợ ưu tiên'] },
  ].map((plan) => ({
    ...plan,
    priceAssumed: true,
    billingPeriod: 'month',
    isDemo: true,
  }));
}

function buildSubscription(planCode = 'pro'): Rec {
  const plan =
    buildPlans().find((item) => item.code === planCode) ?? buildPlans()[2]!;
  return {
    id: 'demo-subscription-1',
    organizationId: ORG_ID,
    plan,
    planCode: plan.code,
    status: 'active',
    trialEndsAt: null,
    currentPeriodStart: monthAt(0, 1, 0),
    currentPeriodEnd: monthAt(1, 1, 0),
    usage: {
      branches: 1,
      staff: buildStaff().length,
      listings: buildPackages().length,
      leadsThisMonth: buildLeads().length,
    },
    limits: plan.limits,
    note: 'Giá gói giả định — chưa chốt (demo).',
    isDemo: true,
  };
}

function buildSponsoredPlacements(): Rec[] {
  return [
    { id: 'demo-sponsored-1', placement: 'search_top', title: 'Studio Ánh Sáng — chụp phóng sự (quảng cáo demo)', startsAt: at(-5, 0), endsAt: at(25, 23), budgetVnd: 3_000_000, status: 'active', impressions: 4_820, clicks: 214 },
    { id: 'demo-sponsored-2', placement: 'category', title: 'Ưu đãi lịch trống tháng này (quảng cáo demo)', startsAt: at(7, 0), endsAt: at(37, 23), budgetVnd: 1_500_000, status: 'scheduled', impressions: 0, clicks: 0 },
  ].map((row) => ({ ...row, organizationId: ORG_ID, isDemo: true }));
}

function buildApiKeys(): Rec[] {
  return [
    { id: 'demo-api-key-1', name: 'Đồng bộ lịch CRM (demo)', label: 'Đồng bộ lịch CRM (demo)', prefix: 'wh_demo_a1', scopes: ['bookings:read', 'leads:read'], lastUsedAt: at(0, 8), createdAt: at(-60, 9) },
    { id: 'demo-api-key-2', name: 'Báo cáo doanh thu (demo)', label: 'Báo cáo doanh thu (demo)', prefix: 'wh_demo_b2', scopes: ['reports:read'], lastUsedAt: at(-2, 9), createdAt: at(-30, 9) },
  ].map((row) => ({ ...row, organizationId: ORG_ID, isDemo: true }));
}

function buildWebhookEndpoints(): Rec[] {
  return [
    { id: 'demo-webhook-1', url: 'https://example.com/webhooks/wedding-hub-demo', events: ['booking.confirmed', 'lead.created'], status: 'active', createdAt: at(-45, 9) },
    { id: 'demo-webhook-2', url: 'https://example.com/webhooks/ke-toan-demo', events: ['payment.received'], status: 'active', createdAt: at(-20, 9) },
  ].map((row) => ({ ...row, organizationId: ORG_ID, isDemo: true }));
}

function buildWebhookDeliveries(): Rec[] {
  return [
    { id: 'demo-webhook-delivery-1', endpointId: 'demo-webhook-1', eventType: 'lead.created', status: 'delivered', statusCode: 200, attemptedAt: at(0, 9) },
    { id: 'demo-webhook-delivery-2', endpointId: 'demo-webhook-1', eventType: 'booking.confirmed', status: 'delivered', statusCode: 200, attemptedAt: at(-1, 14) },
    { id: 'demo-webhook-delivery-3', endpointId: 'demo-webhook-2', eventType: 'payment.received', status: 'delivered', statusCode: 204, attemptedAt: at(-2, 11) },
    { id: 'demo-webhook-delivery-4', endpointId: 'demo-webhook-1', eventType: 'lead.created', status: 'failed', statusCode: 500, attemptedAt: at(-3, 10) },
  ].map((row) => ({ ...row, createdAt: row.attemptedAt, isDemo: true }));
}

function buildStorefront(): Rec {
  return {
    organizationId: ORG_ID,
    customDomain: 'studio-anh-sang-demo.example.com',
    brandColor: '#9f1239',
    logoUrl: '',
    verificationToken: 'demo-verification-token',
    dnsStatus: 'pending',
    tlsStatus: 'not_provisioned',
    note: 'Tên miền mẫu (demo) — chưa cấp phát DNS/TLS thật.',
    isDemo: true,
  };
}

// --- Platform admin -----------------------------------------------------------------

function buildDisputes(): Rec[] {
  return [
    {
      id: 'demo-dispute-1',
      bookingId: 'demo-booking-3',
      organizationId: ORG_ID,
      vendorName: VENDOR_NAME,
      coupleName: 'Đức & Thảo (demo)',
      title: 'Tranh chấp lịch chụp do mưa bão (demo)',
      description:
        'Cặp đôi mẫu đề nghị đổi lịch chụp ngoài trời vì mưa bão; studio ' +
        'mẫu đề xuất ngày thay thế. Dữ liệu demo.',
      evidenceUrls: [],
      status: 'open',
      resolution: null,
      refundVnd: null,
      createdAt: at(-2, 13),
      isDemo: true,
    },
    {
      id: 'demo-dispute-2',
      bookingId: 'demo-booking-9',
      organizationId: 'demo-org-venue',
      vendorName: 'Nhà hàng Tiệc Cưới Hoa Sen (demo)',
      coupleName: 'Hùng & Mai (demo)',
      title: 'Chênh lệch số bàn thực tế (demo)',
      description:
        'Số bàn thực tế ít hơn số bàn bảo đảm trong hợp đồng mẫu; hai bên ' +
        'đang đối chiếu biên bản. Dữ liệu demo.',
      evidenceUrls: [],
      status: 'in_progress',
      resolution: null,
      refundVnd: 3_500_000,
      createdAt: at(-5, 10),
      isDemo: true,
    },
  ];
}

function buildRefunds(): Rec[] {
  return [
    {
      id: 'demo-refund-1',
      bookingId: 'demo-booking-3',
      organizationId: ORG_ID,
      vendorName: VENDOR_NAME,
      amountVnd: 3_870_000,
      refundVnd: 3_870_000,
      status: 'pending',
      reason: 'Hoàn một phần cọc do đổi lịch (demo)',
      bankRef: null,
      createdAt: at(-1, 15),
      isDemo: true,
    },
    {
      id: 'demo-refund-2',
      bookingId: 'demo-booking-9',
      organizationId: 'demo-org-venue',
      vendorName: 'Nhà hàng Tiệc Cưới Hoa Sen (demo)',
      amountVnd: 7_000_000,
      refundVnd: 7_000_000,
      status: 'approved',
      reason: 'Hoàn tiền bàn dự phòng không dùng (demo)',
      bankRef: null,
      createdAt: at(-4, 11),
      isDemo: true,
    },
  ];
}

function buildFraudSignals(): Rec[] {
  return [
    {
      id: 'demo-fraud-1',
      kind: 'coupon_abuse',
      type: 'coupon_abuse',
      severity: 'medium',
      status: 'open',
      title: 'Mã ưu đãi dùng bất thường (demo)',
      description: 'Mã DEMO10 được nhập nhiều lần từ cùng một thiết bị mẫu.',
      subjectType: 'coupon',
      subjectId: 'demo-coupon-1',
      createdAt: at(-1, 8),
      isDemo: true,
    },
    {
      id: 'demo-fraud-2',
      kind: 'review_spam',
      type: 'review_spam',
      severity: 'low',
      status: 'open',
      title: 'Đánh giá trùng nội dung (demo)',
      description: 'Ba đánh giá mẫu có nội dung gần giống nhau trong một giờ.',
      subjectType: 'vendor',
      subjectId: 'demo-vendor-studio',
      createdAt: at(-2, 19),
      isDemo: true,
    },
    {
      id: 'demo-fraud-3',
      kind: 'lead_scraping',
      type: 'lead_scraping',
      severity: 'high',
      status: 'open',
      title: 'Lead tăng đột biến bất thường (demo)',
      description: 'Số yêu cầu báo giá mẫu tăng gấp nhiều lần so với trung bình.',
      subjectType: 'organization',
      subjectId: ORG_ID,
      createdAt: at(0, 7),
      isDemo: true,
    },
  ];
}

function buildFeatureFlags(): Rec[] {
  const flags: Array<[string, boolean, string]> = [
    ['marketplace_rfq', true, 'Yêu cầu báo giá trên marketplace (demo)'],
    ['vendor_crm', true, 'CRM khách cho nhà cung cấp (demo)'],
    ['sponsored_placements', true, 'Vị trí quảng cáo tài trợ (demo)'],
    ['partner_referrals', true, 'Mã giới thiệu đối tác (demo)'],
    ['loyalty_points', true, 'Điểm thưởng cặp đôi (demo)'],
    ['concierge', true, 'Hỗ trợ concierge (demo)'],
    ['photo_gallery_proofing', true, 'Gallery chọn ảnh (demo)'],
    ['webhook_integrations', true, 'Webhook tích hợp (demo)'],
    ['custom_storefront', false, 'Tên miền riêng cho gian hàng (demo)'],
    ['ai_assistant', false, 'Trợ lý AI lập kế hoạch (demo)'],
  ];
  return flags.map(([key, enabled, description]) => ({
    key,
    enabled,
    description,
    isDemo: true,
  }));
}

function buildExecutiveReport(): Rec {
  return {
    period: periodOf(),
    generatedAt: at(0, new Date().getHours()),
    totalUsers: 1_284,
    couples: 862,
    organizations: 146,
    vendors: 132,
    bookings: 438,
    bookingsThisMonth: 64,
    leads: 1_965,
    leadsThisMonth: 212,
    revenueVnd: 96_400_000,
    subscriptionRevenueVnd: 41_900_000,
    gmvVnd: 6_840_000_000,
    averageBookingValueVnd: 15_616_438,
    activeSubscriptions: 87,
    disputes: buildDisputes().length,
    openDisputes: buildDisputes().length,
    refundsPending: buildRefunds().filter((row) => row.status === 'pending').length,
    fraudSignalsOpen: buildFraudSignals().length,
    conversionRate: 0.22,
    byCategory: { studio: 118, venue: 96, makeup: 74, 'bridal-dress': 63, 'decor-planner': 52, 'trap-le-vat': 35 },
    byProvince: { 'ha-noi': 196, 'ho-chi-minh': 154, 'da-nang': 48, 'bac-ninh': 40 },
    byStatus: { confirmed: 188, completed: 164, deposit_pending: 41, inquiry: 33, cancelled: 12 },
    currency: 'VND',
    note: DEMO_NOTE,
    isDemo: true,
  };
}

function buildMarketAnalytics(): Rec {
  return {
    period: periodOf(),
    generatedAt: at(0, new Date().getHours()),
    totalUsers: 1_284,
    couples: 862,
    vendors: 132,
    bookings: 438,
    leads: 1_965,
    gmvVnd: 6_840_000_000,
    averageBookingValueVnd: 15_616_438,
    conversionRate: 0.22,
    demandByCategory: { studio: 324, venue: 268, makeup: 201, 'bridal-dress': 176, 'decor-planner': 143, 'trap-le-vat': 98 },
    supplyByCategory: { studio: 34, venue: 28, makeup: 26, 'bridal-dress': 19, 'decor-planner': 15, 'trap-le-vat': 10 },
    byProvince: { 'ha-noi': 196, 'ho-chi-minh': 154, 'da-nang': 48, 'bac-ninh': 40 },
    peakWeddingMonths: { 'thang-10': 72, 'thang-11': 81, 'thang-12': 68, 'thang-3': 59 },
    currency: 'VND',
    note: 'Số liệu tổng hợp ẩn danh mẫu (demo).',
    isDemo: true,
  };
}

// --- Partner referrals ----------------------------------------------------------------

function buildReferralCodes(): Rec[] {
  return [
    { id: 'demo-referral-code-1', code: 'DEMO-PARTNER-01', label: 'Facebook cá nhân (demo)', clicks: 148, conversions: 12, createdAt: at(-80, 9) },
    { id: 'demo-referral-code-2', code: 'DEMO-PARTNER-02', label: 'Hội nhóm cưới (demo)', clicks: 96, conversions: 7, createdAt: at(-45, 9) },
    { id: 'demo-referral-code-3', code: 'DEMO-STUDIO-03', label: 'Khách cũ giới thiệu (demo)', clicks: 41, conversions: 4, createdAt: at(-15, 9) },
  ].map((row) => ({ ...row, isDemo: true }));
}

function buildPartnerCommissions(): Rec[] {
  const rows = [
    [1_250_000, 'paid', 'DEMO-PARTNER-01', -40],
    [980_000, 'paid', 'DEMO-PARTNER-02', -28],
    [1_470_000, 'paid', 'DEMO-PARTNER-01', -16],
    [760_000, 'pending', 'DEMO-STUDIO-03', -6],
    [1_120_000, 'pending', 'DEMO-PARTNER-02', -2],
  ] as const;
  return rows.map((row, index) => ({
    id: `demo-partner-commission-${index + 1}`,
    amountVnd: row[0],
    commissionVnd: row[0],
    status: row[1],
    description: `Hoa hồng giới thiệu mẫu ${index + 1} (demo)`,
    referralCode: row[2],
    createdAt: at(row[3], 12),
    isDemo: true,
  }));
}

function buildPartnerStatement(): Rec {
  const commissions = buildPartnerCommissions();
  const total = sumBy(commissions, (row) => Number(row.amountVnd ?? 0));
  const paid = sumBy(
    commissions.filter((row) => row.status === 'paid'),
    (row) => Number(row.amountVnd ?? 0),
  );
  return {
    period: periodOf(),
    totalCommissionVnd: total,
    pendingVnd: total - paid,
    paidVnd: paid,
    availableVnd: total - paid,
    referrals: sumBy(buildReferralCodes(), (row) => Number(row.clicks ?? 0)),
    conversions: sumBy(buildReferralCodes(), (row) => Number(row.conversions ?? 0)),
    currency: 'VND',
    note: 'Tỷ lệ hoa hồng giả định — chờ chốt (demo).',
    isDemo: true,
  };
}

// --- Loyalty, concierge, offers, campaigns ----------------------------------------------

function buildLoyalty(): Rec {
  return {
    points: 2_450,
    tier: 'Vàng',
    expiring: { points: 300, expiresAt: dateOnly(45) },
    lifetimePoints: 6_800,
    history: [
      { id: 'demo-loyalty-1', points: 1_490, reason: 'Đặt lịch Studio Ánh Sáng (demo)', createdAt: at(-20, 10) },
      { id: 'demo-loyalty-2', points: 960, reason: 'Hoàn thành checklist cưới (demo)', createdAt: at(-8, 10) },
    ],
    note: DEMO_NOTE,
    isDemo: true,
  };
}

function buildConciergeRequests(): Rec[] {
  return [
    { id: 'demo-concierge-1', projectId: 'demo-project-1', topic: 'Tìm sảnh tiệc 30 bàn tại Cầu Giấy (demo)', detail: 'Ưu tiên sảnh có bãi đỗ xe, ngân sách mẫu.', status: 'in_progress', createdAt: at(-3, 9) },
    { id: 'demo-concierge-2', projectId: 'demo-project-1', topic: 'Tư vấn lịch trình ăn hỏi miền Bắc (demo)', detail: 'Cần checklist tráp 7 lễ mẫu.', status: 'done', createdAt: at(-12, 9) },
    { id: 'demo-concierge-3', projectId: 'demo-project-1', topic: 'Gợi ý tuần trăng mật trong nước (demo)', detail: '3 ngày 2 đêm, khởi hành sau tiệc cưới.', status: 'pending', createdAt: at(-1, 9) },
  ].map((row) => ({ ...row, isDemo: true }));
}

function buildPartnerOffers(): Rec[] {
  return [
    { id: 'demo-offer-1', kind: 'honeymoon', title: 'Giảm 15% gói trăng mật Đà Lạt (demo)', partnerName: 'Đối tác du lịch mẫu (demo)', description: 'Ưu đãi mẫu cho cặp đôi đặt qua Wedding Hub.', discountText: 'Giảm 15% (demo)', validUntil: dateOnly(90) },
    { id: 'demo-offer-2', kind: 'honeymoon', title: 'Tặng bữa tối lãng mạn Phú Quốc (demo)', partnerName: 'Resort mẫu (demo)', description: 'Ưu đãi mẫu khi đặt phòng trăng mật.', discountText: 'Tặng bữa tối (demo)', validUntil: dateOnly(75) },
    { id: 'demo-offer-3', kind: 'insurance', title: 'Bảo hiểm tiệc cưới mẫu (demo)', partnerName: 'Đối tác bảo hiểm mẫu (demo)', description: 'Gói mẫu bảo vệ chi phí hoãn tiệc do sự cố.', discountText: 'Từ 499.000 ₫ (demo)', validUntil: dateOnly(120) },
    { id: 'demo-offer-4', kind: 'lodging', title: 'Phòng cho gia đình hai họ (demo)', partnerName: 'Khách sạn mẫu (demo)', description: 'Giá mẫu khi đặt từ 5 phòng.', discountText: 'Giảm 20% (demo)', validUntil: dateOnly(60) },
    { id: 'demo-offer-5', kind: 'lodging', title: 'Homestay đón dâu mẫu (demo)', partnerName: 'Homestay mẫu (demo)', description: 'Không gian mẫu cho lễ gia tiên.', discountText: 'Giảm 10% (demo)', validUntil: dateOnly(45) },
    { id: 'demo-offer-6', kind: 'gift', title: 'Quà tặng cặp đôi mới cưới (demo)', partnerName: 'Thương hiệu quà tặng mẫu (demo)', description: 'Bộ quà mẫu cho khách mời.', discountText: 'Mua 2 tặng 1 (demo)', validUntil: dateOnly(30) },
  ].map((row) => ({ ...row, status: 'active', isDemo: true }));
}

function buildPlatformCampaigns(): Rec[] {
  return [
    { id: 'demo-campaign-1', title: 'Mùa cưới vàng — ưu đãi đặt sớm (demo)', name: 'Mùa cưới vàng (demo)', description: 'Chiến dịch mẫu: mã giảm giá cho đặt lịch sớm.', startsAt: at(-10, 0), endsAt: at(50, 23), status: 'active' },
    { id: 'demo-campaign-2', title: 'Tuần lễ studio ảnh cưới (demo)', name: 'Tuần lễ studio (demo)', description: 'Chiến dịch mẫu dành cho danh mục studio.', startsAt: at(7, 0), endsAt: at(21, 23), status: 'scheduled' },
    { id: 'demo-campaign-3', title: 'Giới thiệu bạn bè nhận điểm (demo)', name: 'Giới thiệu bạn bè (demo)', description: 'Chiến dịch mẫu tặng điểm thưởng.', startsAt: at(-40, 0), endsAt: at(-5, 23), status: 'ended' },
  ].map((row) => ({ ...row, isDemo: true }));
}

// --- Messages and notifications -----------------------------------------------------------

function buildMessageThreads(): Rec[] {
  return [
    { id: 'demo-thread-1', leadId: 'demo-lead-1', vendorName: VENDOR_NAME, coupleName: 'Minh & Anh (demo)', lastMessageAt: at(0, 8), lastMessagePreview: 'Studio gửi lịch trình mẫu nhé (demo).', unreadCount: 1 },
    { id: 'demo-thread-2', leadId: 'demo-lead-4', vendorName: VENDOR_NAME, coupleName: 'Đức & Thảo (demo)', lastMessageAt: at(-1, 16), lastMessagePreview: 'Báo giá đã gồm album chưa ạ? (demo)', unreadCount: 2 },
    { id: 'demo-thread-3', leadId: 'demo-lead-5', vendorName: VENDOR_NAME, coupleName: 'Nam & Phương (demo)', lastMessageAt: at(-3, 11), lastMessagePreview: 'Cảm ơn studio, mình xem thêm lịch (demo).', unreadCount: 0 },
  ].map((row) => ({ ...row, isDemo: true }));
}

function buildThreadMessages(threadId: string): Rec[] {
  const thread =
    buildMessageThreads().find((row) => row.id === threadId) ??
    buildMessageThreads()[0]!;
  const couple = String(thread.coupleName);
  return [
    { id: `${threadId}-msg-1`, body: 'Chào studio, mình muốn hỏi gói phóng sự ngày cưới ạ. (demo)', senderName: couple, mine: false, isMine: false, createdAt: at(-2, 9) },
    { id: `${threadId}-msg-2`, body: 'Chào bạn, Studio Ánh Sáng (demo) gửi bạn gói mẫu và lịch trống nhé.', senderName: VENDOR_NAME, mine: true, isMine: true, createdAt: at(-2, 10) },
    { id: `${threadId}-msg-3`, body: 'Báo giá đã gồm album và file gốc chưa ạ? (demo)', senderName: couple, mine: false, isMine: false, createdAt: at(-1, 15) },
    { id: `${threadId}-msg-4`, body: 'Đã gồm album 30 trang và file chỉnh màu (demo). Studio gửi lịch trình mẫu nhé.', senderName: VENDOR_NAME, mine: true, isMine: true, createdAt: at(0, 8) },
  ].map((row) => ({ ...row, isDemo: true }));
}

function buildNotifications(): Rec[] {
  const rows = [
    ['Yêu cầu báo giá mới (demo)', 'Minh & Anh (demo) vừa gửi yêu cầu báo giá cho Studio Ánh Sáng (demo).', 'lead.created', 'sent', 0],
    ['Đặt lịch sắp tới (demo)', 'Buổi chụp của Minh & Anh (demo) diễn ra trong tháng này.', 'booking.reminder', 'sent', -1],
    ['Báo giá đã được xem (demo)', 'Nam & Phương (demo) đã xem báo giá mẫu của studio.', 'quote.viewed', 'read', -2],
    ['Gallery đã sẵn sàng (demo)', 'Gallery chọn ảnh mẫu đã được phát hành cho cặp đôi.', 'gallery.published', 'read', -3],
    ['Sao kê hoa hồng mới (demo)', 'Sao kê đối tác kỳ này (demo) đã sẵn sàng để xem.', 'partner.statement', 'read', -5],
  ] as const;
  return rows.map((row, index) => ({
    id: `demo-notification-${index + 1}`,
    userId: 'demo-user-minh',
    organizationId: ORG_ID,
    channel: 'in_app',
    eventType: row[2],
    title: row[0],
    body: row[1],
    status: row[3],
    createdAt: at(row[4], 9),
    sentAt: at(row[4], 9),
    isDemo: true,
  }));
}

// --- Routing ------------------------------------------------------------------------

const ORG_COLLECTIONS: Record<string, () => Rec[]> = {
  'service-packages': buildPackages,
  coupons: buildCoupons,
  leads: buildLeads,
  quotes: buildQuotes,
  bookings: buildBookings,
  'crm-leads': buildCrmLeads,
  'operations-calendar': buildOperationsCalendar,
  'staff-profiles': buildStaff,
  shifts: buildShifts,
  'leave-requests': buildLeaveRequests,
  'compensation-rules': buildCompensationRules,
  'payroll-periods': buildPayrollPeriods,
  'garment-units': buildGarments,
  'equipment-units': buildEquipment,
  'equipment-rentals': buildEquipmentRentals,
  halls: buildHalls,
  vehicles: buildVehicles,
  'internal-tasks': buildInternalTasks,
  templates: buildTemplates,
  'resource-transfers': buildResourceTransfers,
  resources: buildResources,
  'blackout-periods': buildBlackouts,
  receivables: buildReceivables,
  'bank-transactions': buildBankTransactions,
  'reconciliation-cases': buildReconciliationCases,
  commissions: () => buildCommissions(periodOf()),
  payouts: buildPayouts,
  'sponsored-placements': buildSponsoredPlacements,
  'api-keys': buildApiKeys,
  'webhook-endpoints': buildWebhookEndpoints,
  'webhook-deliveries': buildWebhookDeliveries,
  'photo-galleries': buildGalleries,
  galleries: buildGalleries,
};

function orgDashboard(): Rec {
  return {
    organizationId: ORG_ID,
    vendorName: VENDOR_NAME,
    ...buildLeadReport(),
    crmPipeline: countBy(buildCrmLeads(), (row) => String(row.status)),
    staffCount: buildStaff().length,
    upcomingBookings: buildBookings()
      .filter((booking) => booking.status === 'confirmed')
      .slice(0, 5),
    openTasks: buildInternalTasks().filter((row) => row.status !== 'done')
      .length,
    subscription: buildSubscription(),
    isDemo: true,
  };
}

function orgRoute(
  method: string,
  rest: string[],
  body: unknown,
  query: Record<string, unknown>,
): unknown {
  const [head, second, third] = rest;
  if (!head) {
    if (method !== 'GET') return undefined;
    return {
      id: ORG_ID,
      name: VENDOR_NAME,
      slug: 'studio-anh-cuoi-demo',
      kind: 'studio',
      status: 'active',
      createdBy: 'demo-user-minh',
      createdAt: at(-180, 9),
      isDemo: true,
    };
  }

  // Singletons and reports.
  if (rest.length === 1) {
    const singletons: Record<string, () => Rec> = {
      'vendor-profile': buildProfile,
      'lead-reports': buildLeadReport,
      subscription: () => buildSubscription(),
      storefront: buildStorefront,
      'booking-policy': buildBookingPolicy,
      dashboard: orgDashboard,
      overview: orgDashboard,
      'commission-statement': () =>
        buildCommissionStatement(
          typeof query.period === 'string' ? query.period : periodOf(),
        ),
      availability: () => ({
        available: true,
        conflicts: [],
        organizationId: ORG_ID,
        resourceId: query.resourceId ?? null,
        from: query.from ?? null,
        to: query.to ?? null,
        note: 'Lịch trống mẫu (demo).',
        isDemo: true,
      }),
    };
    const singleton = singletons[head];
    if (singleton) {
      if (method === 'GET') return singleton();
      if (head === 'subscription' && method === 'POST') {
        const planCode = asRecord(body).planCode;
        return buildSubscription(
          typeof planCode === 'string' ? planCode : 'pro',
        );
      }
      if (method === 'PUT' || method === 'PATCH' || method === 'POST') {
        return { ...singleton(), ...asRecord(body), isDemo: true };
      }
      return undefined;
    }
  }

  if (head === 'reports' && second && rest.length === 2) {
    return method === 'GET' ? buildOrgReport(second) : undefined;
  }

  // Vendor profile publish.
  if (head === 'vendor-profile' && second === 'publish' && method === 'POST') {
    return { ...buildProfile(), ...asRecord(body), published: true, status: 'published', publishedAt: at(0, 9), isDemo: true };
  }

  // Lead detail + quote creation.
  if (head === 'leads' && second && rest.length === 2 && method === 'GET') {
    return buildLeads().find((lead) => lead.id === second);
  }
  if (head === 'leads' && second && third === 'quotes') {
    if (method === 'GET') {
      return list(buildQuotes().filter((quote) => quote.leadId === second));
    }
    if (method === 'POST') {
      const data = asRecord(body);
      const lineItems = Array.isArray(data.lineItems) ? data.lineItems : [];
      const subtotalVnd = sumBy(lineItems, (item) =>
        Number(asRecord(item).amountVnd ?? 0),
      );
      return echo(createdId('quote'), body, {
        leadId: second,
        organizationId: ORG_ID,
        vendorName: VENDOR_NAME,
        version: 1,
        status: 'sent',
        subtotalVnd,
        totalVnd: subtotalVnd,
        createdAt: at(0, new Date().getHours()),
      });
    }
    return undefined;
  }

  // Imports preview / confirm (CSV payload from van-hanh).
  if (head === 'imports' && (second === 'preview' || second === 'confirm')) {
    if (method !== 'POST') return undefined;
    const data = asRecord(body);
    const csv = typeof data.csv === 'string' ? data.csv : '';
    const lines = csv.split('\n').map((line) => line.trim()).filter(Boolean);
    const dataRows = Math.max(lines.length - 1, 0);
    return {
      kind: data.kind ?? 'garments',
      totalRows: dataRows,
      validRows: dataRows,
      invalidRows: 0,
      duplicateRows: 0,
      errors: [],
      importedRows: second === 'confirm' ? dataRows : 0,
      status: second === 'confirm' ? 'imported' : 'preview',
      note: DEMO_NOTE,
      isDemo: true,
    };
  }

  // API key creation reveals a clearly-labelled demo secret once.
  if (head === 'api-keys' && rest.length === 1 && method === 'POST') {
    const data = asRecord(body);
    return {
      id: createdId('api-key'),
      name: data.name ?? data.label ?? 'Khóa API (demo)',
      label: data.label ?? data.name ?? 'Khóa API (demo)',
      prefix: 'wh_demo_new',
      scopes: Array.isArray(data.scopes) ? data.scopes : [],
      apiKey: 'wh_demo_key_mau_chi_hien_mot_lan',
      createdAt: at(0, new Date().getHours()),
      organizationId: ORG_ID,
      isDemo: true,
    };
  }

  // Nested actions on collection items.
  if (second && third && method === 'POST') {
    if (head === 'webhook-endpoints' && third === 'test') {
      return echo(createdId('webhook-delivery'), body, {
        endpointId: second,
        eventType: 'test.ping',
        status: 'delivered',
        statusCode: 200,
        attemptedAt: at(0, new Date().getHours()),
      });
    }
    if (head === 'reconciliation-cases' && third === 'resolve') {
      return echo(second, body, { status: 'resolved', resolvedAt: at(0, 12) });
    }
    if (head === 'payroll-periods' && third === 'lock') {
      const period = buildPayrollPeriods().find((row) => row.id === second);
      return { ...(period ?? {}), ...asRecord(body), id: second, status: 'locked', isDemo: true };
    }
    return undefined;
  }

  // Generic organisation collections.
  const collection = ORG_COLLECTIONS[head];
  if (!collection) return undefined;
  if (rest.length === 1) {
    if (method === 'GET') return list(collection());
    if (method === 'POST') {
      return echo(createdId(head.replace(/s$/, '')), body, {
        organizationId: ORG_ID,
        status: 'active',
        createdAt: at(0, new Date().getHours()),
      });
    }
    return undefined;
  }
  if (rest.length === 2 && second) {
    const existing = collection().find((row) => row.id === second);
    if (method === 'GET') return existing;
    if (method === 'PATCH' || method === 'PUT') {
      return { ...(existing ?? {}), ...asRecord(body), id: second, isDemo: true, updatedAt: at(0, new Date().getHours()) };
    }
    if (method === 'DELETE') {
      return { ok: true, deleted: true, id: second, isDemo: true };
    }
  }
  return undefined;
}

function buildBookingDetail(bookingId: string): Rec | undefined {
  const booking = buildBookings().find((row) => row.id === bookingId);
  if (!booking) return undefined;
  return {
    ...booking,
    items: [
      { id: 'demo-booking-item-1', name: 'Gói phóng sự ngày cưới (demo)', quantity: 1, unitPriceVnd: booking.totalVnd, resourceId: 'demo-resource-2', startsAt: booking.startsAt, endsAt: booking.endsAt, location: booking.location },
    ],
    history: [
      { from: null, to: 'inquiry', at: booking.createdAt, by: booking.coupleName, reason: 'Gửi yêu cầu báo giá (demo)' },
      { from: 'inquiry', to: booking.status, at: at(-10, 10), by: VENDOR_NAME, reason: 'Cập nhật trạng thái mẫu (demo)' },
    ],
    paymentsSummary: {
      totalVnd: booking.totalVnd,
      paidVnd: booking.paidVnd,
      remainingVnd: booking.totalVnd - booking.paidVnd,
    },
    contract: { id: `demo-contract-${bookingId.slice(-1)}`, status: 'signed', version: 1 },
    holdExpiresAt: null,
    holdId: null,
    onsiteExtras: bookingScopedList('onsite-extras', bookingId),
    isDemo: true,
  };
}

function buildContract(contractId: string): Rec {
  return {
    id: contractId,
    version: 1,
    body:
      'Hợp đồng dịch vụ chụp cưới mẫu (demo) giữa Studio Ánh Sáng (demo) ' +
      'và Minh & Anh (demo). Nội dung chỉ để xem trước giao diện.',
    bodyHash: 'demo-contract-hash',
    status: 'signed',
    signatures: [
      { signerName: VENDOR_NAME, role: 'vendor', signedAt: at(-12, 10) },
      { signerName: 'Minh & Anh (demo)', role: 'couple', signedAt: at(-12, 11) },
    ],
    isDemo: true,
  };
}

const BOOKING_LIST_KINDS = [
  'crew-assignments', 'fitting-appointments', 'garment-handovers',
  'retouch-jobs', 'album-designs', 'deliveries', 'food-tastings',
  'makeup-subjects', 'makeup-trials', 'tray-deliveries', 'disputes',
  'onsite-extras',
];

const BOOKING_SINGLE_KINDS = [
  'photo-session', 'banquet-detail', 'beo', 'transport-detail', 'tray-set',
];

function bookingRoute(
  method: string,
  bookingId: string,
  rest: string[],
  body: unknown,
): unknown {
  const [head, second] = rest;
  if (!head) {
    return method === 'GET' ? buildBookingDetail(bookingId) : undefined;
  }
  if (BOOKING_LIST_KINDS.includes(head) && rest.length === 1) {
    if (method === 'GET') return list(bookingScopedList(head, bookingId));
    if (method === 'POST') {
      return echo(createdId(head.replace(/s$/, '')), body, {
        bookingId,
        status: 'pending',
        createdAt: at(0, new Date().getHours()),
      });
    }
    return undefined;
  }
  if (BOOKING_SINGLE_KINDS.includes(head) && rest.length === 1) {
    if (method === 'GET') return bookingScopedSingle(head, bookingId);
    if (method === 'PUT' || method === 'PATCH' || method === 'POST') {
      return { ...bookingScopedSingle(head, bookingId), ...asRecord(body), bookingId, isDemo: true };
    }
    return undefined;
  }
  if (head === 'photo-gallery' && !second && method === 'GET') {
    const index = Math.max(Number(bookingId.slice(-1)) - 1, 0) % 3;
    return { ...buildGallery(index), bookingId };
  }
  if (head === 'photo-gallery' && second === 'publish' && method === 'POST') {
    const data = asRecord(body);
    const token = createdId('gallery-token');
    return echo(createdId('gallery'), body, {
      bookingId,
      photos: Array.isArray(data.photos) && data.photos.length > 0
        ? data.photos
        : buildGallery(0).photos,
      includedSelectionCount: data.includedSelectionCount ?? 30,
      selection: [],
      comments: {},
      status: 'published',
      galleryToken: token,
      galleryPath: `/gallery/${token}`,
      expiresAt: at(30, 23),
    });
  }
  if (head === 'banquet-detail' && second === 'sync-seating' && method === 'POST') {
    return { ...bookingScopedSingle('banquet-detail', bookingId), ...asRecord(body), synced: true, isDemo: true };
  }
  if (method !== 'POST' && method !== 'GET') return undefined;
  const booking = buildBookingDetail(bookingId) ?? {
    id: bookingId,
    organizationId: ORG_ID,
    vendorName: VENDOR_NAME,
    isDemo: true,
  };
  switch (head) {
    case 'transition': {
      const to = asRecord(body).to;
      return { ...booking, status: typeof to === 'string' ? to : booking.status, isDemo: true };
    }
    case 'complete':
      return { ...booking, status: 'completed', isDemo: true };
    case 'accept':
      return { ...booking, status: 'confirmed', isDemo: true };
    case 'review':
      return echo(createdId('review'), body, { bookingId, status: 'published', authorName: 'Minh & Anh (demo)' });
    case 'contract':
      return buildContract(`demo-contract-${bookingId.slice(-1)}`);
    case 'payment-schedule':
      return method === 'GET'
        ? { items: buildReceivables().filter((row) => row.bookingId === bookingId), isDemo: true }
        : undefined;
    case 'cancel-requests':
      return echo(createdId('cancel-request'), body, { bookingId, refundVnd: 2_000_000, creditVnd: 0, tierPercent: 50, paidVnd: Number(booking.paidVnd ?? 0), status: 'pending' });
    case 'reschedule-requests':
      return echo(createdId('reschedule-request'), body, { bookingId, status: 'pending' });
    case 'change-requests':
      return echo(second ?? createdId('change-request'), body, { bookingId, status: 'approved' });
    default:
      return undefined;
  }
}

/**
 * Answer one vendor/admin API request from demo data, or return
 * `undefined` for routes this module does not handle.
 */
export function demoVendorRoute(
  method: string,
  path: string,
  body?: unknown,
  query?: Record<string, unknown>,
): unknown | undefined {
  const verb = method.toUpperCase();
  query = query ?? {};
  const cleanPath = (path.split('?')[0] ?? path).replace(/\/+$/, '') || '/';
  const segments = cleanPath.split('/').filter(Boolean);
  const [head, second, third] = segments;
  const data = asRecord(body);

  // Organisation-scoped vendor routes (demo studio only).
  if (head === 'organizations' && second) {
    if (second !== ORG_ID) return undefined;
    return orgRoute(verb, segments.slice(2), body, query);
  }
  if (head === 'organizations' && segments.length === 1) {
    if (verb === 'GET') {
      return list([
        { id: ORG_ID, name: VENDOR_NAME, slug: 'studio-anh-cuoi-demo', kind: 'studio', status: 'active', createdBy: 'demo-user-minh', createdAt: at(-180, 9), isDemo: true },
      ]);
    }
    if (verb === 'POST') {
      const name = typeof data.name === 'string' ? data.name : 'Tổ chức (demo)';
      return {
        organization: {
          id: createdId('org'),
          name,
          slug: 'to-chuc-demo',
          kind: typeof data.kind === 'string' ? data.kind : 'studio',
          status: 'active',
          createdBy: 'demo-user-minh',
          createdAt: at(0, new Date().getHours()),
          isDemo: true,
        },
        isDemo: true,
      };
    }
    return undefined;
  }

  // Bookings (vendor calendar + booking-scoped operations).
  if (head === 'bookings' && segments.length === 1) {
    if (verb === 'GET') {
      if (
        typeof query.organizationId === 'string' &&
        query.organizationId !== ORG_ID
      ) {
        return list([]);
      }
      const bookings = buildBookings().filter(
        (booking) =>
          typeof query.status !== 'string' || booking.status === query.status,
      );
      return list(bookings);
    }
    if (verb === 'POST') {
      return echo(createdId('booking'), body, {
        organizationId: ORG_ID,
        vendorName: VENDOR_NAME,
        coupleName: 'Minh & Anh (demo)',
        status: 'inquiry',
        totalVnd: 14_900_000,
        paidVnd: 0,
        createdAt: at(0, new Date().getHours()),
      });
    }
    return undefined;
  }
  if (head === 'bookings' && second) {
    // Onsite-extra confirmation: /bookings/:id/onsite-extras/:extraId/confirm
    if (third === 'onsite-extras' && segments[4] === 'confirm' && verb === 'POST') {
      return echo(segments[3] ?? 'demo-extra-1', body, {
        bookingId: second,
        status: 'confirmed',
        confirmedAt: at(0, new Date().getHours()),
      });
    }
    return bookingRoute(verb, second, segments.slice(2), body);
  }

  // Holds, quotes, waitlist, contracts, receivables.
  if (head === 'holds') {
    const hold = (id: string): Rec => ({
      id,
      organizationId: ORG_ID,
      resourceId: typeof data.resourceId === 'string' ? data.resourceId : 'demo-resource-2',
      weddingProjectId: 'demo-project-1',
      startsAt: typeof data.startsAt === 'string' ? data.startsAt : at(14, 7),
      endsAt: typeof data.endsAt === 'string' ? data.endsAt : at(14, 15),
      expiresAt: new Date(Date.now() + 48 * 3600_000).toISOString(),
      remainingSeconds: 48 * 3600,
      status: 'active',
      isDemo: true,
    });
    if (segments.length === 1 && verb === 'POST') return hold(createdId('hold'));
    if (second && segments.length === 2 && verb === 'GET') return hold(second);
    if (second && third === 'extend' && verb === 'POST') return hold(second);
    if (second && segments.length === 2 && verb === 'DELETE') {
      return { ok: true, deleted: true, id: second, status: 'released', isDemo: true };
    }
    return undefined;
  }
  if (head === 'quotes' && second && verb === 'POST') {
    if (third === 'approve') return echo(second, body, { status: 'accepted' });
    if (third === 'reject') return echo(second, body, { status: 'declined' });
    return undefined;
  }
  if (head === 'waitlist-entries' && verb === 'POST') {
    return echo(createdId('waitlist-entry'), body, { organizationId: ORG_ID, status: 'waiting' });
  }
  if (head === 'contracts' && second) {
    if (segments.length === 2 && verb === 'GET') return buildContract(second);
    if (third === 'otp' && verb === 'POST') {
      return { expiresAt: new Date(Date.now() + 10 * 60_000).toISOString(), devOtp: '000000', isDemo: true };
    }
    if (third === 'sign' && verb === 'POST') {
      return { ...buildContract(second), status: 'signed', isDemo: true };
    }
    return undefined;
  }
  if (head === 'receivables' && second) {
    const receivable = buildReceivables().find((row) => row.id === second);
    if (third === 'vietqr' && verb === 'GET') {
      return {
        payload: `DEMO-VIETQR-${second}`,
        reconciliationCode: receivable?.reconciliationCode ?? 'DEMO-COC-1',
        amountVnd: receivable?.amountVnd ?? 4_470_000,
        bankBin: '000000',
        bankAccountNo: '0000000000',
        bankAccountName: 'STUDIO ANH SANG DEMO',
        isDemo: true,
      };
    }
    if (third === 'manual-payments' && verb === 'POST') {
      return echo(createdId('manual-payment'), body, {
        receivableId: second,
        status: 'paid',
        recordedAt: at(0, new Date().getHours()),
      });
    }
    return undefined;
  }
  if (head === 'crew-assignments' && second && third === 'status' && verb === 'POST') {
    return echo(second, body, { status: 'completed' });
  }
  if (head === 'garment-handovers' && second && third === 'inspect' && verb === 'POST') {
    return echo(second, body, { status: 'returned', inspectedAt: at(0, 12) });
  }
  if (head === 'refunds' && second && verb === 'POST') {
    const refund = buildRefunds().find((row) => row.id === second) ?? { id: second };
    if (third === 'approve') {
      return {
        ...refund,
        status: data.decision === 'reject' ? 'rejected' : 'approved',
        isDemo: true,
      };
    }
    if (third === 'pay') {
      return { ...refund, status: 'paid', bankRef: data.bankRef ?? 'DEMO-REFUND-TX', isDemo: true };
    }
    return undefined;
  }

  // Public gallery proofing.
  if (head === 'public' && second === 'galleries' && third) {
    const gallery = buildGalleries().find(
      (row) => row.galleryToken === third || row.id === third,
    );
    if (!gallery) return undefined;
    if (segments.length === 3 && verb === 'GET') return gallery;
    if (segments[3] === 'selection' && verb === 'PUT') {
      const selected = Array.isArray(data.selectedPhotoIds)
        ? data.selectedPhotoIds.map(String)
        : [];
      const included = Number(gallery.includedSelectionCount ?? 0);
      const extraCount = Math.max(selected.length - included, 0);
      return {
        ...gallery,
        selection: selected,
        comments: asRecord(data.comments),
        selectedCount: selected.length,
        extraCount,
        extraChargeVnd: extraCount * Number(gallery.extraPhotoPriceVnd ?? 0),
        isDemo: true,
      };
    }
    return undefined;
  }

  // Subscription plans (public pricing).
  if (head === 'subscription-plans' && verb === 'GET') return list(buildPlans());

  // Message threads (vendor inbox in quan-ly).
  if (head === 'message-threads') {
    if (segments.length === 1 && verb === 'GET') return list(buildMessageThreads());
    if (second && third === 'messages') {
      if (verb === 'GET') return list(buildThreadMessages(second));
      if (verb === 'POST') {
        return echo(createdId('message'), body, {
          threadId: second,
          senderName: VENDOR_NAME,
          mine: true,
          isMine: true,
          createdAt: at(0, new Date().getHours()),
        });
      }
    }
    return undefined;
  }

  // Platform admin.
  if (head === 'admin') {
    if (second === 'executive-report' && verb === 'GET') return buildExecutiveReport();
    if (second === 'market-analytics' && verb === 'GET') return buildMarketAnalytics();
    if (second === 'fraud-signals') {
      if (segments.length === 2 && verb === 'GET') return list(buildFraudSignals());
      if (third && segments[3] === 'decide' && verb === 'POST') {
        const signal = buildFraudSignals().find((row) => row.id === third) ?? { id: third };
        return { ...signal, status: data.decision ?? 'dismissed', isDemo: true };
      }
      return undefined;
    }
    if (second === 'feature-flags') {
      if (verb === 'GET') return list(buildFeatureFlags());
      if (verb === 'PUT' || verb === 'PATCH' || verb === 'POST') {
        return {
          key: data.key ?? 'demo_flag',
          enabled: Boolean(data.enabled),
          description: 'Cờ tính năng mẫu (demo)',
          isDemo: true,
        };
      }
      return undefined;
    }
    if (second === 'disputes') {
      if (segments.length === 2 && verb === 'GET') return list(buildDisputes());
      if (third && segments[3] === 'resolve' && verb === 'POST') {
        const dispute = buildDisputes().find((row) => row.id === third) ?? { id: third };
        return { ...dispute, ...data, id: third, status: 'resolved', isDemo: true };
      }
      return undefined;
    }
    if (second === 'refunds' && verb === 'GET') return list(buildRefunds());
    return undefined;
  }

  // Partner referrals.
  if (head === 'partner') {
    if (second === 'referral-codes') {
      if (verb === 'GET') return list(buildReferralCodes());
      if (verb === 'POST') {
        return echo(createdId('referral-code'), body, {
          code: `DEMO-PARTNER-${String(createSeq).padStart(2, '0')}`,
          clicks: 0,
          conversions: 0,
          createdAt: at(0, new Date().getHours()),
        });
      }
      return undefined;
    }
    if (second === 'commissions' && verb === 'GET') return list(buildPartnerCommissions());
    if (second === 'statement' && verb === 'GET') return buildPartnerStatement();
    return undefined;
  }
  if (head === 'referrals' && second === 'claim' && verb === 'POST') {
    return { ok: true, code: data.code ?? null, status: 'claimed', isDemo: true };
  }

  // Loyalty, concierge, offers, campaigns (uu-dai).
  if (head === 'partner-offers' && verb === 'GET') {
    const offers = buildPartnerOffers().filter(
      (offer) => typeof query.kind !== 'string' || offer.kind === query.kind,
    );
    return list(offers);
  }
  if (head === 'platform-campaigns' && verb === 'GET') {
    return list(buildPlatformCampaigns());
  }
  if (head === 'concierge' && second === 'requests' && verb === 'POST') {
    return echo(createdId('concierge-request'), body, {
      status: 'pending',
      createdAt: at(0, new Date().getHours()),
    });
  }
  if (head === 'me') {
    if (second === 'notifications' && verb === 'GET') return buildNotifications();
    if (second === 'loyalty' && segments.length === 2 && verb === 'GET') {
      return buildLoyalty();
    }
    if (second === 'loyalty' && third === 'redeem' && verb === 'POST') {
      const points = Number(data.points ?? 0);
      return {
        ...buildLoyalty(),
        points: Math.max(2_450 - points, 0),
        redeemedPoints: points,
        status: 'redeemed',
        isDemo: true,
      };
    }
    if (second === 'concierge' && third === 'requests') {
      if (verb === 'GET') return list(buildConciergeRequests());
      if (verb === 'POST') {
        return echo(createdId('concierge-request'), body, { status: 'pending', createdAt: at(0, new Date().getHours()) });
      }
      return undefined;
    }
    if (second === 'data-export' && verb === 'GET') {
      return {
        exportedAt: at(0, new Date().getHours()),
        user: { id: 'demo-user-minh', displayName: 'Minh (demo)', email: 'minh.demo@example.com' },
        organizations: [{ id: ORG_ID, name: VENDOR_NAME, role: 'VENDOR_OWNER' }],
        bookings: buildBookings().slice(0, 3),
        loyalty: buildLoyalty(),
        note: DEMO_NOTE,
        isDemo: true,
      };
    }
    if (second === 'account-deletion-request' && verb === 'POST') {
      return { ok: true, status: 'requested', note: 'Yêu cầu mẫu (demo) — tài khoản demo không bị xóa.', isDemo: true };
    }
    if (second === 'notification-preferences') {
      if (verb === 'GET') {
        return { channels: { email: true, in_app: true }, isDemo: true };
      }
      if (verb === 'PATCH' || verb === 'PUT') {
        return {
          channels: {
            email: data.emailEnabled !== false,
            in_app: data.inAppEnabled !== false,
          },
          isDemo: true,
        };
      }
      return undefined;
    }
    if (second === 'push-subscriptions' && segments.length === 2 && verb === 'POST') {
      return echo(createdId('push-subscription'), { userAgent: data.userAgent }, { status: 'active' });
    }
    return undefined;
  }

  return undefined;
}
