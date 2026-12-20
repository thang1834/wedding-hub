import type { AppNotification } from '~/types/api';
import type {
  Booking,
  BookingContract,
  BookingDetail,
  CancelRequestResult,
  ContractOtpResult,
  Dispute,
  Hold,
  OnsiteExtra,
  PaymentSchedule,
  Receivable,
  RescheduleRequestResult,
  VietQrInfo,
  WaitlistEntry,
} from '~/types/booking';
import type { AiAssistantReply, ImportSuggestion } from '~/types/growth';
import type {
  CouponValidation,
  Favorite,
  MessageThread,
  Quote,
  QuoteLead,
  QuoteRequest,
  QuoteRequestDetail,
  ThreadMessage,
} from '~/types/marketplace';
import type {
  BudgetItem,
  BudgetResponse,
  BudgetTotals,
  ChecklistItem,
  GiftBookResponse,
  GiftRecord,
  GuestCheckIn,
  GuestHousehold,
  GuestImportPreview,
  GuestPhoto,
  GuestSummary,
  InvitationLink,
  LunarCalendarResponse,
  LunarDate,
  MoodboardItem,
  PlanTable,
  ProjectDocument,
  ProjectMember,
  ProjectOverview,
  ReminderItem,
  RunOfShow,
  RunOfShowItem,
  TablePlan,
  TableScenarios,
  VendorTracking,
  WeddingEvent,
  WeddingProject,
  WeddingWebsite,
  WeddingWish,
} from '~/types/planning';
import { DEMO_WEDDING_SLUG, demoVendors } from '~/utils/demoData';

/**
 * Couple-side demo data (demo mode only): one coherent, clearly
 * labelled sample plan for "Minh (demo) & Anh (demo)" so every
 * planning / booking screen renders rich content without a backend.
 *
 * `demoPlanningRoute` returns `undefined` for routes it does not own
 * (public marketplace, vendor/admin areas, auth, …) so the caller can
 * fall through to the next demo handler or the real API. Mutations are
 * applied to an in-memory copy of the seed, so edits/deletes survive
 * the page refresh that follows them within the demo session; nothing
 * is persisted and no real money, account or image URL is involved.
 *
 * Shared facts (kept consistent across every screen): wedding day is
 * today + 75 days; 86 guest households / 214 people invited, 68
 * households responded, 156 people confirmed; budget estimated
 * 485tr / quoted 462tr / signed 398tr / paid 186tr / owed 212tr VND;
 * checklist 42 items with 18 done; 9 tracked vendor categories
 * (6 booked, 2 quoted, 1 still researching).
 */

const PROJECT_ID = 'demo-project';
const GROOM = 'Minh (demo)';
const BRIDE = 'Anh (demo)';

/** Checklist rows carry a priority the planning contract has not
 * adopted yet; the demo keeps it as an extra, harmless field. */
type DemoChecklistItem = ChecklistItem & {
  priority: 'high' | 'medium' | 'low';
};

// --- Relative dates (Asia/Saigon wall clock) -------------------------------

function todayInSaigon(): { year: number; month: number; day: number } {
  const parts = new Intl.DateTimeFormat('en-CA', {
    timeZone: 'Asia/Saigon',
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
  }).formatToParts(new Date());
  const pick = (type: string) =>
    Number(parts.find((part) => part.type === type)?.value ?? '0');
  return { year: pick('year'), month: pick('month'), day: pick('day') };
}

const pad2 = (value: number) => String(value).padStart(2, '0');

/** ISO date (YYYY-MM-DD) `offsetDays` from today in Asia/Saigon. */
function dateAt(offsetDays: number): string {
  const today = todayInSaigon();
  const date = new Date(
    Date.UTC(today.year, today.month - 1, today.day + offsetDays),
  );
  return `${date.getUTCFullYear()}-${pad2(date.getUTCMonth() + 1)}-${pad2(date.getUTCDate())}`;
}

/** ISO datetime with a fixed +07:00 offset, `offsetDays` from today. */
function dateTimeAt(offsetDays: number, time: string): string {
  return `${dateAt(offsetDays)}T${time}:00+07:00`;
}

/** ISO datetime a few hours from now (hold countdowns, notifications). */
function hoursFromNow(hours: number): string {
  return new Date(Date.now() + hours * 3_600_000).toISOString();
}

const WEDDING_OFFSET = 75;
const AN_HOI_OFFSET = 32;

// --- Lunar calendar ---------------------------------------------------------
// The platform calendar is Vietnamese; the Intl Chinese calendar tracks
// it closely enough for a demo hint (rare one-day differences around a
// new moon are possible) and needs no bundled ephemeris.

const CAN = ['Giáp', 'Ất', 'Bính', 'Đinh', 'Mậu', 'Kỷ', 'Canh', 'Tân', 'Nhâm', 'Quý'];
const CHI = ['Tý', 'Sửu', 'Dần', 'Mão', 'Thìn', 'Tỵ', 'Ngọ', 'Mùi', 'Thân', 'Dậu', 'Tuất', 'Hợi'];

function lunarOf(isoDate: string): LunarDate {
  const date = new Date(`${isoDate.slice(0, 10)}T12:00:00+07:00`);
  try {
    const parts = new Intl.DateTimeFormat('en-u-ca-chinese', {
      timeZone: 'Asia/Saigon',
      day: 'numeric',
      month: 'numeric',
      year: 'numeric',
    }).formatToParts(date);
    const rawMonth = parts.find((part) => part.type === 'month')?.value ?? '1';
    const day = Number(parts.find((part) => part.type === 'day')?.value ?? '1');
    // The Chinese calendar reports the lunar year as `relatedYear`,
    // which the standard part-type union does not list.
    const year = Number(
      parts.find((part) => (part.type as string) === 'relatedYear')?.value ??
        parts.find((part) => part.type === 'year')?.value ??
        date.getUTCFullYear(),
    );
    return {
      day,
      month: Number.parseInt(rawMonth, 10) || 1,
      year,
      leap: rawMonth.includes('bis'),
    };
  } catch {
    return { day: 1, month: 1, year: date.getUTCFullYear(), leap: false };
  }
}

function canChiYear(lunarYear: number): string {
  return `${CAN[(lunarYear + 6) % 10]} ${CHI[(lunarYear + 8) % 12]}`;
}

function lunarTextOf(isoDate: string): string {
  const lunar = lunarOf(isoDate);
  return `Ngày ${lunar.day} tháng ${lunar.month}${lunar.leap ? ' nhuận' : ''} năm ${canChiYear(lunar.year)} âm lịch (demo)`;
}

function lunarResponse(isoDate: string): LunarCalendarResponse {
  const solar = isoDate.slice(0, 10);
  const lunar = lunarOf(solar);
  return {
    solar,
    lunar,
    canChiYear: canChiYear(lunar.year),
    note: 'Ngày âm lịch mẫu trong bản demo.',
  };
}

// --- Small helpers -----------------------------------------------------------

let createdCounter = 0;
function demoId(prefix: string): string {
  createdCounter += 1;
  return `demo-${prefix}-${createdCounter}`;
}

function clone<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

function asRecord(body: unknown): Record<string, unknown> {
  return body && typeof body === 'object' && !Array.isArray(body)
    ? (body as Record<string, unknown>)
    : {};
}

function textOf(value: unknown): string | undefined {
  return typeof value === 'string' && value.trim() ? value.trim() : undefined;
}

function numberOf(value: unknown): number | undefined {
  const parsed = typeof value === 'number' ? value : Number(value);
  return Number.isFinite(parsed) ? parsed : undefined;
}

const vendorByOrg = (organizationId: string) =>
  demoVendors.find((vendor) => vendor.organizationId === organizationId);
const vendorName = (organizationId: string) =>
  vendorByOrg(organizationId)?.name ?? 'Nhà cung cấp (demo)';

// --- Seed: project, events, members ------------------------------------------

function seedProject(): WeddingProject {
  return {
    id: PROJECT_ID,
    title: 'Đám cưới Minh & Anh (demo)',
    groomName: GROOM,
    brideName: BRIDE,
    weddingDate: dateAt(WEDDING_OFFSET),
    region: 'mien-bac',
    religion: 'khong',
    scale: 'vua',
    budgetTotal: 500_000_000,
    myRole: 'owner',
    myPermissions: {
      guests: 'edit',
      checklist: 'edit',
      schedule: 'edit',
      budget: 'edit',
      giftBook: 'edit',
      documents: 'edit',
    },
    createdAt: dateTimeAt(-60, '09:00'),
  };
}

const EVENT_IDS = {
  damNgo: 'demo-event-dam-ngo',
  anHoi: 'demo-event-an-hoi',
  giaTien: 'demo-event-gia-tien',
  ruocDau: 'demo-event-ruoc-dau',
  tiecNhaGai: 'demo-event-tiec-nha-gai',
  tiecNhaTrai: 'demo-event-tiec-nha-trai',
  laiMat: 'demo-event-lai-mat',
} as const;

function seedEvents(): WeddingEvent[] {
  const rows: Array<
    [string, string, string, number, string, string, string, string]
  > = [
    // id, kind, title, offset, start, end, venue, notes
    [EVENT_IDS.damNgo, 'dam_ngo', 'Lễ dạm ngõ (demo)', -21, '09:00', '11:00', 'Tư gia nhà gái (địa điểm mẫu)', 'Đã xong: hai nhà thống nhất ngày ăn hỏi và ngày cưới.'],
    [EVENT_IDS.anHoi, 'an_hoi', 'Lễ ăn hỏi (demo)', AN_HOI_OFFSET, '09:00', '11:30', 'Tư gia nhà gái (địa điểm mẫu)', '7 tráp, đội bê tráp 7 người mỗi nhà.'],
    [EVENT_IDS.giaTien, 'gia_tien', 'Lễ gia tiên (demo)', WEDDING_OFFSET, '07:30', '08:30', 'Tư gia nhà trai (địa điểm mẫu)', 'Thắp hương gia tiên, trao nhẫn và trang sức.'],
    [EVENT_IDS.ruocDau, 'ruoc_dau', 'Rước dâu (demo)', WEDDING_OFFSET, '08:30', '10:00', 'Từ nhà gái về nhà trai (lộ trình mẫu)', 'Đoàn xe 5 chiếc, xuất phát đúng giờ hoàng đạo.'],
    [EVENT_IDS.tiecNhaGai, 'tiec_nha_gai', 'Tiệc nhà gái (demo)', WEDDING_OFFSET, '11:00', '14:00', vendorName('demo-org-venue'), 'Sảnh mẫu 12 bàn, đón khách từ 10:30.'],
    [EVENT_IDS.tiecNhaTrai, 'tiec_nha_trai', 'Tiệc nhà trai (demo)', WEDDING_OFFSET + 1, '11:00', '14:00', 'Nhà văn hoá khu dân cư (địa điểm mẫu)', 'Sảnh mẫu 10 bàn, đón khách từ 10:30.'],
    [EVENT_IDS.laiMat, 'lai_mat', 'Lại mặt (demo)', WEDDING_OFFSET + 7, '10:00', '12:00', 'Tư gia nhà gái (địa điểm mẫu)', 'Cặp đôi về thăm nhà gái, ăn bữa cơm thân mật.'],
  ];
  return rows.map(([id, kind, title, offset, start, end, venue, notes], index) => ({
    id,
    kind,
    title,
    startsAt: dateTimeAt(offset, start),
    endsAt: dateTimeAt(offset, end),
    lunarDateText: lunarTextOf(dateAt(offset)),
    venueName: venue,
    address: 'Địa chỉ mẫu, Hà Nội (demo)',
    mapUrl: null,
    notes,
    sortOrder: index + 1,
  }));
}

const MEMBER_IDS = {
  minh: 'demo-user-minh',
  anh: 'demo-user-anh',
  meMinh: 'demo-user-me-minh',
  boAnh: 'demo-user-bo-anh',
  chiAnh: 'demo-user-chi-anh',
} as const;

function seedMembers(): ProjectMember[] {
  const full = {
    guests: 'edit',
    checklist: 'edit',
    schedule: 'edit',
    budget: 'edit',
    giftBook: 'edit',
    documents: 'edit',
  };
  return [
    { id: 'demo-member-minh', userId: MEMBER_IDS.minh, displayName: GROOM, email: 'minh.demo@example.com', role: 'owner', permissions: full, status: 'active' },
    { id: 'demo-member-anh', userId: MEMBER_IDS.anh, displayName: BRIDE, email: 'anh.demo@example.com', role: 'partner', permissions: full, status: 'active' },
    { id: 'demo-member-me-minh', userId: MEMBER_IDS.meMinh, displayName: 'Mẹ chú rể (demo)', email: 'me-minh.demo@example.com', role: 'family', permissions: { guests: 'view', checklist: 'view', schedule: 'view', budget: 'view', giftBook: 'none', documents: 'view' }, status: 'active' },
    { id: 'demo-member-bo-anh', userId: MEMBER_IDS.boAnh, displayName: 'Bố cô dâu (demo)', email: 'bo-anh.demo@example.com', role: 'family', permissions: { guests: 'edit', checklist: 'view', schedule: 'view', budget: 'none', giftBook: 'none', documents: 'view' }, status: 'active' },
    { id: 'demo-member-chi-anh', userId: MEMBER_IDS.chiAnh, displayName: 'Chị gái cô dâu (demo)', email: 'chi-anh.demo@example.com', role: 'family', permissions: { guests: 'edit', checklist: 'edit', schedule: 'edit', budget: 'none', giftBook: 'none', documents: 'edit' }, status: 'invited' },
  ];
}

// --- Seed: checklist (42 items, 18 done) --------------------------------------

const ASSIGNEES: Record<string, { userId: string; name: string }> = {
  minh: { userId: MEMBER_IDS.minh, name: GROOM },
  anh: { userId: MEMBER_IDS.anh, name: BRIDE },
  meMinh: { userId: MEMBER_IDS.meMinh, name: 'Mẹ chú rể (demo)' },
  boAnh: { userId: MEMBER_IDS.boAnh, name: 'Bố cô dâu (demo)' },
  chiAnh: { userId: MEMBER_IDS.chiAnh, name: 'Chị gái cô dâu (demo)' },
};

function seedChecklist(): DemoChecklistItem[] {
  // [title, category, due offset, assignee, priority, eventId]
  const done: Array<[string, string, number, string, DemoChecklistItem['priority'], string?]> = [
    ['Chốt ngày cưới với hai nhà', 'Nghi lễ', -45, 'minh', 'high'],
    ['Xem ngày âm lịch và giờ hoàng đạo', 'Nghi lễ', -44, 'meMinh', 'high'],
    ['Lập ngân sách tổng và chia theo bên chi trả', 'Ngân sách', -42, 'anh', 'high'],
    ['Lễ dạm ngõ tại nhà gái', 'Nghi lễ', -21, 'minh', 'high', EVENT_IDS.damNgo],
    ['Đặt cọc sảnh tiệc nhà gái', 'Nhà cung cấp', -35, 'anh', 'high', EVENT_IDS.tiecNhaGai],
    ['Đặt studio chụp ảnh cưới', 'Nhà cung cấp', -30, 'anh', 'medium'],
    ['Thử váy cưới và áo dài ăn hỏi lần 1', 'Trang phục', -28, 'anh', 'medium', EVENT_IDS.anHoi],
    ['Chọn nhẫn cưới (mẫu demo)', 'Trang sức', -25, 'minh', 'medium'],
    ['Lên danh sách khách mời sơ bộ hai nhà', 'Khách mời', -24, 'boAnh', 'high'],
    ['Đặt tráp lễ vật ăn hỏi', 'Nghi lễ', -20, 'meMinh', 'high', EVENT_IDS.anHoi],
    ['Chốt tông màu và moodboard', 'Trang trí', -18, 'anh', 'low'],
    ['Đặt trang trí gia tiên', 'Trang trí', -16, 'minh', 'medium', EVENT_IDS.giaTien],
    ['Khám sức khoẻ tiền hôn nhân', 'Giấy tờ', -14, 'anh', 'medium'],
    ['Chuẩn bị hồ sơ đăng ký kết hôn', 'Giấy tờ', -12, 'minh', 'high'],
    ['Gửi save-the-date cho khách thân thiết', 'Khách mời', -10, 'anh', 'low'],
    ['Chốt thực đơn tiệc nhà gái', 'Ẩm thực', -8, 'boAnh', 'medium', EVENT_IDS.tiecNhaGai],
    ['Đặt makeup cô dâu và hai mẹ', 'Nhà cung cấp', -6, 'anh', 'medium'],
    ['Họp hai nhà thống nhất kịch bản ăn hỏi', 'Nghi lễ', -3, 'meMinh', 'high', EVENT_IDS.anHoi],
  ];
  const upcoming: Array<
    [string, string, number, 'todo' | 'doing', string, DemoChecklistItem['priority'], string?]
  > = [
    ['Xác nhận lại số bàn dự kiến với nhà hàng', 'Nhà cung cấp', 3, 'doing', 'anh', 'high', EVENT_IDS.tiecNhaGai],
    ['Gọi nhắc 18 hộ khách chưa phản hồi RSVP', 'Khách mời', 5, 'doing', 'chiAnh', 'high'],
    ['Thử makeup và chốt kiểu tóc cô dâu', 'Trang phục', 7, 'todo', 'anh', 'medium'],
    ['Thanh toán đợt 2 cho studio ảnh cưới', 'Ngân sách', 9, 'todo', 'minh', 'medium'],
    ['Chốt mẫu thiệp giấy và in thử 10 thiệp', 'Thiệp mời', 11, 'doing', 'anh', 'medium'],
    ['Đo vest chú rể và áo dài hai mẹ', 'Trang phục', 13, 'todo', 'minh', 'medium', EVENT_IDS.anHoi],
    ['Xác nhận đội bê tráp và trang phục đồng bộ', 'Nghi lễ', 16, 'todo', 'chiAnh', 'high', EVENT_IDS.anHoi],
    ['Chụp ảnh cưới ngoại cảnh (demo)', 'Ảnh cưới', 18, 'todo', 'anh', 'high'],
    ['Ký hợp đồng xe hoa và xe đón khách', 'Nhà cung cấp', 20, 'todo', 'minh', 'medium', EVENT_IDS.ruocDau],
    ['Đặt bánh cưới và hoa cầm tay', 'Ẩm thực', 24, 'todo', 'anh', 'low', EVENT_IDS.tiecNhaGai],
    ['Tổng duyệt kịch bản lễ ăn hỏi', 'Nghi lễ', 29, 'todo', 'meMinh', 'high', EVENT_IDS.anHoi],
    ['Lễ ăn hỏi', 'Nghi lễ', AN_HOI_OFFSET, 'todo', 'minh', 'high', EVENT_IDS.anHoi],
    ['Đăng ký kết hôn tại UBND phường', 'Giấy tờ', 38, 'todo', 'minh', 'high'],
    ['Gửi thiệp mời chính thức cho 86 hộ khách', 'Khách mời', 42, 'todo', 'chiAnh', 'high'],
    ['Chốt sơ đồ bàn tiệc hai nhà', 'Khách mời', 50, 'todo', 'anh', 'high', EVENT_IDS.tiecNhaGai],
    ['Thử váy cưới lần cuối và lấy váy', 'Trang phục', 55, 'todo', 'anh', 'medium'],
    ['Thanh toán phần còn lại cho nhà hàng', 'Ngân sách', 60, 'todo', 'minh', 'high', EVENT_IDS.tiecNhaGai],
    ['Chuẩn bị phong bì, sổ tiền mừng và hộp đựng', 'Nghi lễ', 63, 'todo', 'meMinh', 'medium'],
    ['Họp ekip điều phối ngày cưới', 'Điều phối', 66, 'todo', 'chiAnh', 'high', EVENT_IDS.giaTien],
    ['Kiểm tra nhẫn, trang sức và lễ vật mang theo', 'Nghi lễ', 70, 'todo', 'minh', 'high', EVENT_IDS.giaTien],
    ['Trang trí gia tiên và cổng hoa', 'Trang trí', 73, 'todo', 'anh', 'medium', EVENT_IDS.giaTien],
    ['Đón khách và check-in tiệc nhà gái', 'Điều phối', WEDDING_OFFSET, 'todo', 'chiAnh', 'high', EVENT_IDS.tiecNhaGai],
    ['Tiệc nhà trai', 'Nghi lễ', WEDDING_OFFSET + 1, 'todo', 'minh', 'high', EVENT_IDS.tiecNhaTrai],
    ['Lại mặt và cảm ơn hai nhà', 'Nghi lễ', WEDDING_OFFSET + 7, 'todo', 'anh', 'medium', EVENT_IDS.laiMat],
  ];
  const toItem = (
    row: [string, string, number, string, DemoChecklistItem['priority'], string?],
    status: DemoChecklistItem['status'],
    index: number,
  ): DemoChecklistItem => {
    const assignee = ASSIGNEES[row[3]] ?? ASSIGNEES.minh!;
    return {
      id: `demo-checklist-${String(index + 1).padStart(2, '0')}`,
      title: row[0],
      category: row[1],
      dueDate: dateAt(row[2]),
      status,
      assigneeUserId: assignee.userId,
      assigneeName: assignee.name,
      dependsOnId: null,
      eventId: row[5] ?? null,
      notes: 'Việc mẫu trong kế hoạch demo.',
      daysBefore: Math.max(0, WEDDING_OFFSET - row[2]),
      templateCode: null,
      priority: row[4],
    };
  };
  return [
    ...done.map((row, index) => toItem(row, 'done', index)),
    ...upcoming.map((row, index) =>
      toItem([row[0], row[1], row[2], row[4], row[5], row[6]], row[3], done.length + index),
    ),
  ];
}

function upcomingChecklist(items: DemoChecklistItem[]): DemoChecklistItem[] {
  return items
    .filter((item) => item.status !== 'done')
    .sort((a, b) => String(a.dueDate).localeCompare(String(b.dueDate)));
}

// --- Seed: budget + vendor tracking -------------------------------------------
// Item figures (million VND) sum exactly to the shared totals:
// estimated 485 / quoted 462 / signed 398 / paid 186 / owed 212.

function seedVendorTrackings(): VendorTracking[] {
  const rows: Array<
    [string, string, string, string | null, string, string | null, string]
  > = [
    // id, categoryCode, categoryName, vendorName, status, budgetItemId, notes
    ['demo-tracking-venue', 'venue', 'Nhà hàng và sảnh tiệc', vendorName('demo-org-venue'), 'booked', 'demo-budget-venue-gai', 'Đã cọc 50%, chốt thực đơn 8 món (demo).'],
    ['demo-tracking-studio', 'studio', 'Studio ảnh cưới', vendorName('demo-org-studio'), 'booked', 'demo-budget-studio', 'Chụp ngoại cảnh trước cưới, phóng sự ngày cưới (demo).'],
    ['demo-tracking-makeup', 'makeup', 'Trang điểm cô dâu', vendorName('demo-org-makeup'), 'booked', 'demo-budget-makeup', 'Đang giữ lịch ngày cưới, chờ chuyển cọc (demo).'],
    ['demo-tracking-dress', 'bridal-dress', 'Váy cưới và áo dài', vendorName('demo-org-dress'), 'booked', 'demo-budget-dress', '2 váy + áo dài ăn hỏi + vest chú rể (demo).'],
    ['demo-tracking-decor', 'decor-planner', 'Trang trí và wedding planner', vendorName('demo-org-decor'), 'booked', 'demo-budget-decor', 'Gia tiên, cổng hoa và điều phối ngày cưới (demo).'],
    ['demo-tracking-trap', 'trap-le-vat', 'Tráp, mâm quả và lễ vật', vendorName('demo-org-trap'), 'booked', 'demo-budget-trap', '7 tráp, đội bê tráp đồng phục (demo).'],
    ['demo-tracking-car', 'wedding-car', 'Xe hoa và xe đón khách', 'Xe hoa Thành Công (demo)', 'quoted', 'demo-budget-car', 'Đã có báo giá 5 xe, chờ ký hợp đồng (demo).'],
    ['demo-tracking-mc', 'mc-band', 'MC, ban nhạc và DJ', 'MC & Ban nhạc Sông Hồng (demo)', 'quoted', 'demo-budget-mc', 'Báo giá MC + ban nhạc 3 người, đang so lịch (demo).'],
    ['demo-tracking-rings', 'rings-jewelry', 'Nhẫn cưới và trang sức', null, 'shortlisted', 'demo-budget-rings', 'Đang tìm hiểu: so sánh 3 mẫu nhẫn tại 2 tiệm (demo).'],
  ];
  return rows.map(([id, categoryCode, categoryName, name, status, budgetItemId, notes], index) => ({
    id,
    categoryCode,
    categoryName,
    vendorName: name,
    status,
    contactName: name ? `Đầu mối ${categoryName.toLowerCase()} (demo)` : null,
    phone: name ? `0900 000 ${String(101 + index)} (demo)` : null,
    notes,
    budgetItemId,
  }));
}

function seedBudgetItems(): BudgetItem[] {
  // [id, category, title, payer, estimated, quoted, signed, paid, due offset, trackingId]
  // Money in million VND here for readability; converted below.
  const rows: Array<
    [string, string, string, string, number, number, number, number, number, string | null]
  > = [
    ['demo-budget-venue-gai', 'venue', 'Tiệc nhà gái — sảnh và thực đơn (demo)', 'bride_family', 140, 138, 130, 65, WEDDING_OFFSET - 15, 'demo-tracking-venue'],
    ['demo-budget-venue-trai', 'venue', 'Tiệc nhà trai — sảnh và thực đơn (demo)', 'groom_family', 125, 120, 116, 50, WEDDING_OFFSET - 10, null],
    ['demo-budget-studio', 'studio', 'Chụp ảnh cưới và album (demo)', 'couple', 26, 24, 22, 11, 17, 'demo-tracking-studio'],
    ['demo-budget-photo-video', 'photo-video', 'Quay phim phóng sự ngày cưới (demo)', 'couple', 20, 19, 17, 5, WEDDING_OFFSET - 7, null],
    ['demo-budget-makeup', 'makeup', 'Trang điểm cô dâu và hai mẹ (demo)', 'couple', 11, 10, 9, 3, WEDDING_OFFSET - 1, 'demo-tracking-makeup'],
    ['demo-budget-dress', 'bridal-dress', 'Váy cưới, áo dài và vest (demo)', 'couple', 24, 22, 20, 10, 54, 'demo-tracking-dress'],
    ['demo-budget-decor', 'decor-planner', 'Trang trí gia tiên, cổng hoa, điều phối (demo)', 'shared', 28, 26, 22, 7, WEDDING_OFFSET - 3, 'demo-tracking-decor'],
    ['demo-budget-trap', 'trap-le-vat', 'Tráp lễ vật ăn hỏi 7 lễ (demo)', 'groom_family', 17, 16, 15, 9, AN_HOI_OFFSET - 2, 'demo-tracking-trap'],
    ['demo-budget-car', 'wedding-car', 'Xe hoa và xe đón khách (demo)', 'groom_family', 9, 8, 7, 2, 20, 'demo-tracking-car'],
    ['demo-budget-rings', 'rings-jewelry', 'Nhẫn cưới (demo)', 'couple', 34, 33, 26, 18, 40, 'demo-tracking-rings'],
    ['demo-budget-invitations', 'invitations', 'Thiệp giấy và thiệp online (demo)', 'couple', 7, 6, 0, 0, 41, null],
    ['demo-budget-flowers', 'flowers', 'Hoa cầm tay và hoa cài áo (demo)', 'bride_family', 6, 5, 4, 2, WEDDING_OFFSET - 1, null],
    ['demo-budget-cake', 'cake', 'Bánh cưới (demo)', 'bride_family', 5, 5, 0, 0, WEDDING_OFFSET - 5, null],
    ['demo-budget-mc', 'mc-band', 'MC và ban nhạc tiệc (demo)', 'groom_family', 13, 12, 10, 4, WEDDING_OFFSET - 7, 'demo-tracking-mc'],
    ['demo-budget-honeymoon', 'honeymoon', 'Trăng mật sau cưới (demo)', 'couple', 20, 18, 0, 0, WEDDING_OFFSET + 30, null],
  ];
  const million = (value: number) => value * 1_000_000;
  return rows.map(
    ([id, category, title, payer, estimated, quoted, signed, paid, dueOffset, trackingId]) => ({
      id,
      category,
      title,
      payer,
      estimated: million(estimated),
      quoted: million(quoted),
      signed: million(signed),
      paid: million(paid),
      owed: million(Math.max(0, signed - paid)),
      dueDate: dateAt(dueOffset),
      notes:
        signed === 0
          ? 'Đã có báo giá, chưa ký (demo).'
          : 'Khoản mẫu trong ngân sách demo.',
      vendorTrackingId: trackingId,
    }),
  );
}

function budgetTotals(items: BudgetItem[]): BudgetTotals {
  const sum = (pick: (item: BudgetItem) => number | null | undefined) =>
    items.reduce((total, item) => total + (pick(item) ?? 0), 0);
  return {
    estimated: sum((item) => item.estimated),
    quoted: sum((item) => item.quoted),
    signed: sum((item) => item.signed),
    paid: sum((item) => item.paid),
    owed: sum((item) => item.owed),
  };
}

function budgetResponse(items: BudgetItem[], project: WeddingProject): BudgetResponse {
  const byPayer: Record<string, BudgetTotals> = {};
  for (const payer of ['groom_family', 'bride_family', 'couple', 'shared']) {
    byPayer[payer] = budgetTotals(items.filter((item) => item.payer === payer));
  }
  const totals = budgetTotals(items);
  const overBudget =
    project.budgetTotal != null && (totals.estimated ?? 0) > project.budgetTotal;
  return {
    items: clone(items),
    totals,
    byPayer,
    budgetTotal: project.budgetTotal ?? null,
    overBudget,
    warning: overBudget
      ? 'Tổng dự toán demo đang vượt ngân sách dự kiến.'
      : null,
  };
}

// --- Seed: guests (86 households, 214 invited, 68 responded, 156 confirmed) --
// Households are split by their main reception: 42 households / 110 people
// at the bride-side reception (82 confirmed) and 44 / 104 at the groom-side
// reception (74 confirmed). 60 households attend, 8 declined, 18 pending.

const GUEST_SURNAMES = ['Nguyễn', 'Trần', 'Lê', 'Phạm', 'Hoàng', 'Vũ', 'Đặng', 'Bùi'];
const GUEST_MIDDLES = ['Văn', 'Thị', 'Đức', 'Thu', 'Quang', 'Ngọc', 'Hữu', 'Minh'];
const GUEST_GIVENS = [
  'An', 'Bình', 'Cường', 'Dung', 'Hà', 'Hùng', 'Lan', 'Linh',
  'Mai', 'Nam', 'Phúc', 'Quân', 'Sơn', 'Thảo', 'Trang', 'Tuấn',
];

function guestName(index: number): string {
  const surname = GUEST_SURNAMES[index % GUEST_SURNAMES.length];
  const middle = GUEST_MIDDLES[Math.floor(index / 3) % GUEST_MIDDLES.length];
  const given = GUEST_GIVENS[(index * 5 + 2) % GUEST_GIVENS.length];
  return `Gia đình ${surname} ${middle} ${given} (demo)`;
}

function seedHouseholds(): GuestHousehold[] {
  const groups: Array<{
    counts: number[];
    attending: number;
    declined: number;
    primaryEvent: string;
    sideOf: (index: number) => string;
  }> = [
    {
      counts: [
        ...Array<number>(4).fill(4),
        ...Array<number>(20).fill(3),
        ...Array<number>(16).fill(2),
        ...Array<number>(2).fill(1),
      ],
      attending: 31,
      declined: 4,
      primaryEvent: EVENT_IDS.tiecNhaGai,
      sideOf: (index) => ([1, 9, 17, 25].includes(index) ? 'both' : 'bride'),
    },
    {
      counts: [
        ...Array<number>(4).fill(4),
        ...Array<number>(16).fill(3),
        ...Array<number>(16).fill(2),
        ...Array<number>(8).fill(1),
      ],
      attending: 29,
      declined: 4,
      primaryEvent: EVENT_IDS.tiecNhaTrai,
      sideOf: () => 'groom',
    },
  ];
  const relations: Record<string, string[]> = {
    groom: ['Bác ruột nhà trai', 'Chú ruột nhà trai', 'Cô ruột nhà trai', 'Anh họ nhà trai', 'Bạn của Minh (demo)', 'Đồng nghiệp của Minh (demo)'],
    bride: ['Bác ruột nhà gái', 'Cô ruột nhà gái', 'Dì ruột nhà gái', 'Chị họ nhà gái', 'Bạn của Anh (demo)', 'Đồng nghiệp của Anh (demo)'],
    both: ['Bạn chung của cặp đôi (demo)', 'Hàng xóm thân thiết (demo)'],
  };
  const households: GuestHousehold[] = [];
  let index = 0;
  for (const group of groups) {
    group.counts.forEach((invitedCount, groupIndex) => {
      const side = group.sideOf(groupIndex);
      const status =
        groupIndex < group.attending
          ? 'attending'
          : groupIndex < group.attending + group.declined
            ? 'declined'
            : 'pending';
      // Eight attending households per reception confirmed one person
      // fewer than invited, landing on 82 + 74 = 156 confirmed people.
      const attendingCount =
        status === 'attending'
          ? invitedCount - (groupIndex < 8 ? 1 : 0)
          : 0;
      const children = invitedCount >= 3 && index % 4 === 0 ? 1 : 0;
      const vegetarianCount = index % 9 === 0 ? 1 : 0;
      const eventIds =
        side === 'groom'
          ? [EVENT_IDS.damNgo, EVENT_IDS.giaTien, EVENT_IDS.ruocDau, EVENT_IDS.tiecNhaTrai]
          : side === 'bride'
            ? [EVENT_IDS.damNgo, EVENT_IDS.anHoi, EVENT_IDS.tiecNhaGai]
            : [EVENT_IDS.damNgo, EVENT_IDS.anHoi, EVENT_IDS.giaTien, EVENT_IDS.tiecNhaGai, EVENT_IDS.tiecNhaTrai, EVENT_IDS.laiMat];
      households.push({
        id: `demo-household-${String(index + 1).padStart(3, '0')}`,
        name: guestName(index),
        side,
        relation: relations[side]![index % relations[side]!.length],
        priority: index % 5 === 0 ? 'must' : index % 5 === 4 ? 'optional' : 'should',
        phone: index % 5 === 0 ? `0900 000 ${String(200 + index)} (demo)` : null,
        email: null,
        address: index % 3 === 0 ? 'Địa chỉ mẫu, Hà Nội (demo)' : null,
        invitedCount,
        plusOnes: 0,
        children,
        vegetarianCount,
        allergyNotes: index % 17 === 0 ? 'Dị ứng hải sản (ghi chú demo)' : null,
        eventIds,
        rsvps: [
          {
            eventId: group.primaryEvent,
            status,
            attendingCount,
            childrenCount: status === 'attending' ? children : 0,
            vegetarianCount: status === 'attending' ? vegetarianCount : 0,
            note:
              status === 'declined'
                ? 'Bận việc gia đình, gửi lời chúc (demo).'
                : null,
            respondedAt:
              status === 'pending'
                ? null
                : dateTimeAt(-2 - (index % 11), '20:00'),
          },
        ],
        notes: index % 13 === 0 ? 'Khách mẫu, cần ghế gần lối đi (demo).' : null,
      });
      index += 1;
    });
  }
  return households;
}

function guestSummary(households: GuestHousehold[]): GuestSummary {
  const bySide: Record<string, number> = {};
  for (const household of households) {
    const side = household.side ?? 'both';
    bySide[side] = (bySide[side] ?? 0) + 1;
  }
  return {
    households: households.length,
    invitedPeople: households.reduce(
      (total, household) => total + (household.invitedCount ?? 0),
      0,
    ),
    bySide,
    // People per event; the two receptions partition the shared facts
    // (110 + 104 invited, 82 + 74 = 156 confirmed).
    byEvent: [
      { eventId: EVENT_IDS.anHoi, invitedHouseholds: 42, invitedPeople: 104, attending: 78, declined: 8, pending: 18 },
      { eventId: EVENT_IDS.giaTien, invitedHouseholds: 46, invitedPeople: 112, attending: 84, declined: 10, pending: 18 },
      { eventId: EVENT_IDS.ruocDau, invitedHouseholds: 30, invitedPeople: 72, attending: 58, declined: 4, pending: 10 },
      { eventId: EVENT_IDS.tiecNhaGai, invitedHouseholds: 42, invitedPeople: 110, attending: 82, declined: 10, pending: 18 },
      { eventId: EVENT_IDS.tiecNhaTrai, invitedHouseholds: 44, invitedPeople: 104, attending: 74, declined: 12, pending: 18 },
      { eventId: EVENT_IDS.laiMat, invitedHouseholds: 24, invitedPeople: 58, attending: 40, declined: 6, pending: 12 },
    ],
  };
}

// --- Seed: table plans (2 plans, 18 tables) -----------------------------------

function buildTables(
  households: GuestHousehold[],
  tableCount: number,
  capacity: number,
  firstTableName: string,
): PlanTable[] {
  const tables: PlanTable[] = Array.from({ length: tableCount }, (_, index) => ({
    id: `demo-table-${index + 1}`,
    name: index === 0 ? firstTableName : `Bàn ${index + 1} (demo)`,
    capacity,
    x: index % 5,
    y: Math.floor(index / 5),
    householdIds: [],
  }));
  const peopleOf = (table: PlanTable) =>
    table.householdIds.reduce((total, id) => {
      const household = households.find((row) => row.id === id);
      return total + (household?.rsvps?.[0]?.attendingCount ?? household?.invitedCount ?? 1);
    }, 0);
  const attending = households
    .filter((household) => household.rsvps?.[0]?.status === 'attending')
    .sort(
      (a, b) =>
        (b.rsvps?.[0]?.attendingCount ?? 0) - (a.rsvps?.[0]?.attendingCount ?? 0),
    );
  for (const household of attending) {
    const target = [...tables].sort((a, b) => peopleOf(a) - peopleOf(b))[0]!;
    target.householdIds.push(household.id);
  }
  return tables;
}

function seedTablePlans(households: GuestHousehold[]): TablePlan[] {
  const brideSide = households.filter(
    (household) => household.rsvps?.[0]?.eventId === EVENT_IDS.tiecNhaGai,
  );
  const groomSide = households.filter(
    (household) => household.rsvps?.[0]?.eventId === EVENT_IDS.tiecNhaTrai,
  );
  return [
    {
      id: 'demo-table-plan-nha-gai',
      eventId: EVENT_IDS.tiecNhaGai,
      name: 'Sơ đồ tiệc nhà gái — dự kiến (demo)',
      scenario: 'expected',
      seatsPerTable: 10,
      tables: buildTables(brideSide, 10, 10, 'Bàn gia đình nhà gái (demo)'),
    },
    {
      id: 'demo-table-plan-nha-trai',
      eventId: EVENT_IDS.tiecNhaTrai,
      name: 'Sơ đồ tiệc nhà trai — chắc chắn (demo)',
      scenario: 'guaranteed',
      seatsPerTable: 10,
      tables: buildTables(groomSide, 8, 10, 'Bàn gia đình nhà trai (demo)'),
    },
  ];
}

// --- Seed: gift book (14 records, both sides) ---------------------------------

function seedGiftRecords(): GiftRecord[] {
  // [giver, side, kind, amount VND | null, description, received offset]
  const rows: Array<[string, string, string, number | null, string, number]> = [
    ['Bác cả nhà trai (demo)', 'groom', 'transfer', 10_000_000, 'Mừng cưới chuyển khoản trước (demo)', -9],
    ['Chú út nhà trai (demo)', 'groom', 'cash', 5_000_000, 'Phong bì mừng tại dạm ngõ (demo)', -21],
    ['Cô ba nhà trai (demo)', 'groom', 'cash', 3_000_000, 'Phong bì mừng (demo)', -5],
    ['Bà nội (demo)', 'groom', 'gold', null, '1 chỉ vàng 9999 (demo)', -21],
    ['Anh họ nhà trai (demo)', 'groom', 'transfer', 2_000_000, 'Mừng cưới chuyển khoản (demo)', -2],
    ['Bạn thân của Minh (demo)', 'groom', 'cash', 1_500_000, 'Phong bì mừng (demo)', -1],
    ['Đồng nghiệp của Minh (demo)', 'groom', 'gift', null, 'Bộ ấm trà quà tặng (demo)', -4],
    ['Bác cả nhà gái (demo)', 'bride', 'transfer', 10_000_000, 'Mừng cưới chuyển khoản trước (demo)', -8],
    ['Dì tư nhà gái (demo)', 'bride', 'cash', 5_000_000, 'Phong bì mừng tại dạm ngõ (demo)', -21],
    ['Cô hai nhà gái (demo)', 'bride', 'cash', 4_000_000, 'Phong bì mừng (demo)', -6],
    ['Bà ngoại (demo)', 'bride', 'gold', null, '1 chỉ vàng 9999 (demo)', -21],
    ['Chị họ nhà gái (demo)', 'bride', 'transfer', 3_000_000, 'Mừng cưới chuyển khoản (demo)', -3],
    ['Bạn thân của Anh (demo)', 'bride', 'cash', 1_500_000, 'Phong bì mừng (demo)', -1],
    ['Đồng nghiệp của Anh (demo)', 'bride', 'gift', null, 'Tranh thêu quà tặng (demo)', -4],
  ];
  return rows.map(([giverName, side, kind, amount, description, offset], index) => ({
    id: `demo-gift-${String(index + 1).padStart(2, '0')}`,
    householdId: `demo-household-${String((index * 6) % 86 + 1).padStart(3, '0')}`,
    giverName,
    side,
    kind,
    amount,
    description,
    eventId: offset === -21 ? EVENT_IDS.damNgo : EVENT_IDS.tiecNhaGai,
    receivedAt: dateTimeAt(offset, '10:00'),
    notes: 'Khoản mừng mẫu trong sổ demo.',
  }));
}

function giftBook(records: GiftRecord[]): GiftBookResponse {
  const cashBySide: Record<string, number> = {};
  let totalCash = 0;
  for (const record of records) {
    if ((record.kind === 'cash' || record.kind === 'transfer') && record.amount) {
      const side = record.side ?? 'both';
      cashBySide[side] = (cashBySide[side] ?? 0) + record.amount;
      totalCash += record.amount;
    }
  }
  return {
    records: clone(records),
    totals: { cashBySide, totalCash, count: records.length },
  };
}

// --- Seed: run of show ---------------------------------------------------------

function rosItems(
  eventKey: string,
  rows: Array<[string, string, string, string, number]>,
): RunOfShowItem[] {
  // [time, title, cue, owner, durationMinutes]
  return rows.map(([time, title, cue, ownerName, durationMinutes], index) => ({
    id: `demo-ros-${eventKey}-${index + 1}`,
    time,
    title,
    cue,
    ownerName,
    fallback: 'Ekip điều phối (demo) linh hoạt dời mốc tiếp theo.',
    durationMinutes,
    sortOrder: index,
  }));
}

function seedRunOfShow(): Record<string, RunOfShowItem[]> {
  const planner = 'Điều phối Mộc (demo)';
  const mc = 'MC Sông Hồng (demo)';
  return {
    [EVENT_IDS.damNgo]: rosItems('dam-ngo', [
      ['08:30', 'Nhà trai tập trung, kiểm tra lễ vật', 'Chuẩn bị trầu cau, trà rượu', 'Mẹ chú rể (demo)', 30],
      ['09:00', 'Đoàn nhà trai tới nhà gái', 'Giới thiệu hai họ', planner, 15],
      ['09:15', 'Trao lễ dạm ngõ', 'Đại diện nhà trai phát biểu', 'Bố cô dâu (demo)', 20],
      ['09:35', 'Hai nhà thống nhất ngày ăn hỏi, ngày cưới', 'Chốt giờ giấc và số tráp', planner, 25],
      ['10:00', 'Chụp ảnh hai gia đình', 'Ảnh tập thể trước cổng hoa', 'Studio Ánh Sáng (demo)', 15],
      ['10:15', 'Dùng trà, bánh và chào ra về', 'Hẹn ngày ăn hỏi', 'Mẹ chú rể (demo)', 30],
    ]),
    [EVENT_IDS.anHoi]: rosItems('an-hoi', [
      ['08:00', 'Đội bê tráp tập trung tại nhà trai', 'Đồng phục, kiểm tra 7 tráp', planner, 30],
      ['08:30', 'Đoàn nhà trai xuất phát', 'Xe dẫn đầu gắn hoa', planner, 30],
      ['09:00', 'Tới nhà gái, đội bê tráp xếp hàng', 'Nhạc đón khách nhẹ', mc, 10],
      ['09:10', 'Trao tráp và giới thiệu hai họ', 'Đại diện hai nhà phát biểu', mc, 20],
      ['09:30', 'Cô dâu ra chào hai họ', 'Chú rể tặng hoa', planner, 10],
      ['09:40', 'Lễ gia tiên tại nhà gái', 'Thắp hương, rót trà mời bố mẹ', 'Bố cô dâu (demo)', 20],
      ['10:00', 'Trao nhẫn đính hôn', 'Nhạc nền, chụp ảnh cận', mc, 10],
      ['10:10', 'Chụp ảnh gia đình hai bên', 'Theo danh sách đã chốt', 'Studio Ánh Sáng (demo)', 20],
      ['10:30', 'Mời khách dùng tiệc nhẹ', 'Bàn tiệc gia đình', planner, 45],
      ['11:15', 'Chia lễ, chào ra về', 'Chia tráp theo phong tục', 'Mẹ chú rể (demo)', 15],
    ]),
    [EVENT_IDS.giaTien]: rosItems('gia-tien', [
      ['04:30', 'Trang điểm cô dâu và hai mẹ', 'Makeup tại nhà gái', 'Makeup Ngọc Anh (demo)', 90],
      ['05:30', 'Ekip phóng sự tới, quay chi tiết lễ vật', 'Nhẫn, váy, thiệp, hoa', 'Studio Ánh Sáng (demo)', 30],
      ['06:00', 'Chú rể chuẩn bị, kiểm tra xe hoa', 'Hoa xe, phong bì lì xì', planner, 30],
      ['06:30', 'Đoàn nhà trai tập trung', 'Điểm danh họ hàng đi đón dâu', 'Mẹ chú rể (demo)', 30],
      ['07:00', 'Xuất phát sang nhà gái', 'Đúng giờ hoàng đạo', planner, 30],
      ['07:30', 'Tới nhà gái, trao lễ xin dâu', 'Đại diện hai nhà phát biểu', mc, 15],
      ['07:45', 'Cô dâu ra chào, chú rể tặng hoa', 'Chụp ảnh khoảnh khắc gặp nhau', planner, 10],
      ['07:55', 'Lễ gia tiên nhà gái', 'Thắp hương, mời trà bố mẹ vợ', 'Bố cô dâu (demo)', 20],
      ['08:15', 'Trao trang sức và của hồi môn', 'Mẹ cô dâu trao vòng, nhẫn', mc, 10],
      ['08:25', 'Chụp ảnh gia đình nhà gái', 'Ảnh tập thể sân nhà', 'Studio Ánh Sáng (demo)', 15],
      ['08:40', 'Xin dâu, đoàn rước dâu xuất phát', 'Cô dâu che ô, phù dâu đi kèm', planner, 10],
      ['09:10', 'Về tới nhà trai, lễ gia tiên nhà trai', 'Thắp hương, mời trà bố mẹ chồng', 'Mẹ chú rể (demo)', 20],
      ['09:30', 'Trao nhẫn cưới chính thức', 'Hai bên gia đình chứng kiến', mc, 10],
      ['09:40', 'Chụp ảnh, nghỉ ngơi trước tiệc', 'Thay váy tiệc, dặm makeup', planner, 50],
    ]),
    [EVENT_IDS.ruocDau]: rosItems('ruoc-dau', [
      ['08:30', 'Đoàn xe xếp hàng trước nhà gái', 'Xe hoa dẫn đầu', planner, 10],
      ['08:40', 'Cô dâu lên xe hoa', 'Phù dâu che ô, mang theo lễ vật', planner, 5],
      ['08:45', 'Đoàn rước dâu xuất phát', 'Lộ trình mẫu qua phố chính', 'Xe hoa Thành Công (demo)', 25],
      ['09:10', 'Tới nhà trai, đốt pháo giấy chào đón', 'Họ hàng xếp hàng đón dâu', mc, 5],
      ['09:15', 'Dâu mới vào nhà, chào họ hàng', 'Giới thiệu dâu mới', 'Mẹ chú rể (demo)', 10],
      ['09:25', 'Lễ gia tiên nhà trai', 'Thắp hương tổ tiên', planner, 20],
      ['09:45', 'Mời trà bố mẹ chồng', 'Trao quà hai bên', mc, 10],
      ['09:55', 'Chụp ảnh trước nhà trai', 'Ảnh đoàn rước dâu', 'Studio Ánh Sáng (demo)', 15],
    ]),
    [EVENT_IDS.tiecNhaGai]: rosItems('tiec-nha-gai', [
      ['10:00', 'Ekip nhà hàng hoàn thiện sảnh', 'Bàn ghế, hoa tươi, màn hình LED', vendorName('demo-org-venue'), 30],
      ['10:30', 'Đón khách, check-in thiệp online', 'Bàn đón khách, sổ ký tên', 'Chị gái cô dâu (demo)', 30],
      ['11:00', 'MC khai tiệc, giới thiệu hai họ', 'Nhạc mở màn', mc, 10],
      ['11:10', 'Cặp đôi tiến vào sảnh', 'Hiệu ứng khói lạnh (demo)', planner, 5],
      ['11:15', 'Đại diện hai nhà phát biểu', 'Bố cô dâu, mẹ chú rể', mc, 10],
      ['11:25', 'Cắt bánh cưới, rót rượu tháp', 'Chụp ảnh, quay cận', mc, 10],
      ['11:35', 'Khai tiệc, phục vụ món 1–4', 'Ban nhạc biểu diễn nhẹ', vendorName('demo-org-venue'), 35],
      ['12:10', 'Cặp đôi thay trang phục, đi chào bàn', 'Chào lần lượt 10 bàn', planner, 30],
      ['12:40', 'Phục vụ món 5–8 và tráng miệng', 'MC giao lưu, bốc thăm may mắn', mc, 30],
      ['13:10', 'Tung hoa cưới', 'Bạn bè chưa lập gia đình lên sân khấu', mc, 10],
      ['13:20', 'Chụp ảnh lưu niệm với khách', 'Theo từng nhóm bàn', 'Studio Ánh Sáng (demo)', 20],
      ['13:40', 'MC cảm ơn, tiễn khách', 'Tặng quà cảm ơn tại cửa', mc, 10],
      ['13:50', 'Thanh toán phần còn lại với nhà hàng', 'Đối chiếu số bàn thực tế', GROOM, 20],
      ['14:10', 'Thu dọn, kiểm tra đồ cá nhân', 'Nhẫn, phong bì, sổ tiền mừng', planner, 20],
    ]),
    [EVENT_IDS.tiecNhaTrai]: rosItems('tiec-nha-trai', [
      ['10:30', 'Đón khách nhà trai', 'Bàn đón khách, check-in', 'Mẹ chú rể (demo)', 30],
      ['11:00', 'MC khai tiệc', 'Giới thiệu hai họ', mc, 10],
      ['11:10', 'Cặp đôi tiến vào, cắt bánh', 'Nhạc cưới truyền thống', planner, 10],
      ['11:20', 'Đại diện nhà trai phát biểu', 'Cảm ơn họ hàng, bạn bè', mc, 10],
      ['11:30', 'Khai tiệc', 'Phục vụ món chính', vendorName('demo-org-venue'), 40],
      ['12:10', 'Đi chào bàn', 'Chào 8 bàn khách nhà trai', planner, 30],
      ['12:40', 'Giao lưu văn nghệ gia đình', 'Hát tặng cặp đôi', mc, 30],
      ['13:10', 'Chụp ảnh lưu niệm', 'Ảnh đại gia đình', 'Studio Ánh Sáng (demo)', 20],
      ['13:30', 'Tiễn khách, cảm ơn', 'Quà cảm ơn tại cửa', mc, 15],
      ['13:45', 'Tổng kết sổ tiền mừng nhà trai', 'Đối chiếu phong bì', GROOM, 30],
    ]),
    [EVENT_IDS.laiMat]: rosItems('lai-mat', [
      ['09:30', 'Cặp đôi chuẩn bị lễ lại mặt', 'Hoa quả, bánh kẹo biếu nhà gái', BRIDE, 30],
      ['10:00', 'Về thăm nhà gái', 'Chào bố mẹ vợ', GROOM, 15],
      ['10:15', 'Dùng bữa cơm thân mật', 'Kể chuyện tuần đầu sau cưới', 'Bố cô dâu (demo)', 60],
      ['11:15', 'Chụp ảnh gia đình', 'Ảnh tại sân nhà gái', 'Chị gái cô dâu (demo)', 15],
      ['11:30', 'Chào ra về', 'Hẹn bữa cơm cuối tuần', BRIDE, 15],
    ]),
  };
}

// --- Seed: documents, moodboard ------------------------------------------------

function seedDocuments(): ProjectDocument[] {
  const rows: Array<[string, string, string, number, string]> = [
    ['CCCD của chú rể (bản sao demo)', 'paperwork', 'done', -20, 'Đã chuẩn bị bản sao công chứng (demo).'],
    ['CCCD của cô dâu (bản sao demo)', 'paperwork', 'done', -20, 'Đã chuẩn bị bản sao công chứng (demo).'],
    ['Giấy xác nhận tình trạng hôn nhân (demo)', 'paperwork', 'ready', 36, 'Nộp cùng hồ sơ đăng ký kết hôn.'],
    ['Hợp đồng nhà hàng tiệc nhà gái (demo)', 'contract', 'done', -35, 'Đã ký, cọc 50% (demo).'],
    ['Hợp đồng studio ảnh cưới (demo)', 'contract', 'done', -30, 'Đã ký, cọc 50% (demo).'],
    ['Báo giá xe hoa (demo)', 'quote', 'ready', 19, 'Chờ ký hợp đồng chính thức.'],
    ['Hoá đơn đặt cọc trang trí gia tiên (demo)', 'invoice', 'ready', 60, 'Giữ để đối chiếu thanh toán đợt cuối.'],
    ['Danh sách lễ vật ăn hỏi (demo)', 'other', 'todo', AN_HOI_OFFSET - 5, 'Chốt số lượng tráp với nhà gái.'],
  ];
  return rows.map(([title, kind, status, dueOffset, notes], index) => ({
    id: `demo-document-${index + 1}`,
    title,
    kind,
    status,
    mediaId: null,
    url: null,
    notes,
    dueDate: dateAt(dueOffset),
  }));
}

function seedMoodboard(): MoodboardItem[] {
  const rows: Array<[string, string, string | null, string | null, string]> = [
    ['color', 'Đỏ đô chủ đạo (demo)', '#9f1239', 'Màu áo dài ăn hỏi và cổng hoa.', BRIDE],
    ['color', 'Kem ấm (demo)', '#fff7ed', 'Màu khăn bàn và thiệp mời.', BRIDE],
    ['color', 'Hồng phấn (demo)', '#f9a8d4', 'Hoa cầm tay và hoa bàn tiệc.', 'Chị gái cô dâu (demo)'],
    ['color', 'Xanh lá sage (demo)', '#84a98c', 'Lá phụ trong hoa trang trí.', GROOM],
    ['note', 'Phong cách tổng thể (demo)', null, 'Truyền thống miền Bắc pha hiện đại tối giản, nhiều hoa tươi tông đỏ — kem.', BRIDE],
    ['note', 'Âm nhạc tiệc (demo)', null, 'Nhạc nhẹ lúc đón khách, ban nhạc sống khi khai tiệc, tránh nhạc quá to lúc chào bàn.', GROOM],
    ['decision', 'Chốt tông màu hai nhà (demo)', null, 'Nhà gái đỏ đô — kem, nhà trai xanh sage — kem để phân biệt ảnh hai tiệc.', BRIDE],
    ['decision', 'Chốt kiểu váy tiệc (demo)', null, 'Váy chữ A tay lỡ cho tiệc nhà gái, áo dài cách tân cho tiệc nhà trai.', BRIDE],
  ];
  return rows.map(([kind, title, colorHex, note, createdByName], index) => ({
    id: `demo-moodboard-${index + 1}`,
    kind,
    title,
    imageUrl: null,
    colorHex,
    note,
    createdByName,
  }));
}

// --- Seed: website, wishes, photos, invitation links, check-ins ----------------

function seedWebsite(): WeddingWebsite {
  return {
    slug: DEMO_WEDDING_SLUG,
    template: 'floral',
    published: true,
    privacy: 'public',
    headline: 'Minh & Anh sắp cưới — trang mẫu demo, không phải cặp đôi thật.',
    loveStory:
      'Câu chuyện mẫu trong bản demo: Minh và Anh quen nhau qua bạn chung, cùng hai gia đình chuẩn bị lễ ăn hỏi và tiệc cưới. Mọi tên, ngày và địa điểm trên trang này đều là dữ liệu demo.',
    albumUrls: [],
    weddingParty: [
      { name: 'Phù dâu (demo)', role: 'Phù dâu', side: 'bride', photoUrl: null },
      { name: 'Phù rể (demo)', role: 'Phù rể', side: 'groom', photoUrl: null },
      { name: 'Chị gái cô dâu (demo)', role: 'Điều phối khách nhà gái', side: 'bride', photoUrl: null },
      { name: 'Bạn thân chú rể (demo)', role: 'Điều phối khách nhà trai', side: 'groom', photoUrl: null },
    ],
    dressCode: 'Trang phục lịch sự, tông đỏ đô / kem / pastel (demo)',
    faqs: [
      { question: 'Đây có phải trang cưới thật không?', answer: 'Không. Đây là trang mẫu trong bản demo để xem trước giao diện.' },
      { question: 'Khách nên đến trước giờ tiệc bao lâu?', answer: 'Khoảng 30 phút để check-in và chụp ảnh lưu niệm (thông tin demo).' },
      { question: 'Có chỗ gửi xe tại sảnh tiệc không?', answer: 'Sảnh mẫu có bãi gửi xe cho khách mời (thông tin demo).' },
    ],
    saveTheDateText: `Save the date — ${dateAt(WEDDING_OFFSET)} (demo)`,
    giftQr: {
      enabled: false,
      bankName: null,
      accountName: null,
      accountNumber: null,
      qrImageUrl: null,
      note: 'Bản demo không hiển thị mã QR hay số tài khoản thật.',
    },
  };
}

function seedWishes(): WeddingWish[] {
  const rows: Array<[string, string, string, number]> = [
    ['Bạn thân của Anh (demo)', 'Chúc hai bạn trăm năm hạnh phúc, sớm có tin vui nhé! (lời chúc demo)', 'approved', -6],
    ['Đồng nghiệp của Minh (demo)', 'Chúc mừng Minh & Anh, hẹn gặp ở tiệc nhà trai! (lời chúc demo)', 'approved', -5],
    ['Cô ba nhà trai (demo)', 'Chúc hai cháu đầu bạc răng long, gia đình luôn ấm êm. (lời chúc demo)', 'approved', -4],
    ['Bạn học của Anh (demo)', 'Mãi hạnh phúc như ngày đầu nhé hai bạn! (lời chúc demo)', 'approved', -2],
    ['Khách mời (demo)', 'Chúc cặp đôi mọi điều tốt lành. (lời chúc demo chờ duyệt)', 'pending', -1],
    ['Người gửi ẩn danh (demo)', 'Nội dung mẫu đã bị ẩn trong bản demo.', 'hidden', -3],
  ];
  return rows.map(([name, message, status, offset], index) => ({
    id: `demo-wish-${index + 1}`,
    name,
    message,
    status,
    createdAt: dateTimeAt(offset, '20:30'),
  }));
}

function demoPhotoDataUri(label: string, from: string, to: string): string {
  const svg =
    `<svg xmlns="http://www.w3.org/2000/svg" width="640" height="420">` +
    `<defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1">` +
    `<stop offset="0" stop-color="${from}"/><stop offset="1" stop-color="${to}"/>` +
    `</linearGradient></defs><rect width="640" height="420" fill="url(#g)"/>` +
    `<text x="50%" y="52%" font-family="sans-serif" font-size="30" fill="#ffffff" text-anchor="middle">${label}</text></svg>`;
  return `data:image/svg+xml;utf8,${encodeURIComponent(svg)}`;
}

function seedGuestPhotos(): GuestPhoto[] {
  const rows: Array<[string, string, string, string, string, number]> = [
    ['Bạn thân của Anh (demo)', 'Ảnh mẫu lễ dạm ngõ (demo)', 'approved', '#9f1239', '#f9a8d4', -21],
    ['Chị gái cô dâu (demo)', 'Ảnh mẫu thử váy cưới (demo)', 'approved', '#be185d', '#fbcfe8', -14],
    ['Bạn thân của Minh (demo)', 'Ảnh mẫu họp hai nhà (demo)', 'approved', '#166534', '#bbf7d0', -3],
    ['Khách mời (demo)', 'Ảnh mẫu chờ duyệt (demo)', 'pending', '#92400e', '#fde68a', -1],
  ];
  return rows.map(([name, caption, status, from, to, offset], index) => ({
    id: `demo-guest-photo-${index + 1}`,
    name,
    imageUrl: demoPhotoDataUri('Ảnh demo', from, to),
    caption,
    status,
    createdAt: dateTimeAt(offset, '21:00'),
  }));
}

function seedInvitationLinks(households: GuestHousehold[]): InvitationLink[] {
  return households.slice(0, 6).map((household, index) => ({
    id: `demo-invitation-link-${index + 1}`,
    householdId: household.id,
    householdName: household.name,
    token: `demo-invite-${String(index + 1).padStart(3, '0')}`,
    path: `/thiep/demo-invite-${String(index + 1).padStart(3, '0')}`,
    createdAt: dateTimeAt(-7 + index, '09:00'),
    revokedAt: index === 5 ? dateTimeAt(-1, '09:00') : null,
    lastViewedAt: index < 4 ? dateTimeAt(-2, '20:00') : null,
  }));
}

function seedCheckIns(households: GuestHousehold[]): GuestCheckIn[] {
  // The dạm ngõ already happened, so its arrival list is filled in;
  // future ceremonies start empty for the demo check-in flow.
  return households
    .filter((household) => household.side !== 'groom')
    .slice(0, 8)
    .map((household, index) => ({
      id: `demo-check-in-${index + 1}`,
      householdId: household.id,
      householdName: household.name,
      eventId: EVENT_IDS.damNgo,
      method: index % 3 === 0 ? 'qr' : 'manual',
      arrivedCount: household.invitedCount ?? 1,
      clientId: `demo-client-${index + 1}`,
      checkedInAt: dateTimeAt(-21, `08:${String(40 + index * 2).padStart(2, '0')}`),
      duplicate: false,
    }));
}

// --- Seed: notifications (6, 3 unread) ------------------------------------------

function seedNotifications(): AppNotification[] {
  const rows: Array<[string, string, string, string, number]> = [
    // eventType, title, body, status, hours ago
    ['quote_received', 'Có báo giá mới (demo)', `${vendorName('demo-org-venue')} đã gửi báo giá cho tiệc nhà gái. Mở mục Yêu cầu báo giá để so sánh.`, 'sent', 5],
    ['hold_expiring', 'Lịch giữ makeup sắp hết hạn (demo)', `${vendorName('demo-org-makeup')} đang giữ lịch ngày cưới; hãy chuyển cọc để xác nhận.`, 'sent', 26],
    ['rsvp_milestone', '68/86 hộ đã phản hồi RSVP (demo)', 'Đã có 156 người xác nhận tham dự hai tiệc. Còn 18 hộ chưa phản hồi.', 'sent', 50],
    ['checklist_due', 'Việc sắp đến hạn (demo)', '“Xác nhận lại số bàn dự kiến với nhà hàng” đến hạn trong 3 ngày.', 'read', 74],
    ['payment_due', 'Khoản thanh toán sắp đến hạn (demo)', 'Đợt 2 cho studio ảnh cưới đến hạn trong 9 ngày (demo).', 'read', 98],
    ['wish_pending', 'Có lời chúc chờ duyệt (demo)', 'Một lời chúc mới trên trang cưới đang chờ bạn duyệt.', 'read', 122],
  ];
  return rows.map(([eventType, title, body, status, hoursAgo], index) => ({
    id: `demo-notification-${index + 1}`,
    userId: MEMBER_IDS.minh,
    organizationId: null,
    channel: 'in_app',
    eventType,
    title,
    body,
    status,
    createdAt: hoursFromNow(-hoursAgo),
    sentAt: hoursFromNow(-hoursAgo),
  }));
}

// --- Seed: favorites (4 vendors) -------------------------------------------------

function seedFavorites(): Favorite[] {
  const notes: Record<string, string> = {
    'demo-org-studio': 'Phong cách tự nhiên, ekip đi tỉnh được (ghi chú demo).',
    'demo-org-venue': 'Sảnh 12 bàn, thực đơn 8 món (ghi chú demo).',
    'demo-org-makeup': 'Có thử makeup trước ngày cưới (ghi chú demo).',
    'demo-org-dress': 'Áo dài ăn hỏi đỏ đô hợp tông màu (ghi chú demo).',
  };
  return demoVendors.slice(0, 4).map((vendor, index) => ({
    id: `demo-favorite-${index + 1}`,
    vendorOrganizationId: vendor.organizationId,
    note: notes[vendor.organizationId] ?? 'Nhà cung cấp mẫu (demo).',
    createdAt: dateTimeAt(-15 + index * 2, '20:00'),
    vendor: clone(vendor),
  }));
}

// --- Seed: quote requests (3 RFQs with comparable quotes) ------------------------

interface DemoQuoteRequest {
  request: QuoteRequest;
  leads: QuoteLead[];
  quotes: Quote[];
}

function quoteRow(
  id: string,
  leadId: string,
  organizationId: string | null,
  name: string,
  lineItems: Array<[string, number, number]>,
  vatIncluded: boolean,
  validOffset: number,
  terms: string,
  excludes: string[],
): Quote {
  const items = lineItems.map(([label, quantity, unitPriceVnd]) => ({
    label,
    quantity,
    unitPriceVnd,
    amountVnd: quantity * unitPriceVnd,
  }));
  const subtotalVnd = items.reduce((total, item) => total + item.amountVnd, 0);
  const vatAmountVnd = vatIncluded ? Math.round(subtotalVnd / 11) : Math.round(subtotalVnd * 0.1);
  return {
    id,
    leadId,
    organizationId,
    vendorName: name,
    version: 1,
    status: 'sent',
    validUntil: dateAt(validOffset),
    lineItems: items,
    subtotalVnd,
    vatIncluded,
    vatRatePercent: 10,
    vatAmountVnd,
    totalVnd: vatIncluded ? subtotalVnd : subtotalVnd + vatAmountVnd,
    terms,
    excludes,
    createdAt: dateTimeAt(-6, '10:00'),
  };
}

function seedQuoteRequests(): DemoQuoteRequest[] {
  const venueQuotes = [
    quoteRow(
      'demo-quote-venue-1', 'demo-lead-venue-1', 'demo-org-venue',
      vendorName('demo-org-venue'),
      [['Thực đơn 8 món (demo)', 12, 9_500_000], ['Sảnh, âm thanh, ánh sáng (demo)', 1, 12_000_000], ['Bánh cưới và rượu tháp (demo)', 1, 4_000_000]],
      true, 21,
      'Cọc 50% khi ký, phần còn lại trước ngày tiệc 15 ngày. Đổi lịch miễn phí trước 30 ngày (điều khoản demo).',
      ['Đồ uống có cồn ngoài gói', 'Hoa tươi trang trí bàn'],
    ),
    quoteRow(
      'demo-quote-venue-2', 'demo-lead-venue-2', 'demo-org-venue-2',
      'Nhà hàng Sen Vàng (demo)',
      [['Thực đơn 8 món (demo)', 12, 10_000_000], ['Sảnh và âm thanh cơ bản (demo)', 1, 10_000_000]],
      false, 14,
      'Cọc 30% khi ký, thanh toán đủ trước ngày tiệc 7 ngày (điều khoản demo).',
      ['Bánh cưới', 'Màn hình LED'],
    ),
  ];
  const studioQuotes = [
    quoteRow(
      'demo-quote-studio-1', 'demo-lead-studio-1', 'demo-org-studio',
      vendorName('demo-org-studio'),
      [['Chụp ngoại cảnh + album 30 trang (demo)', 1, 13_000_000], ['Phóng sự ngày cưới (demo)', 1, 9_000_000]],
      true, 30,
      'Cọc 50%, bàn giao file gốc đã chỉnh màu sau 14 ngày (điều khoản demo).',
      ['Chi phí di chuyển ngoài Hà Nội', 'In ấn phát sinh'],
    ),
    quoteRow(
      'demo-quote-studio-2', 'demo-lead-studio-2', 'demo-org-studio-2',
      'Studio Bình Minh (demo)',
      [['Chụp studio + album 25 trang (demo)', 1, 11_500_000], ['Phóng sự ngày cưới (demo)', 1, 10_500_000]],
      true, 18,
      'Cọc 40%, đổi lịch chụp miễn phí 1 lần (điều khoản demo).',
      ['Trang phục chụp ngoại cảnh'],
    ),
  ];
  const makeupQuotes = [
    quoteRow(
      'demo-quote-makeup-1', 'demo-lead-makeup-1', 'demo-org-makeup',
      vendorName('demo-org-makeup'),
      [['Trang điểm cô dâu ngày cưới (demo)', 1, 4_500_000], ['Trang điểm hai mẹ (demo)', 2, 1_500_000], ['Thử makeup trước cưới (demo)', 1, 1_500_000]],
      true, 12,
      'Giữ lịch 48 giờ, cọc 30% để xác nhận (điều khoản demo).',
      ['Di chuyển ngoài nội thành'],
    ),
  ];
  const make = (
    request: QuoteRequest,
    leads: Array<[string, string | null, string, string]>,
    quotes: Quote[],
  ): DemoQuoteRequest => ({
    request,
    leads: leads.map(([id, organizationId, name, status]) => ({
      id,
      organizationId,
      vendorName: name,
      status,
      createdAt: request.createdAt,
      respondedAt: status === 'quoted' ? dateTimeAt(-6, '10:00') : null,
      quoteRequestId: request.id,
      category: request.category,
      eventDate: request.eventDate,
      province: request.province,
      venue: request.venue,
      guestCount: request.guestCount,
      budgetMinVnd: request.budgetMinVnd,
      budgetMaxVnd: request.budgetMaxVnd,
      needs: request.needs,
      coupleName: `${GROOM} & ${BRIDE}`,
      sharePhone: false,
      phone: null,
    })),
    quotes,
  });
  return [
    make(
      {
        id: 'demo-quote-request-venue',
        weddingProjectId: PROJECT_ID,
        category: 'venue',
        eventDate: dateAt(WEDDING_OFFSET),
        province: 'ha-noi',
        venue: 'Sảnh tiệc khu vực Hà Nội (demo)',
        guestCount: 110,
        budgetMinVnd: 120_000_000,
        budgetMaxVnd: 150_000_000,
        needs: 'Tiệc nhà gái 12 bàn, thực đơn 8 món, đón khách 10:30 (yêu cầu demo).',
        sharePhone: false,
        coupleName: `${GROOM} & ${BRIDE}`,
        phone: null,
        status: 'quoted',
        createdAt: dateTimeAt(-9, '20:00'),
      },
      [
        ['demo-lead-venue-1', 'demo-org-venue', vendorName('demo-org-venue'), 'quoted'],
        ['demo-lead-venue-2', 'demo-org-venue-2', 'Nhà hàng Sen Vàng (demo)', 'quoted'],
      ],
      venueQuotes,
    ),
    make(
      {
        id: 'demo-quote-request-studio',
        weddingProjectId: PROJECT_ID,
        category: 'studio',
        eventDate: dateAt(WEDDING_OFFSET),
        province: 'ha-noi',
        venue: 'Hà Nội và lân cận (demo)',
        guestCount: 214,
        budgetMinVnd: 20_000_000,
        budgetMaxVnd: 30_000_000,
        needs: 'Chụp ngoại cảnh trước cưới và phóng sự ngày cưới (yêu cầu demo).',
        sharePhone: false,
        coupleName: `${GROOM} & ${BRIDE}`,
        phone: null,
        status: 'quoted',
        createdAt: dateTimeAt(-12, '20:00'),
      },
      [
        ['demo-lead-studio-1', 'demo-org-studio', vendorName('demo-org-studio'), 'quoted'],
        ['demo-lead-studio-2', 'demo-org-studio-2', 'Studio Bình Minh (demo)', 'quoted'],
      ],
      studioQuotes,
    ),
    make(
      {
        id: 'demo-quote-request-makeup',
        weddingProjectId: PROJECT_ID,
        category: 'makeup',
        eventDate: dateAt(WEDDING_OFFSET),
        province: 'ha-noi',
        venue: 'Trang điểm tại nhà gái (demo)',
        guestCount: 3,
        budgetMinVnd: 8_000_000,
        budgetMaxVnd: 12_000_000,
        needs: 'Trang điểm cô dâu và hai mẹ, có buổi thử trước (yêu cầu demo).',
        sharePhone: false,
        coupleName: `${GROOM} & ${BRIDE}`,
        phone: null,
        status: 'responded',
        createdAt: dateTimeAt(-7, '20:00'),
      },
      [
        ['demo-lead-makeup-1', 'demo-org-makeup', vendorName('demo-org-makeup'), 'quoted'],
        ['demo-lead-makeup-2', 'demo-org-makeup-2', 'Makeup Hương Giang (demo)', 'seen'],
      ],
      makeupQuotes,
    ),
  ];
}

// --- Seed: message threads --------------------------------------------------------

interface DemoThread {
  thread: MessageThread;
  messages: ThreadMessage[];
}

function seedThreads(): DemoThread[] {
  const rows: Array<{
    id: string;
    leadId: string;
    vendor: string;
    unread: number;
    messages: Array<[string, boolean, number]>;
  }> = [
    {
      id: 'demo-thread-venue',
      leadId: 'demo-lead-venue-1',
      vendor: vendorName('demo-org-venue'),
      unread: 1,
      messages: [
        ['Chào bạn, sảnh mẫu còn trống ngày cưới của hai bạn. Mình đã gửi báo giá chi tiết (tin nhắn demo).', false, -6],
        ['Cảm ơn bạn, thực đơn 8 món có đổi được món tráng miệng không ạ? (tin nhắn demo)', true, -5],
        ['Được bạn nhé, bên mình đổi miễn phí 1 món trong thực đơn mẫu. (tin nhắn demo)', false, -1],
      ],
    },
    {
      id: 'demo-thread-studio',
      leadId: 'demo-lead-studio-1',
      vendor: vendorName('demo-org-studio'),
      unread: 0,
      messages: [
        ['Ekip mẫu xác nhận lịch chụp ngoại cảnh, hai bạn chuẩn bị 2 bộ trang phục nhé. (tin nhắn demo)', false, -4],
        ['Dạ vâng, mình sẽ mang thêm áo dài đỏ đô ạ. (tin nhắn demo)', true, -4],
      ],
    },
    {
      id: 'demo-thread-makeup',
      leadId: 'demo-lead-makeup-1',
      vendor: vendorName('demo-org-makeup'),
      unread: 2,
      messages: [
        ['Mình đang giữ lịch ngày cưới cho bạn trong 48 giờ (tin nhắn demo).', false, -2],
        ['Bạn chuyển cọc 30% để mình chốt lịch và xếp buổi thử makeup nhé. (tin nhắn demo)', false, -1],
      ],
    },
  ];
  return rows.map((row) => ({
    thread: {
      id: row.id,
      leadId: row.leadId,
      vendorName: row.vendor,
      coupleName: `${GROOM} & ${BRIDE}`,
      lastMessageAt: dateTimeAt(row.messages[row.messages.length - 1]![2], '20:00'),
      lastMessagePreview: row.messages[row.messages.length - 1]![0],
      unreadCount: row.unread,
    },
    messages: row.messages.map(([body, mine, offset], index) => ({
      id: `${row.id}-message-${index + 1}`,
      body,
      senderName: mine ? BRIDE : row.vendor,
      senderUserId: mine ? MEMBER_IDS.anh : null,
      mine,
      isMine: mine,
      createdAt: dateTimeAt(offset, '20:00'),
    })),
  }));
}

// --- Seed: bookings (4), holds, contracts, payment schedules -------------------
// Studio confirmed with deposit paid, venue confirmed, makeup held,
// car still at quote stage. Money goes straight to the vendor (demo).

interface DemoBooking {
  detail: BookingDetail;
  schedule: Receivable[];
  contract: BookingContract | null;
}

function receivable(
  id: string,
  bookingId: string,
  kind: string,
  label: string,
  amountVnd: number,
  paidVnd: number,
  dueOffset: number,
  vendor: string,
): Receivable {
  return {
    id,
    bookingId,
    kind,
    label,
    amountVnd,
    paidVnd,
    status: paidVnd >= amountVnd ? 'paid' : paidVnd > 0 ? 'partially_paid' : 'pending',
    dueAt: dateTimeAt(dueOffset, '17:00'),
    reconciliationCode: `DEMO-${id.replace('demo-receivable-', '').toUpperCase()}`,
    vendorName: vendor,
  };
}

function seedBookings(): DemoBooking[] {
  const studio = vendorName('demo-org-studio');
  const venue = vendorName('demo-org-venue');
  const makeup = vendorName('demo-org-makeup');
  const car = 'Xe hoa Thành Công (demo)';
  const contractBody = (vendor: string, service: string) =>
    [
      `HỢP ĐỒNG DỊCH VỤ CƯỚI (BẢN DEMO — không có giá trị pháp lý)`,
      `Bên cung cấp: ${vendor}. Bên đặt dịch vụ: ${GROOM} & ${BRIDE}.`,
      `Dịch vụ: ${service}.`,
      'Thanh toán chuyển khoản thẳng cho nhà cung cấp theo lịch thanh toán kèm theo; nền tảng không giữ tiền.',
      'Điều khoản đổi lịch/huỷ trong bản demo chỉ để minh hoạ giao diện.',
    ].join('\n\n');
  const rows: DemoBooking[] = [
    {
      detail: {
        id: 'demo-booking-studio',
        organizationId: 'demo-org-studio',
        vendorName: studio,
        weddingProjectId: PROJECT_ID,
        quoteId: 'demo-quote-studio-1',
        status: 'confirmed',
        startsAt: dateTimeAt(18, '08:00'),
        endsAt: dateTimeAt(18, '17:00'),
        totalVnd: 22_000_000,
        paidVnd: 11_000_000,
        location: 'Studio và ngoại cảnh Hà Nội (địa điểm mẫu)',
        createdAt: dateTimeAt(-28, '20:00'),
        items: [
          { id: 'demo-booking-studio-item-1', name: 'Chụp ngoại cảnh + album 30 trang (demo)', quantity: 1, unitPriceVnd: 13_000_000, startsAt: dateTimeAt(18, '08:00'), endsAt: dateTimeAt(18, '17:00'), location: 'Ngoại cảnh mẫu, Hà Nội' },
          { id: 'demo-booking-studio-item-2', name: 'Phóng sự ngày cưới (demo)', quantity: 1, unitPriceVnd: 9_000_000, startsAt: dateTimeAt(WEDDING_OFFSET, '05:30'), endsAt: dateTimeAt(WEDDING_OFFSET, '14:00'), location: 'Nhà gái và sảnh tiệc (demo)' },
        ],
        history: [
          { from: 'inquiry', to: 'deposit_pending', at: dateTimeAt(-29, '20:00'), by: BRIDE, reason: 'Chấp nhận báo giá demo' },
          { from: 'deposit_pending', to: 'confirmed', at: dateTimeAt(-28, '20:00'), by: studio, reason: 'Đã nhận cọc 50% (demo)' },
        ],
        paymentsSummary: { totalVnd: 22_000_000, paidVnd: 11_000_000, remainingVnd: 11_000_000 },
        contract: { id: 'demo-contract-studio', status: 'fully_signed', version: 1 },
        holdExpiresAt: null,
        holdId: null,
        onsiteExtras: [],
      },
      schedule: [
        receivable('demo-receivable-studio-deposit', 'demo-booking-studio', 'deposit', 'Đặt cọc 50% (demo)', 11_000_000, 11_000_000, -28, studio),
        receivable('demo-receivable-studio-remaining', 'demo-booking-studio', 'remaining', 'Phần còn lại trước ngày chụp (demo)', 11_000_000, 0, 17, studio),
      ],
      contract: {
        id: 'demo-contract-studio',
        version: 1,
        body: contractBody(studio, 'chụp ảnh cưới ngoại cảnh, album và phóng sự ngày cưới'),
        bodyHash: 'demo-hash-studio',
        status: 'fully_signed',
        signatures: [
          { signerName: BRIDE, role: 'couple', signedAt: dateTimeAt(-28, '19:00') },
          { signerName: `Đại diện ${studio}`, role: 'vendor', signedAt: dateTimeAt(-28, '19:30') },
        ],
      },
    },
    {
      detail: {
        id: 'demo-booking-venue',
        organizationId: 'demo-org-venue',
        vendorName: venue,
        weddingProjectId: PROJECT_ID,
        quoteId: 'demo-quote-venue-1',
        status: 'confirmed',
        startsAt: dateTimeAt(WEDDING_OFFSET, '10:30'),
        endsAt: dateTimeAt(WEDDING_OFFSET, '14:00'),
        totalVnd: 130_000_000,
        paidVnd: 65_000_000,
        location: 'Sảnh tiệc mẫu, Quận 7 (địa điểm demo)',
        createdAt: dateTimeAt(-35, '20:00'),
        items: [
          { id: 'demo-booking-venue-item-1', name: 'Thực đơn 8 món cho 12 bàn (demo)', quantity: 12, unitPriceVnd: 9_500_000, startsAt: dateTimeAt(WEDDING_OFFSET, '11:00'), endsAt: dateTimeAt(WEDDING_OFFSET, '14:00'), location: 'Sảnh mẫu (demo)' },
          { id: 'demo-booking-venue-item-2', name: 'Sảnh, âm thanh, ánh sáng, bánh cưới (demo)', quantity: 1, unitPriceVnd: 16_000_000, startsAt: dateTimeAt(WEDDING_OFFSET, '10:30'), endsAt: dateTimeAt(WEDDING_OFFSET, '14:00'), location: 'Sảnh mẫu (demo)' },
        ],
        history: [
          { from: 'inquiry', to: 'deposit_pending', at: dateTimeAt(-36, '20:00'), by: BRIDE, reason: 'Chấp nhận báo giá demo' },
          { from: 'deposit_pending', to: 'confirmed', at: dateTimeAt(-35, '20:00'), by: venue, reason: 'Đã nhận cọc 50% (demo)' },
        ],
        paymentsSummary: { totalVnd: 130_000_000, paidVnd: 65_000_000, remainingVnd: 65_000_000 },
        contract: { id: 'demo-contract-venue', status: 'partially_signed', version: 2 },
        holdExpiresAt: null,
        holdId: null,
        onsiteExtras: [
          { id: 'demo-extra-led', name: 'Màn hình LED trình chiếu ảnh cưới (demo)', quantity: 1, unitPriceVnd: 3_000_000, status: 'confirmed', confirmedAt: dateTimeAt(-7, '20:00') },
        ],
      },
      schedule: [
        receivable('demo-receivable-venue-deposit', 'demo-booking-venue', 'deposit', 'Đặt cọc 50% giữ sảnh (demo)', 65_000_000, 65_000_000, -35, venue),
        receivable('demo-receivable-venue-remaining', 'demo-booking-venue', 'remaining', 'Phần còn lại trước ngày tiệc 15 ngày (demo)', 65_000_000, 0, WEDDING_OFFSET - 15, venue),
      ],
      contract: {
        id: 'demo-contract-venue',
        version: 2,
        body: contractBody(venue, 'sảnh tiệc nhà gái 12 bàn, thực đơn 8 món'),
        bodyHash: 'demo-hash-venue',
        status: 'partially_signed',
        signatures: [
          { signerName: `Đại diện ${venue}`, role: 'vendor', signedAt: dateTimeAt(-35, '19:00') },
        ],
      },
    },
    {
      detail: {
        id: 'demo-booking-makeup',
        organizationId: 'demo-org-makeup',
        vendorName: makeup,
        weddingProjectId: PROJECT_ID,
        quoteId: 'demo-quote-makeup-1',
        status: 'held',
        startsAt: dateTimeAt(WEDDING_OFFSET, '04:30'),
        endsAt: dateTimeAt(WEDDING_OFFSET, '07:00'),
        totalVnd: 9_000_000,
        paidVnd: 0,
        location: 'Tư gia nhà gái (địa điểm mẫu)',
        createdAt: dateTimeAt(-2, '20:00'),
        items: [
          { id: 'demo-booking-makeup-item-1', name: 'Trang điểm cô dâu ngày cưới (demo)', quantity: 1, unitPriceVnd: 4_500_000, startsAt: dateTimeAt(WEDDING_OFFSET, '04:30'), endsAt: dateTimeAt(WEDDING_OFFSET, '06:00'), location: 'Nhà gái (demo)' },
          { id: 'demo-booking-makeup-item-2', name: 'Trang điểm hai mẹ (demo)', quantity: 2, unitPriceVnd: 1_500_000, startsAt: dateTimeAt(WEDDING_OFFSET, '06:00'), endsAt: dateTimeAt(WEDDING_OFFSET, '07:00'), location: 'Nhà gái (demo)' },
          { id: 'demo-booking-makeup-item-3', name: 'Thử makeup trước cưới (demo)', quantity: 1, unitPriceVnd: 1_500_000, startsAt: dateTimeAt(7, '09:00'), endsAt: dateTimeAt(7, '11:00'), location: 'Studio makeup mẫu' },
        ],
        history: [
          { from: 'inquiry', to: 'held', at: dateTimeAt(-2, '20:00'), by: makeup, reason: 'Giữ lịch 48 giờ chờ cọc (demo)' },
        ],
        paymentsSummary: { totalVnd: 9_000_000, paidVnd: 0, remainingVnd: 9_000_000 },
        contract: { id: 'demo-contract-makeup', status: 'draft', version: 1 },
        holdExpiresAt: hoursFromNow(36),
        holdId: 'demo-hold-makeup',
        onsiteExtras: [],
      },
      schedule: [
        receivable('demo-receivable-makeup-deposit', 'demo-booking-makeup', 'deposit', 'Đặt cọc 30% giữ lịch (demo)', 2_700_000, 0, 2, makeup),
        receivable('demo-receivable-makeup-remaining', 'demo-booking-makeup', 'remaining', 'Phần còn lại trước ngày cưới (demo)', 6_300_000, 0, WEDDING_OFFSET - 1, makeup),
      ],
      contract: {
        id: 'demo-contract-makeup',
        version: 1,
        body: contractBody(makeup, 'trang điểm cô dâu và hai mẹ ngày cưới'),
        bodyHash: 'demo-hash-makeup',
        status: 'draft',
        signatures: [],
      },
    },
    {
      detail: {
        id: 'demo-booking-car',
        organizationId: 'demo-org-car',
        vendorName: car,
        weddingProjectId: PROJECT_ID,
        quoteId: null,
        status: 'inquiry',
        startsAt: dateTimeAt(WEDDING_OFFSET, '06:30'),
        endsAt: dateTimeAt(WEDDING_OFFSET, '10:00'),
        totalVnd: 7_000_000,
        paidVnd: 0,
        location: 'Đón dâu nhà gái → nhà trai (lộ trình mẫu)',
        createdAt: dateTimeAt(-4, '20:00'),
        items: [
          { id: 'demo-booking-car-item-1', name: 'Xe hoa 4 chỗ trang trí hoa tươi (demo)', quantity: 1, unitPriceVnd: 3_500_000, startsAt: dateTimeAt(WEDDING_OFFSET, '06:30'), endsAt: dateTimeAt(WEDDING_OFFSET, '10:00'), location: 'Lộ trình mẫu' },
          { id: 'demo-booking-car-item-2', name: 'Xe 16 chỗ đón họ hàng (demo)', quantity: 4, unitPriceVnd: 875_000, startsAt: dateTimeAt(WEDDING_OFFSET, '06:30'), endsAt: dateTimeAt(WEDDING_OFFSET, '10:00'), location: 'Lộ trình mẫu' },
        ],
        history: [
          { from: null, to: 'inquiry', at: dateTimeAt(-4, '20:00'), by: GROOM, reason: 'Đã nhận báo giá, chờ ký hợp đồng (demo)' },
        ],
        paymentsSummary: { totalVnd: 7_000_000, paidVnd: 0, remainingVnd: 7_000_000 },
        contract: null,
        holdExpiresAt: null,
        holdId: null,
        onsiteExtras: [],
      },
      schedule: [
        receivable('demo-receivable-car-deposit', 'demo-booking-car', 'deposit', 'Đặt cọc 30% khi ký hợp đồng (demo)', 2_100_000, 0, 10, car),
        receivable('demo-receivable-car-remaining', 'demo-booking-car', 'remaining', 'Phần còn lại trước ngày cưới (demo)', 4_900_000, 0, WEDDING_OFFSET - 3, car),
      ],
      contract: null,
    },
  ];
  return rows;
}

function seedHolds(): Hold[] {
  return [
    {
      id: 'demo-hold-makeup',
      organizationId: 'demo-org-makeup',
      resourceId: 'demo-resource-makeup-team',
      weddingProjectId: PROJECT_ID,
      startsAt: dateTimeAt(WEDDING_OFFSET, '04:30'),
      endsAt: dateTimeAt(WEDDING_OFFSET, '07:00'),
      expiresAt: hoursFromNow(36),
      remainingSeconds: 36 * 3600,
      status: 'active',
    },
  ];
}

// --- In-memory demo state -------------------------------------------------------

interface DemoState {
  project: WeddingProject;
  events: WeddingEvent[];
  members: ProjectMember[];
  checklist: DemoChecklistItem[];
  budgetItems: BudgetItem[];
  trackings: VendorTracking[];
  households: GuestHousehold[];
  tablePlans: TablePlan[];
  gifts: GiftRecord[];
  runOfShow: Record<string, RunOfShowItem[]>;
  documents: ProjectDocument[];
  moodboard: MoodboardItem[];
  website: WeddingWebsite;
  wishes: WeddingWish[];
  photos: GuestPhoto[];
  invitationLinks: InvitationLink[];
  checkIns: GuestCheckIn[];
  notifications: AppNotification[];
  favorites: Favorite[];
  quoteRequests: DemoQuoteRequest[];
  threads: DemoThread[];
  bookings: DemoBooking[];
  holds: Hold[];
  disputes: Dispute[];
}

let state: DemoState | null = null;

function demoState(): DemoState {
  if (!state) {
    const households = seedHouseholds();
    state = {
      project: seedProject(),
      events: seedEvents(),
      members: seedMembers(),
      checklist: seedChecklist(),
      budgetItems: seedBudgetItems(),
      trackings: seedVendorTrackings(),
      households,
      tablePlans: seedTablePlans(households),
      gifts: seedGiftRecords(),
      runOfShow: seedRunOfShow(),
      documents: seedDocuments(),
      moodboard: seedMoodboard(),
      website: seedWebsite(),
      wishes: seedWishes(),
      photos: seedGuestPhotos(),
      invitationLinks: seedInvitationLinks(households),
      checkIns: seedCheckIns(households),
      notifications: seedNotifications(),
      favorites: seedFavorites(),
      quoteRequests: seedQuoteRequests(),
      threads: seedThreads(),
      bookings: seedBookings(),
      holds: seedHolds(),
      disputes: [],
    };
  }
  return state;
}

function overview(s: DemoState): ProjectOverview {
  const upcoming = upcomingChecklist(s.checklist);
  const totals = budgetTotals(s.budgetItems);
  const summary = guestSummary(s.households);
  return {
    project: clone(s.project),
    events: clone(s.events),
    checklist: {
      total: s.checklist.length,
      done: s.checklist.filter((item) => item.status === 'done').length,
      overdue: 0,
      upcoming: clone(upcoming.slice(0, 12)),
    },
    budget: { ...totals, overBudget: false },
    guests: {
      households: summary.households,
      invitedPeople: summary.invitedPeople,
      rsvpByEvent: summary.byEvent,
    },
    vendors: {
      total: s.trackings.length,
      withoutVendor: s.trackings
        .filter((tracking) => !tracking.vendorName)
        .map((tracking) => ({
          categoryCode: tracking.categoryCode ?? undefined,
          categoryName: tracking.categoryName ?? undefined,
        })),
    },
    countdownDays: WEDDING_OFFSET,
    lunarDate: lunarOf(s.project.weddingDate ?? dateAt(WEDDING_OFFSET)),
  };
}

function reminders(s: DemoState): { upcoming: ReminderItem[] } {
  const items: ReminderItem[] = upcomingChecklist(s.checklist)
    .slice(0, 6)
    .map((item) => {
      const dueOffset = Math.round(
        (Date.parse(`${item.dueDate}T00:00:00Z`) -
          Date.parse(`${dateAt(0)}T00:00:00Z`)) /
          86_400_000,
      );
      return {
        kind: 'checklist',
        title: item.title,
        dueDate: item.dueDate,
        daysLeft: dueOffset,
      };
    });
  items.push(
    {
      kind: 'payment',
      title: 'Chuyển cọc giữ lịch makeup (demo)',
      dueDate: dateAt(2),
      daysLeft: 2,
    },
    {
      kind: 'rsvp',
      title: 'Nhắc 18 hộ khách chưa phản hồi RSVP (demo)',
      dueDate: dateAt(5),
      daysLeft: 5,
    },
    {
      kind: 'event',
      title: 'Lễ ăn hỏi (demo)',
      dueDate: dateAt(AN_HOI_OFFSET),
      daysLeft: AN_HOI_OFFSET,
    },
  );
  return {
    upcoming: items.sort((a, b) =>
      String(a.dueDate).localeCompare(String(b.dueDate)),
    ),
  };
}

// --- Generic collection mutation ------------------------------------------------
// Applies POST (create with a demo id), PUT/PATCH (merge into the row, or
// echo when the row is unknown) and DELETE (remove) to a seed collection.

function mutateCollection<T extends { id: string }>(
  rows: T[],
  method: string,
  id: string | null,
  body: unknown,
  idPrefix: string,
  defaults: Partial<T> = {},
): T | { deleted: true; id: string } {
  const patch = asRecord(body);
  if (method === 'DELETE') {
    const index = rows.findIndex((row) => row.id === id);
    if (index >= 0) rows.splice(index, 1);
    return { deleted: true, id: id ?? '' };
  }
  if (id) {
    const existing = rows.find((row) => row.id === id);
    if (existing) {
      Object.assign(existing, patch, { id: existing.id });
      return clone(existing);
    }
    return { ...defaults, ...patch, id } as T;
  }
  const created = {
    ...defaults,
    ...patch,
    id: textOf(patch.id) ?? demoId(idPrefix),
  } as T;
  rows.push(created);
  return clone(created);
}

function parseGuestImport(body: unknown): GuestImportPreview {
  const record = asRecord(body);
  const content = textOf(record.content) ?? '';
  const delimiter = content.includes('\t') ? '\t' : ',';
  const lines = content
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean);
  if (lines.length === 0) {
    return {
      headers: ['name', 'side', 'invitedCount'],
      rows: [
        {
          rowNumber: 2,
          data: { name: 'Gia đình mẫu (demo)', side: 'both', invitedCount: 2 },
          errors: [],
          duplicateOf: null,
        },
      ],
      validCount: 1,
      errorCount: 0,
      duplicateCount: 0,
    };
  }
  const headers = lines[0]!.split(delimiter).map((cell) => cell.trim());
  const rows = lines.slice(1).map((line, index) => {
    const cells = line.split(delimiter).map((cell) => cell.trim());
    const data: Record<string, unknown> = {};
    headers.forEach((header, cellIndex) => {
      data[header] = cells[cellIndex] ?? '';
    });
    const hasName = Object.values(data).some(
      (value) => typeof value === 'string' && value.length > 0,
    );
    return {
      rowNumber: index + 2,
      data,
      errors: hasName ? [] : ['Dòng trống (demo)'],
      duplicateOf: null,
    };
  });
  const validCount = rows.filter((row) => row.errors.length === 0).length;
  return {
    headers,
    rows,
    validCount,
    errorCount: rows.length - validCount,
    duplicateCount: 0,
  };
}

// --- Project-scoped routes -------------------------------------------------------

const createdProjects = new Map<string, WeddingProject>();

function projectFor(s: DemoState, id: string): WeddingProject {
  return clone(createdProjects.get(id) ?? { ...s.project, id });
}

function shiftRunOfShow(
  items: RunOfShowItem[],
  fromItemId: string,
  deltaMinutes: number,
): RunOfShowItem[] {
  const startIndex = Math.max(
    0,
    items.findIndex((item) => item.id === fromItemId),
  );
  return items.map((item, index) => {
    if (index < startIndex) return item;
    const [hour = 0, minute = 0] = item.time.split(':').map(Number);
    const total = Math.max(0, hour * 60 + minute + deltaMinutes);
    return {
      ...item,
      time: `${pad2(Math.floor(total / 60) % 24)}:${pad2(total % 60)}`,
    };
  });
}

function projectRoute(
  s: DemoState,
  method: string,
  projectId: string,
  rest: string[],
  body: unknown,
  query: Record<string, unknown>,
): unknown | undefined {
  const [section, sub, extra] = rest;
  const record = asRecord(body);

  if (rest.length === 0) {
    if (method === 'GET') return projectFor(s, projectId);
    if (method === 'PUT' || method === 'PATCH' || method === 'POST') {
      const current = projectFor(s, projectId);
      const updated = { ...current, ...record, id: projectId } as WeddingProject;
      if (projectId === PROJECT_ID) s.project = updated;
      else createdProjects.set(projectId, updated);
      return clone(updated);
    }
    if (method === 'DELETE') return { deleted: true, id: projectId };
    return undefined;
  }

  switch (section) {
    case 'overview':
      return method === 'GET' ? overview(s) : undefined;
    case 'reminders': {
      if (method === 'GET' && !sub) return reminders(s);
      if (method === 'POST' && sub === 'run') return { created: 3, skipped: 2 };
      return undefined;
    }
    case 'events': {
      if (sub && extra === 'run-of-show') {
        const eventId = sub;
        if (method === 'GET') {
          return {
            eventId,
            items: clone(s.runOfShow[eventId] ?? s.runOfShow[EVENT_IDS.tiecNhaGai]!),
          } satisfies RunOfShow;
        }
        if (method === 'PUT' || method === 'PATCH' || method === 'POST') {
          if (rest[3] === 'shift') {
            const shifted = shiftRunOfShow(
              s.runOfShow[eventId] ?? [],
              textOf(record.fromItemId) ?? '',
              numberOf(record.deltaMinutes) ?? 0,
            );
            s.runOfShow[eventId] = shifted;
            return { eventId, items: clone(shifted) } satisfies RunOfShow;
          }
          const items = (Array.isArray(record.items) ? record.items : []).map(
            (item, index) => {
              const row = asRecord(item);
              return {
                ...row,
                id: textOf(row.id) ?? demoId('ros'),
                time: textOf(row.time) ?? '09:00',
                title: textOf(row.title) ?? 'Mốc kịch bản (demo)',
                sortOrder: numberOf(row.sortOrder) ?? index,
              } as RunOfShowItem;
            },
          );
          s.runOfShow[eventId] = items;
          return { eventId, items: clone(items) } satisfies RunOfShow;
        }
        return undefined;
      }
      if (method === 'GET' && !sub) return clone(s.events);
      if (method === 'GET' && sub) {
        return clone(s.events.find((event) => event.id === sub) ?? s.events[0]);
      }
      if (method === 'POST' && !sub) {
        return mutateCollection(s.events, method, null, body, 'event', {
          kind: 'other',
          title: 'Sự kiện mới (demo)',
          startsAt: dateTimeAt(WEDDING_OFFSET, '09:00'),
          venueName: 'Địa điểm mẫu (demo)',
        });
      }
      if (sub && ['PUT', 'PATCH', 'DELETE'].includes(method)) {
        return mutateCollection(s.events, method, sub, body, 'event');
      }
      return undefined;
    }
    case 'run-of-show': {
      const eventId =
        textOf(query.eventId) ?? textOf(record.eventId) ?? EVENT_IDS.tiecNhaGai;
      if (method === 'GET') {
        return {
          eventId,
          items: clone(s.runOfShow[eventId] ?? s.runOfShow[EVENT_IDS.tiecNhaGai]!),
        } satisfies RunOfShow;
      }
      if (method === 'PUT' || method === 'PATCH' || method === 'POST') {
        return projectRoute(
          s,
          method,
          projectId,
          ['events', eventId, 'run-of-show', ...(sub === 'shift' ? ['shift'] : [])],
          body,
          query,
        );
      }
      return undefined;
    }
    case 'checklist': {
      if (method === 'GET' && !sub) return clone(s.checklist);
      if (method === 'POST' && sub === 'apply-template') return { created: 0 };
      if (sub === 'items') {
        if (method === 'POST' && !extra) {
          return mutateCollection(s.checklist, method, null, body, 'checklist', {
            title: 'Việc mới (demo)',
            status: 'todo',
            priority: 'medium',
            dueDate: dateAt(14),
          });
        }
        if (extra && ['PUT', 'PATCH', 'DELETE'].includes(method)) {
          return mutateCollection(s.checklist, method, extra, body, 'checklist');
        }
      }
      if (sub && ['PUT', 'PATCH', 'DELETE'].includes(method)) {
        return mutateCollection(s.checklist, method, sub, body, 'checklist');
      }
      if (method === 'POST' && !sub) {
        return mutateCollection(s.checklist, method, null, body, 'checklist', {
          title: 'Việc mới (demo)',
          status: 'todo',
          priority: 'medium',
        });
      }
      return undefined;
    }
    case 'members': {
      if (method === 'GET' && !sub) return clone(s.members);
      if (method === 'POST' && sub === 'invite') {
        const identifier = textOf(record.identifier) ?? 'khach.demo@example.com';
        return mutateCollection(s.members, method, null, {
          displayName: 'Thành viên được mời (demo)',
          email: identifier.includes('@') ? identifier : 'khach.demo@example.com',
          role: textOf(record.role) ?? 'family',
          permissions: asRecord(record.permissions),
          status: 'invited',
        }, 'member');
      }
      if (method === 'POST' && !sub) {
        return mutateCollection(s.members, method, null, body, 'member', {
          displayName: 'Thành viên mới (demo)',
          role: 'family',
          status: 'invited',
        });
      }
      if (sub && ['PUT', 'PATCH', 'DELETE'].includes(method)) {
        return mutateCollection(s.members, method, sub, body, 'member');
      }
      return undefined;
    }
    case 'budget': {
      if (method === 'GET' && !sub) return budgetResponse(s.budgetItems, s.project);
      if (sub === 'categories') {
        if (method === 'POST' && !extra) {
          const created = mutateCollection(s.budgetItems, method, null, body, 'budget', {
            title: 'Hạng mục mới (demo)',
            payer: 'couple',
            estimated: 0,
            quoted: 0,
            signed: 0,
            paid: 0,
            owed: 0,
          }) as BudgetItem;
          created.owed = Math.max(0, (created.signed ?? 0) - (created.paid ?? 0));
          return created;
        }
        if (extra && ['PUT', 'PATCH', 'DELETE'].includes(method)) {
          const result = mutateCollection(s.budgetItems, method, extra, body, 'budget');
          if (result && typeof result === 'object' && 'signed' in result) {
            const item = result as BudgetItem;
            item.owed = Math.max(0, (item.signed ?? 0) - (item.paid ?? 0));
            const stored = s.budgetItems.find((row) => row.id === item.id);
            if (stored) stored.owed = item.owed;
          }
          return result;
        }
      }
      if (method === 'POST' && !sub) {
        return mutateCollection(s.budgetItems, method, null, body, 'budget', {
          title: 'Hạng mục mới (demo)',
          payer: 'couple',
        });
      }
      return undefined;
    }
    case 'vendor-trackings': {
      if (method === 'GET' && !sub) return clone(s.trackings);
      if (method === 'POST' && !sub) {
        return mutateCollection(s.trackings, method, null, body, 'tracking', {
          categoryName: 'Hạng mục mới (demo)',
          status: 'todo',
        });
      }
      if (sub && ['PUT', 'PATCH', 'DELETE'].includes(method)) {
        return mutateCollection(s.trackings, method, sub, body, 'tracking');
      }
      return undefined;
    }
    case 'guest-households': {
      if (method === 'GET' && !sub) return clone(s.households);
      if (sub === 'import' && extra === 'preview' && method === 'POST') {
        return parseGuestImport(body);
      }
      if (sub === 'import' && extra === 'confirm' && method === 'POST') {
        const rows = Array.isArray(record.rows) ? record.rows : [];
        return { created: rows.length, skipped: 0 };
      }
      if (method === 'POST' && !sub) {
        return mutateCollection(s.households, method, null, body, 'household', {
          name: 'Hộ khách mới (demo)',
          side: 'both',
          priority: 'should',
          invitedCount: 2,
          eventIds: [EVENT_IDS.tiecNhaGai],
          rsvps: [],
        });
      }
      if (sub && ['PUT', 'PATCH', 'DELETE'].includes(method)) {
        return mutateCollection(s.households, method, sub, body, 'household');
      }
      return undefined;
    }
    case 'guest-summary':
      return method === 'GET' ? guestSummary(s.households) : undefined;
    case 'table-plans': {
      if (method === 'GET' && !sub) return clone(s.tablePlans);
      if (method === 'POST' && sub === 'scenarios') {
        const seats = Math.max(1, numberOf(record.seatsPerTable) ?? 10);
        const eventId = textOf(record.eventId) ?? EVENT_IDS.tiecNhaGai;
        const row = guestSummary(s.households).byEvent?.find(
          (entry) => entry.eventId === eventId,
        );
        const expected = row?.invitedPeople ?? 214;
        const guaranteed = row?.attending ?? 156;
        const reserve = Math.ceil(expected * 1.1);
        const scenario = (people: number) => ({
          people,
          tables: Math.ceil(people / seats),
        });
        return {
          expected: scenario(expected),
          guaranteed: scenario(guaranteed),
          reserve: scenario(reserve),
          basis: 'Tính từ khách mời và RSVP của kế hoạch demo.',
        } satisfies TableScenarios;
      }
      if (method === 'POST' && !sub) {
        return mutateCollection(s.tablePlans, method, null, body, 'table-plan', {
          name: 'Sơ đồ bàn mới (demo)',
          scenario: 'expected',
          seatsPerTable: 10,
          tables: [],
        });
      }
      if (sub && ['PUT', 'PATCH', 'DELETE'].includes(method)) {
        return mutateCollection(s.tablePlans, method, sub, body, 'table-plan');
      }
      return undefined;
    }
    case 'gift-records': {
      if (method === 'GET' && !sub) return giftBook(s.gifts);
      if (method === 'POST' && !sub) {
        return mutateCollection(s.gifts, method, null, body, 'gift', {
          giverName: 'Người mừng (demo)',
          side: 'both',
          kind: 'cash',
          amount: 0,
          receivedAt: dateTimeAt(0, '10:00'),
        });
      }
      if (sub && ['PUT', 'PATCH', 'DELETE'].includes(method)) {
        return mutateCollection(s.gifts, method, sub, body, 'gift');
      }
      return undefined;
    }
    case 'moodboard': {
      if (method === 'GET' && !sub) return clone(s.moodboard);
      if (sub === 'items') {
        if (method === 'POST' && !extra) {
          return mutateCollection(s.moodboard, method, null, body, 'moodboard', {
            kind: 'note',
            title: 'Ý tưởng mới (demo)',
            createdByName: BRIDE,
          });
        }
        if (extra && ['PUT', 'PATCH', 'DELETE'].includes(method)) {
          return mutateCollection(s.moodboard, method, extra, body, 'moodboard');
        }
      }
      if (method === 'POST' && !sub) {
        return mutateCollection(s.moodboard, method, null, body, 'moodboard', {
          kind: 'note',
          title: 'Ý tưởng mới (demo)',
        });
      }
      return undefined;
    }
    case 'documents': {
      if (method === 'GET' && !sub) return clone(s.documents);
      if (method === 'POST' && sub === 'paperwork-template') return { created: 0 };
      if (method === 'POST' && !sub) {
        return mutateCollection(s.documents, method, null, body, 'document', {
          title: 'Tài liệu mới (demo)',
          kind: 'other',
          status: 'todo',
        });
      }
      if (sub && ['PUT', 'PATCH', 'DELETE'].includes(method)) {
        return mutateCollection(s.documents, method, sub, body, 'document');
      }
      return undefined;
    }
    case 'wedding-website': {
      if (method === 'GET') return clone(s.website);
      if (method === 'PUT' || method === 'PATCH' || method === 'POST') {
        s.website = { ...s.website, ...record } as WeddingWebsite;
        return clone(s.website);
      }
      return undefined;
    }
    case 'wishes': {
      if (method === 'GET' && !sub) return clone(s.wishes);
      if (method === 'POST' && !sub) {
        return mutateCollection(s.wishes, method, null, body, 'wish', {
          name: 'Khách mời (demo)',
          message: 'Lời chúc demo.',
          status: 'pending',
          createdAt: hoursFromNow(0),
        });
      }
      if (sub && ['PUT', 'PATCH', 'DELETE'].includes(method)) {
        return mutateCollection(s.wishes, method, sub, body, 'wish');
      }
      return undefined;
    }
    case 'guest-photos': {
      if (method === 'GET' && !sub) return clone(s.photos);
      if (method === 'POST' && !sub) {
        return mutateCollection(s.photos, method, null, body, 'guest-photo', {
          name: 'Khách mời (demo)',
          imageUrl: demoPhotoDataUri('Ảnh demo', '#9f1239', '#f9a8d4'),
          caption: 'Ảnh khách gửi (demo)',
          status: 'pending',
          createdAt: hoursFromNow(0),
        });
      }
      if (sub && ['PUT', 'PATCH', 'DELETE'].includes(method)) {
        return mutateCollection(s.photos, method, sub, body, 'guest-photo');
      }
      return undefined;
    }
    case 'invitation-links': {
      if (method === 'GET' && !sub) return clone(s.invitationLinks);
      if (method === 'POST' && !sub) {
        const householdId = textOf(record.householdId) ?? s.households[0]!.id;
        const household = s.households.find((row) => row.id === householdId);
        const token = demoId('invite');
        return mutateCollection(s.invitationLinks, method, null, {
          householdId,
          householdName: household?.name ?? 'Hộ khách (demo)',
          token,
          path: `/thiep/${token}`,
          createdAt: hoursFromNow(0),
          revokedAt: null,
          lastViewedAt: null,
        }, 'invitation-link');
      }
      if (sub && ['PUT', 'PATCH', 'DELETE'].includes(method)) {
        return mutateCollection(s.invitationLinks, method, sub, body, 'invitation-link');
      }
      return undefined;
    }
    case 'check-ins': {
      if (method === 'GET' && !sub) return clone(s.checkIns);
      if (method === 'POST' && sub === 'sync') {
        const items = Array.isArray(record.items) ? record.items : [];
        for (const item of items) {
          const row = asRecord(item);
          const householdId = textOf(row.householdId);
          const eventId = textOf(row.eventId);
          if (
            householdId &&
            eventId &&
            !s.checkIns.some(
              (checkIn) =>
                checkIn.householdId === householdId && checkIn.eventId === eventId,
            )
          ) {
            s.checkIns.push({
              id: demoId('check-in'),
              householdId,
              householdName:
                s.households.find((household) => household.id === householdId)
                  ?.name ?? 'Hộ khách (demo)',
              eventId,
              method: textOf(row.method) ?? 'manual',
              arrivedCount: numberOf(row.arrivedCount) ?? 1,
              clientId: textOf(row.clientId),
              checkedInAt: textOf(row.checkedInAt) ?? hoursFromNow(0),
              duplicate: false,
            });
          }
        }
        return { synced: items.length, duplicates: 0, failed: 0 };
      }
      if (method === 'POST' && sub === 'by-token') {
        const token = textOf(record.token) ?? '';
        const link =
          s.invitationLinks.find(
            (row) => row.token === token || row.path === token || row.token !== null && row.token !== undefined && token.endsWith(row.token),
          ) ?? s.invitationLinks[0]!;
        const eventId = textOf(record.eventId) ?? EVENT_IDS.tiecNhaGai;
        const duplicate = s.checkIns.some(
          (checkIn) =>
            checkIn.householdId === link.householdId && checkIn.eventId === eventId,
        );
        const created: GuestCheckIn = {
          id: demoId('check-in'),
          householdId: link.householdId,
          householdName: link.householdName ?? 'Hộ khách (demo)',
          eventId,
          method: 'qr',
          arrivedCount: numberOf(record.arrivedCount) ?? 1,
          checkedInAt: hoursFromNow(0),
          duplicate,
        };
        if (!duplicate) s.checkIns.push(created);
        return clone(created);
      }
      if (method === 'POST' && !sub) {
        const householdId = textOf(record.householdId) ?? s.households[0]!.id;
        return mutateCollection(s.checkIns, method, null, {
          ...record,
          householdId,
          householdName:
            s.households.find((household) => household.id === householdId)?.name ??
            'Hộ khách (demo)',
          eventId: textOf(record.eventId) ?? EVENT_IDS.tiecNhaGai,
          method: textOf(record.method) ?? 'manual',
          arrivedCount: numberOf(record.arrivedCount) ?? 1,
          checkedInAt: textOf(record.checkedInAt) ?? hoursFromNow(0),
          duplicate: false,
        }, 'check-in');
      }
      if (sub && ['PUT', 'PATCH', 'DELETE'].includes(method)) {
        return mutateCollection(s.checkIns, method, sub, body, 'check-in');
      }
      return undefined;
    }
    case 'favorites': {
      if (method === 'GET' && !sub) return clone(s.favorites);
      if (method === 'POST' && sub === 'share') {
        return { token: 'demo-shortlist', path: '/shortlist/demo-shortlist' };
      }
      if (method === 'POST' && !sub) {
        const organizationId =
          textOf(record.vendorOrganizationId) ?? textOf(record.organizationId);
        const vendor = organizationId ? vendorByOrg(organizationId) : undefined;
        return mutateCollection(s.favorites, method, null, {
          vendorOrganizationId: organizationId ?? 'demo-org-studio',
          note: textOf(record.note) ?? 'Đã lưu trong bản demo.',
          createdAt: hoursFromNow(0),
          vendor: vendor ? clone(vendor) : clone(demoVendors[0]!),
        }, 'favorite');
      }
      if (sub && ['PUT', 'PATCH', 'DELETE'].includes(method)) {
        return mutateCollection(s.favorites, method, sub, body, 'favorite');
      }
      return undefined;
    }
    default:
      return undefined;
  }
}

// --- Quote requests, bookings, holds, contracts ----------------------------------

function findQuoteRequest(s: DemoState, id: string): DemoQuoteRequest {
  return (
    s.quoteRequests.find((row) => row.request.id === id) ?? s.quoteRequests[0]!
  );
}

function quoteRequestRoute(
  s: DemoState,
  method: string,
  rest: string[],
  body: unknown,
): unknown | undefined {
  const [id, action] = rest;
  const record = asRecord(body);
  if (method === 'GET' && !id) {
    return s.quoteRequests.map((row) => ({
      ...clone(row.request),
      leads: clone(row.leads),
      quotes: clone(row.quotes),
    }));
  }
  if (method === 'POST' && !id) {
    const organizationIds = Array.isArray(record.vendorOrganizationIds)
      ? record.vendorOrganizationIds.filter(
          (value): value is string => typeof value === 'string',
        )
      : [];
    const request: QuoteRequest = {
      id: demoId('quote-request'),
      weddingProjectId: textOf(record.weddingProjectId) ?? PROJECT_ID,
      category: textOf(record.category) ?? 'venue',
      eventDate: textOf(record.eventDate) ?? dateAt(WEDDING_OFFSET),
      province: textOf(record.province) ?? 'ha-noi',
      venue: textOf(record.venue) ?? null,
      guestCount: numberOf(record.guestCount) ?? null,
      budgetMinVnd: numberOf(record.budgetMinVnd) ?? null,
      budgetMaxVnd: numberOf(record.budgetMaxVnd) ?? null,
      needs: textOf(record.needs) ?? null,
      sharePhone: record.sharePhone === true,
      coupleName: `${GROOM} & ${BRIDE}`,
      phone: null,
      status: 'open',
      createdAt: hoursFromNow(0),
    };
    const leads: QuoteLead[] = organizationIds.map((organizationId, index) => ({
      id: demoId('lead'),
      organizationId,
      vendorName: vendorName(organizationId),
      status: index === 0 ? 'seen' : 'new',
      createdAt: request.createdAt,
      quoteRequestId: request.id,
      category: request.category,
      eventDate: request.eventDate,
      province: request.province,
      venue: request.venue,
      guestCount: request.guestCount,
      budgetMinVnd: request.budgetMinVnd,
      budgetMaxVnd: request.budgetMaxVnd,
      needs: request.needs,
      coupleName: request.coupleName,
      sharePhone: request.sharePhone,
      phone: null,
    }));
    s.quoteRequests.unshift({ request, leads, quotes: [] });
    return { ...clone(request), leads: clone(leads), quotes: [] };
  }
  if (!id) return undefined;
  const row = findQuoteRequest(s, id);
  if (method === 'GET' && !action) {
    return {
      request: clone(row.request),
      leads: clone(row.leads),
      quotes: clone(row.quotes),
    } satisfies QuoteRequestDetail;
  }
  if (method === 'GET' && action === 'comparison') {
    return { quotes: clone(row.quotes) };
  }
  if (method === 'POST' && action === 'cancel') {
    row.request.status = 'cancelled';
    return clone(row.request);
  }
  if ((method === 'PUT' || method === 'PATCH') && !action) {
    Object.assign(row.request, record, { id: row.request.id });
    return clone(row.request);
  }
  if (method === 'DELETE' && !action) {
    s.quoteRequests = s.quoteRequests.filter((entry) => entry !== row);
    return { deleted: true, id };
  }
  return undefined;
}

function findBooking(s: DemoState, id: string): DemoBooking {
  const found = s.bookings.find((row) => row.detail.id === id);
  if (found) return found;
  // A booking created moments ago in the demo (or an unknown id) still
  // renders instead of erroring.
  const created: DemoBooking = {
    detail: {
      id,
      organizationId: 'demo-org-studio',
      vendorName: vendorName('demo-org-studio'),
      weddingProjectId: PROJECT_ID,
      quoteId: null,
      status: 'deposit_pending',
      startsAt: dateTimeAt(WEDDING_OFFSET, '09:00'),
      endsAt: dateTimeAt(WEDDING_OFFSET, '17:00'),
      totalVnd: 22_000_000,
      paidVnd: 0,
      location: 'Địa điểm mẫu (demo)',
      createdAt: hoursFromNow(0),
      items: [
        { id: demoId('booking-item'), name: 'Dịch vụ cưới (demo)', quantity: 1, unitPriceVnd: 22_000_000 },
      ],
      history: [
        { from: 'inquiry', to: 'deposit_pending', at: hoursFromNow(0), by: BRIDE, reason: 'Tạo đặt lịch trong bản demo' },
      ],
      paymentsSummary: { totalVnd: 22_000_000, paidVnd: 0, remainingVnd: 22_000_000 },
      contract: null,
      holdExpiresAt: null,
      holdId: null,
      onsiteExtras: [],
    },
    schedule: [
      receivable(demoId('receivable'), id, 'deposit', 'Đặt cọc (demo)', 6_600_000, 0, 7, vendorName('demo-org-studio')),
      receivable(demoId('receivable'), id, 'remaining', 'Phần còn lại (demo)', 15_400_000, 0, WEDDING_OFFSET - 7, vendorName('demo-org-studio')),
    ],
    contract: null,
  };
  s.bookings.unshift(created);
  return created;
}

function bookingSummary(detail: BookingDetail): Booking {
  const { items, history, paymentsSummary, contract, holdExpiresAt, holdId, onsiteExtras, ...rest } =
    detail;
  void items; void history; void paymentsSummary; void contract;
  void holdExpiresAt; void holdId; void onsiteExtras;
  return clone(rest);
}

function bookingRoute(
  s: DemoState,
  method: string,
  rest: string[],
  body: unknown,
  query: Record<string, unknown>,
): unknown | undefined {
  const [id, action, subId, subAction] = rest;
  const record = asRecord(body);
  if (method === 'GET' && !id) {
    const status = textOf(query.status);
    const organizationId = textOf(query.organizationId);
    return s.bookings
      .map((row) => bookingSummary(row.detail))
      .filter((booking) => !status || booking.status === status)
      .filter(
        (booking) => !organizationId || booking.organizationId === organizationId,
      );
  }
  if (method === 'POST' && !id) {
    const quoteId = textOf(record.quoteId);
    const quote = s.quoteRequests
      .flatMap((row) => row.quotes)
      .find((row) => row.id === quoteId);
    const totalVnd = quote?.totalVnd ?? 22_000_000;
    const bookingId = demoId('booking');
    const row = findBooking(s, bookingId);
    row.detail = {
      ...row.detail,
      organizationId: quote?.organizationId ?? row.detail.organizationId,
      vendorName: quote?.vendorName ?? row.detail.vendorName,
      weddingProjectId: textOf(record.weddingProjectId) ?? PROJECT_ID,
      quoteId: quoteId ?? null,
      status: 'deposit_pending',
      startsAt: textOf(record.startsAt) ?? row.detail.startsAt,
      endsAt: textOf(record.endsAt) ?? row.detail.endsAt,
      totalVnd,
      paidVnd: 0,
      location: textOf(record.location) ?? row.detail.location,
      paymentsSummary: { totalVnd, paidVnd: 0, remainingVnd: totalVnd },
    };
    row.schedule = [
      receivable(demoId('receivable'), bookingId, 'deposit', 'Đặt cọc 30% (demo)', Math.round(totalVnd * 0.3), 0, 7, row.detail.vendorName ?? 'Nhà cung cấp (demo)'),
      receivable(demoId('receivable'), bookingId, 'remaining', 'Phần còn lại (demo)', totalVnd - Math.round(totalVnd * 0.3), 0, WEDDING_OFFSET - 7, row.detail.vendorName ?? 'Nhà cung cấp (demo)'),
    ];
    return bookingSummary(row.detail);
  }
  if (!id) return undefined;
  const row = findBooking(s, id);
  const detail = row.detail;

  if (method === 'GET' && !action) return clone(detail);
  if (method === 'GET' && action === 'payment-schedule') {
    return { items: clone(row.schedule) } satisfies PaymentSchedule;
  }
  if (method === 'GET' && action === 'contract') {
    // Bookings still at quote stage get a draft contract to preview
    // instead of falling through to a backend that demo mode lacks.
    if (!row.contract) {
      row.contract = {
        id: demoId('contract'),
        version: 1,
        body: `HỢP ĐỒNG DỊCH VỤ CƯỚI (BẢN DEMO — không có giá trị pháp lý)\n\nBên cung cấp: ${detail.vendorName ?? 'Nhà cung cấp (demo)'}. Bên đặt: ${GROOM} & ${BRIDE}.`,
        bodyHash: demoId('hash'),
        status: 'draft',
        signatures: [],
      };
      detail.contract = { id: row.contract.id, status: 'draft', version: 1 };
    }
    return clone(row.contract);
  }
  if (method === 'GET' && action === 'disputes') {
    return clone(s.disputes.filter((dispute) => dispute.bookingId === id));
  }
  if (method !== 'POST' && method !== 'PUT' && method !== 'PATCH' && method !== 'DELETE') {
    return undefined;
  }
  switch (action) {
    case undefined: {
      if (method === 'DELETE') {
        s.bookings = s.bookings.filter((entry) => entry !== row);
        return { deleted: true, id };
      }
      Object.assign(detail, record, { id: detail.id });
      return clone(detail);
    }
    case 'transition': {
      detail.status = textOf(record.to) ?? detail.status;
      detail.history = [
        ...(detail.history ?? []),
        { from: null, to: detail.status, at: hoursFromNow(0), by: BRIDE, reason: textOf(record.reason) ?? 'Cập nhật trong bản demo' },
      ];
      return bookingSummary(detail);
    }
    case 'complete':
      detail.status = 'completed';
      return bookingSummary(detail);
    case 'accept':
      detail.status = 'completed';
      return bookingSummary(detail);
    case 'review':
      return {
        id: demoId('review'),
        bookingId: id,
        rating: numberOf(record.rating) ?? 5,
        body: textOf(record.body) ?? 'Đánh giá demo.',
        authorName: BRIDE,
        createdAt: hoursFromNow(0),
      };
    case 'contract': {
      if (!row.contract) {
        row.contract = {
          id: demoId('contract'),
          version: 1,
          body: `HỢP ĐỒNG DỊCH VỤ CƯỚI (BẢN DEMO — không có giá trị pháp lý)\n\nBên cung cấp: ${detail.vendorName ?? 'Nhà cung cấp (demo)'}. Bên đặt: ${GROOM} & ${BRIDE}.`,
          bodyHash: demoId('hash'),
          status: 'draft',
          signatures: [],
        };
        detail.contract = { id: row.contract.id, status: 'draft', version: 1 };
      }
      return clone(row.contract);
    }
    case 'cancel-requests': {
      const paidVnd = detail.paidVnd ?? 0;
      return {
        id: demoId('cancel-request'),
        refundVnd: Math.round(paidVnd * 0.8),
        creditVnd: 0,
        tierPercent: 80,
        paidVnd,
        status: 'pending',
        reason: textOf(record.reason) ?? null,
        createdAt: hoursFromNow(0),
      } satisfies CancelRequestResult;
    }
    case 'change-requests': {
      if (subAction === 'decide' || subId) {
        if (record.decision === 'approve') detail.status = 'cancelled';
        return {
          id: subId ?? demoId('change-request'),
          bookingId: id,
          decision: textOf(record.decision) ?? 'approve',
          mode: textOf(record.mode) ?? 'refund',
          status: record.decision === 'reject' ? 'rejected' : 'approved',
        };
      }
      return undefined;
    }
    case 'reschedule-requests': {
      const result: RescheduleRequestResult = {
        id: demoId('reschedule-request'),
        newStartsAt: textOf(record.newStartsAt) ?? detail.startsAt,
        newEndsAt: textOf(record.newEndsAt) ?? detail.endsAt,
        reason: textOf(record.reason) ?? null,
        status: 'pending',
      };
      detail.startsAt = result.newStartsAt;
      detail.endsAt = result.newEndsAt;
      return result;
    }
    case 'disputes': {
      const dispute: Dispute = {
        id: demoId('dispute'),
        bookingId: id,
        title: textOf(record.title) ?? 'Tranh chấp (demo)',
        description: textOf(record.description) ?? null,
        evidenceUrls: Array.isArray(record.evidenceUrls)
          ? record.evidenceUrls.filter(
              (value): value is string => typeof value === 'string',
            )
          : [],
        status: 'open',
        resolution: null,
        refundVnd: null,
        createdAt: hoursFromNow(0),
        vendorName: detail.vendorName ?? null,
      };
      s.disputes.unshift(dispute);
      return clone(dispute);
    }
    case 'onsite-extras': {
      if (subId && subAction === 'confirm') {
        const extra = (detail.onsiteExtras ?? []).find((row2) => row2.id === subId);
        if (extra) extra.status = 'confirmed';
        return extra ? clone(extra) : { id: subId, status: 'confirmed' };
      }
      const extra: OnsiteExtra = {
        id: demoId('extra'),
        name: textOf(record.name) ?? 'Phát sinh tại chỗ (demo)',
        quantity: numberOf(record.quantity) ?? 1,
        unitPriceVnd: numberOf(record.unitPriceVnd) ?? 0,
        status: 'pending',
        confirmedAt: null,
      };
      detail.onsiteExtras = [...(detail.onsiteExtras ?? []), extra];
      return clone(extra);
    }
    default:
      return undefined;
  }
}

function contractRoute(
  s: DemoState,
  method: string,
  rest: string[],
  body: unknown,
): unknown | undefined {
  const [id, action] = rest;
  if (!id) return undefined;
  const owner =
    s.bookings.find((row) => row.contract?.id === id) ?? s.bookings[0]!;
  if (!owner.contract) {
    owner.contract = {
      id,
      version: 1,
      body: 'HỢP ĐỒNG DỊCH VỤ CƯỚI (BẢN DEMO — không có giá trị pháp lý).',
      bodyHash: demoId('hash'),
      status: 'draft',
      signatures: [],
    };
  }
  const contract = owner.contract;
  if (method === 'GET' && !action) return clone(contract);
  if (method === 'POST' && action === 'otp') {
    return {
      expiresAt: hoursFromNow(0.25),
      devOtp: '123456',
    } satisfies ContractOtpResult;
  }
  if (method === 'POST' && action === 'sign') {
    const record = asRecord(body);
    contract.signatures = [
      ...(contract.signatures ?? []),
      {
        signerName: textOf(record.signerName) ?? BRIDE,
        role: 'couple',
        signedAt: hoursFromNow(0),
      },
    ];
    contract.status =
      (contract.signatures?.length ?? 0) >= 2 ? 'fully_signed' : 'partially_signed';
    if (owner.detail.contract) owner.detail.contract.status = contract.status;
    return clone(contract);
  }
  return undefined;
}

function holdRoute(
  s: DemoState,
  method: string,
  rest: string[],
  body: unknown,
): unknown | undefined {
  const [id, action] = rest;
  const record = asRecord(body);
  if (method === 'GET' && !id) return clone(s.holds);
  if (method === 'POST' && !id) {
    const hold: Hold = {
      id: demoId('hold'),
      organizationId: textOf(record.organizationId) ?? 'demo-org-makeup',
      resourceId: textOf(record.resourceId) ?? 'demo-resource',
      weddingProjectId: textOf(record.weddingProjectId) ?? PROJECT_ID,
      startsAt: textOf(record.startsAt) ?? dateTimeAt(WEDDING_OFFSET, '09:00'),
      endsAt: textOf(record.endsAt) ?? dateTimeAt(WEDDING_OFFSET, '17:00'),
      expiresAt: hoursFromNow(48),
      remainingSeconds: 48 * 3600,
      status: 'active',
    };
    s.holds.unshift(hold);
    return clone(hold);
  }
  if (!id) return undefined;
  const hold = s.holds.find((row) => row.id === id) ?? s.holds[0]!;
  if (method === 'GET' && !action) return clone(hold);
  if (method === 'POST' && action === 'extend') {
    hold.expiresAt = hoursFromNow(72);
    hold.remainingSeconds = 72 * 3600;
    const booking = s.bookings.find((row) => row.detail.holdId === hold.id);
    if (booking) booking.detail.holdExpiresAt = hold.expiresAt;
    return clone(hold);
  }
  if (method === 'DELETE' && !action) {
    hold.status = 'released';
    s.holds = s.holds.filter((row) => row.id !== hold.id);
    const booking = s.bookings.find((row) => row.detail.holdId === hold.id);
    if (booking) {
      booking.detail.holdExpiresAt = null;
      booking.detail.holdId = null;
      if (booking.detail.status === 'held') booking.detail.status = 'inquiry';
    }
    return { deleted: true, id: hold.id, status: 'released' };
  }
  return undefined;
}

// --- AI assistant (local-heuristic demo answers) -----------------------------------

function aiReply(s: DemoState, message: string): AiAssistantReply {
  const text = message.toLowerCase();
  const upcoming = upcomingChecklist(s.checklist);
  const totals = budgetTotals(s.budgetItems);
  const million = (value: number | null | undefined) =>
    `${Math.round((value ?? 0) / 1_000_000)} triệu đồng`;
  let reply: string;
  let basis: string[];
  if (/ngân sách|chi phí|tiền|thanh toán|còn nợ/.test(text)) {
    reply =
      `Ngân sách demo của Minh & Anh: dự toán ${million(totals.estimated)}, ` +
      `đã ký ${million(totals.signed)}, đã trả ${million(totals.paid)}, ` +
      `còn nợ ${million(totals.owed)}. Khoản lớn nhất sắp tới là phần còn lại ` +
      `của nhà hàng tiệc nhà gái. (Trả lời mẫu trong bản demo.)`;
    basis = ['Ngân sách kế hoạch demo', 'Lịch thanh toán nhà hàng (demo)'];
  } else if (/khách|rsvp|thiệp|bàn/.test(text)) {
    reply =
      'Danh sách demo có 86 hộ / 214 người được mời, 68 hộ đã phản hồi và ' +
      '156 người xác nhận tham dự hai tiệc. Còn 18 hộ chưa phản hồi — bạn nên ' +
      'gọi nhắc trong tuần này và chốt sơ đồ 10 bàn nhà gái, 8 bàn nhà trai. ' +
      '(Trả lời mẫu trong bản demo.)';
    basis = ['Khách mời kế hoạch demo', 'Sơ đồ bàn demo'];
  } else if (/nhà cung cấp|studio|makeup|xe|nhẫn/.test(text)) {
    reply =
      'Đang theo dõi 9 hạng mục nhà cung cấp: 6 đã đặt, 2 đã có báo giá ' +
      '(xe hoa, MC/ban nhạc) và 1 đang tìm hiểu (nhẫn cưới). Makeup đang ' +
      'giữ lịch ngày cưới, cần chuyển cọc để xác nhận. (Trả lời mẫu trong bản demo.)';
    basis = ['Theo dõi nhà cung cấp demo', 'Đặt lịch makeup demo'];
  } else if (/lịch|ngày|ăn hỏi|gia tiên|rước dâu/.test(text)) {
    reply =
      `Ngày cưới demo còn ${WEDDING_OFFSET} ngày (${dateAt(WEDDING_OFFSET)}). ` +
      `Lễ ăn hỏi trước đó vào ${dateAt(AN_HOI_OFFSET)}, gia tiên và rước dâu ` +
      'sáng ngày cưới, tiệc nhà gái trưa ngày cưới, tiệc nhà trai hôm sau và ' +
      'lại mặt sau 7 ngày. (Trả lời mẫu trong bản demo.)';
    basis = ['Sự kiện kế hoạch demo'];
  } else {
    const next = upcoming[0];
    reply =
      `Kế hoạch demo đã xong 18/42 việc, còn ${WEDDING_OFFSET} ngày tới ngày cưới. ` +
      (next
        ? `Việc gần nhất: “${next.title}” hạn ${next.dueDate}, phụ trách ${next.assigneeName ?? BRIDE}. `
        : '') +
      'Bạn có thể hỏi tiếp về ngân sách, khách mời, nhà cung cấp hoặc lịch trình. ' +
      '(Trả lời mẫu trong bản demo.)';
    basis = ['Checklist kế hoạch demo', 'Tổng quan kế hoạch demo'];
  }
  return { reply, basis, localHeuristic: true };
}

// --- Entry point -------------------------------------------------------------------

/**
 * Route one demo API call for the couple side. Returns the response
 * payload (already unwrapped, like the real API client's `data`), or
 * `undefined` when this module does not own the route.
 */
export function demoPlanningRoute(
  method: string,
  path: string,
  body?: unknown,
  query?: Record<string, unknown>,
): unknown | undefined {
  const verb = method.toUpperCase();
  const [rawPath, rawQuery] = path.split('?', 2);
  const mergedQuery: Record<string, unknown> = { ...(query ?? {}) };
  if (rawQuery) {
    for (const [key, value] of new URLSearchParams(rawQuery)) {
      if (!(key in mergedQuery)) mergedQuery[key] = value;
    }
  }
  const segments = (rawPath ?? '')
    .split('/')
    .filter(Boolean)
    .map((segment) => {
      try {
        return decodeURIComponent(segment);
      } catch {
        return segment;
      }
    });
  const s = demoState();
  const record = asRecord(body);
  const [head, second, ...rest] = segments;

  switch (head) {
    case 'wedding-projects': {
      if (!second) {
        if (verb === 'GET') {
          return [clone(s.project), ...[...createdProjects.values()].map(clone)];
        }
        if (verb === 'POST') {
          const created: WeddingProject = {
            id: demoId('project'),
            title: textOf(record.title) ?? 'Kế hoạch cưới mới (demo)',
            groomName: textOf(record.groomName) ?? GROOM,
            brideName: textOf(record.brideName) ?? BRIDE,
            weddingDate: textOf(record.weddingDate) ?? dateAt(WEDDING_OFFSET),
            region: textOf(record.region) ?? 'mien-bac',
            religion: textOf(record.religion) ?? 'khong',
            scale: textOf(record.scale) ?? 'vua',
            budgetTotal: numberOf(record.budgetTotal) ?? 500_000_000,
            myRole: 'owner',
            myPermissions: clone(s.project.myPermissions),
            createdAt: hoursFromNow(0),
          };
          createdProjects.set(created.id, created);
          return clone(created);
        }
        return undefined;
      }
      return projectRoute(s, verb, second, rest, body, mergedQuery);
    }
    case 'calendar': {
      if (verb === 'GET' && second === 'lunar') {
        const date =
          textOf(mergedQuery.date) ??
          textOf(mergedQuery.solar) ??
          textOf(mergedQuery.solarDate) ??
          dateAt(WEDDING_OFFSET);
        return lunarResponse(date);
      }
      return undefined;
    }
    case 'me': {
      if (second === 'notifications') {
        if (verb === 'GET' && rest.length === 0) return clone(s.notifications);
        if (
          (verb === 'POST' || verb === 'PATCH' || verb === 'PUT') &&
          rest[0] === 'read-all'
        ) {
          for (const notification of s.notifications) notification.status = 'read';
          return clone(s.notifications);
        }
        if (
          (verb === 'POST' || verb === 'PATCH' || verb === 'PUT') &&
          rest[0] &&
          (rest[1] === 'read' || rest.length === 1)
        ) {
          const notification = s.notifications.find((row) => row.id === rest[0]);
          if (notification) notification.status = 'read';
          return notification ? clone(notification) : { id: rest[0], status: 'read' };
        }
        if (verb === 'DELETE' && rest[0]) {
          s.notifications = s.notifications.filter((row) => row.id !== rest[0]);
          return { deleted: true, id: rest[0] };
        }
      }
      return undefined;
    }
    case 'quote-requests':
      return quoteRequestRoute(
        s,
        verb,
        second ? [second, ...rest] : [],
        body,
      );
    case 'quotes': {
      if (!second) return undefined;
      const quote = s.quoteRequests
        .flatMap((row) => row.quotes)
        .find((row) => row.id === second);
      if (verb === 'GET' && rest.length === 0) {
        return quote
          ? clone(quote)
          : { ...clone(s.quoteRequests[0]!.quotes[0]!), id: second };
      }
      if (verb === 'POST' && (rest[0] === 'approve' || rest[0] === 'accept')) {
        if (quote) quote.status = 'accepted';
        return quote ? clone(quote) : { id: second, status: 'accepted' };
      }
      if (verb === 'POST' && (rest[0] === 'reject' || rest[0] === 'decline')) {
        if (quote) quote.status = 'declined';
        return quote ? clone(quote) : { id: second, status: 'declined' };
      }
      return undefined;
    }
    case 'bookings':
      return bookingRoute(s, verb, second ? [second, ...rest] : [], body, mergedQuery);
    case 'holds':
      return holdRoute(s, verb, second ? [second, ...rest] : [], body);
    case 'contracts':
      return contractRoute(s, verb, second ? [second, ...rest] : [], body);
    case 'receivables': {
      if (!second) return undefined;
      const owner = s.bookings.find((row) =>
        row.schedule.some((item) => item.id === second),
      );
      const item = owner?.schedule.find((row) => row.id === second);
      if (verb === 'GET' && rest[0] === 'vietqr') {
        const amountVnd = item
          ? Math.max(0, (item.amountVnd ?? 0) - (item.paidVnd ?? 0))
          : 1_000_000;
        return {
          payload: `DEMO-VIETQR|${item?.reconciliationCode ?? 'DEMO'}|${amountVnd}`,
          reconciliationCode: item?.reconciliationCode ?? 'DEMO-PAYMENT',
          amountVnd,
          bankBin: null,
          bankAccountNo: '0000 0000 (demo)',
          bankAccountName: item?.vendorName ?? 'Nhà cung cấp (demo)',
        } satisfies VietQrInfo;
      }
      if (verb === 'POST' && rest[0] === 'manual-payments') {
        const amountVnd = numberOf(record.amountVnd) ?? 0;
        if (item) {
          item.paidVnd = Math.min(
            item.amountVnd ?? amountVnd,
            (item.paidVnd ?? 0) + amountVnd,
          );
          item.status =
            item.paidVnd >= (item.amountVnd ?? 0) ? 'paid' : 'partially_paid';
          if (owner) {
            owner.detail.paidVnd = owner.schedule.reduce(
              (total, row) => total + (row.paidVnd ?? 0),
              0,
            );
            if (owner.detail.paymentsSummary) {
              owner.detail.paymentsSummary.paidVnd = owner.detail.paidVnd;
              owner.detail.paymentsSummary.remainingVnd = Math.max(
                0,
                (owner.detail.totalVnd ?? 0) - owner.detail.paidVnd,
              );
            }
          }
        }
        return {
          id: demoId('manual-payment'),
          receivableId: second,
          amountVnd,
          method: textOf(record.method) ?? 'transfer',
          evidenceNote: textOf(record.evidenceNote) ?? null,
          payerName: textOf(record.payerName) ?? BRIDE,
          status: 'recorded',
          createdAt: hoursFromNow(0),
        };
      }
      return undefined;
    }
    case 'waitlist-entries': {
      if (verb === 'POST' && !second) {
        return {
          id: demoId('waitlist'),
          organizationId: textOf(record.organizationId) ?? 'demo-org-venue',
          resourceId: textOf(record.resourceId) ?? null,
          desiredStartsAt:
            textOf(record.desiredStartsAt) ?? dateTimeAt(WEDDING_OFFSET, '11:00'),
          desiredEndsAt:
            textOf(record.desiredEndsAt) ?? dateTimeAt(WEDDING_OFFSET, '14:00'),
          note: textOf(record.note) ?? null,
          status: 'waiting',
        } satisfies WaitlistEntry;
      }
      if (verb === 'GET' && !second) return [];
      return undefined;
    }
    case 'coupons': {
      if ((verb === 'GET' || verb === 'POST') && second === 'validate') {
        const code = (
          textOf(mergedQuery.code) ??
          textOf(record.code) ??
          ''
        ).toUpperCase();
        const amountVnd =
          numberOf(mergedQuery.amountVnd) ?? numberOf(record.amountVnd) ?? 10_000_000;
        if (code === 'DEMO10') {
          return {
            valid: true,
            discountVnd: Math.min(Math.round(amountVnd * 0.1), 2_000_000),
            reason: 'Mã demo giảm 10%, tối đa 2.000.000 ₫.',
          } satisfies CouponValidation;
        }
        if (code === 'WEDDING5') {
          return {
            valid: true,
            discountVnd: Math.min(Math.round(amountVnd * 0.05), 1_000_000),
            reason: 'Mã demo giảm 5%, tối đa 1.000.000 ₫.',
          } satisfies CouponValidation;
        }
        return {
          valid: false,
          discountVnd: 0,
          reason: 'Mã không thuộc bản demo. Thử DEMO10 hoặc WEDDING5.',
        } satisfies CouponValidation;
      }
      return undefined;
    }
    case 'message-threads': {
      if (verb === 'GET' && !second) {
        return s.threads.map((row) => clone(row.thread));
      }
      if (!second) return undefined;
      const row =
        s.threads.find((entry) => entry.thread.id === second) ?? s.threads[0]!;
      if (verb === 'GET' && rest[0] === 'messages') return clone(row.messages);
      if (verb === 'POST' && rest[0] === 'messages') {
        const message: ThreadMessage = {
          id: demoId('message'),
          body: textOf(record.body) ?? 'Tin nhắn demo.',
          senderName: BRIDE,
          senderUserId: MEMBER_IDS.anh,
          mine: true,
          isMine: true,
          createdAt: hoursFromNow(0),
        };
        row.messages.push(message);
        row.thread.lastMessageAt = message.createdAt;
        row.thread.lastMessagePreview = message.body;
        row.thread.unreadCount = 0;
        return clone(message);
      }
      return undefined;
    }
    case 'ai': {
      if (verb === 'POST' && second === 'assistant' && rest[0] === 'messages') {
        return aiReply(s, textOf(record.message) ?? '');
      }
      if (second === 'import-suggestions') {
        if (verb === 'POST' && rest.length === 0) {
          const text = textOf(record.text) ?? '';
          const items = text
            .split(/\r?\n/)
            .map((line) => line.trim())
            .filter(Boolean)
            .slice(0, 10)
            .map((line) => ({ name: line, note: 'Gợi ý nhập liệu demo' }));
          return {
            id: demoId('import-suggestion'),
            kind: textOf(record.kind) ?? 'guests',
            status: 'pending',
            items: items.length > 0 ? items : [{ name: 'Dòng mẫu (demo)' }],
          } satisfies ImportSuggestion;
        }
        if (verb === 'POST' && rest[1] === 'approve') {
          return {
            id: rest[0] ?? demoId('import-suggestion'),
            kind: textOf(record.kind) ?? 'guests',
            status: 'approved',
            items: [],
          } satisfies ImportSuggestion;
        }
        if (verb === 'GET' && rest[0]) {
          return {
            id: rest[0],
            kind: 'guests',
            status: 'pending',
            items: [{ name: 'Dòng mẫu (demo)' }],
          } satisfies ImportSuggestion;
        }
      }
      return undefined;
    }
    case 'favorites': {
      // Alias without a project prefix, for callers that use it.
      return projectRoute(
        s,
        verb,
        PROJECT_ID,
        ['favorites', ...(second ? [second, ...rest] : [])],
        body,
        mergedQuery,
      );
    }
    default:
      return undefined;
  }
}
