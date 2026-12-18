/**
 * Shared labels and formatters for the couple planning area (GĐ1).
 * Vietnamese user-facing text, English identifiers.
 */

export const regionOptions = [
  { label: 'Miền Bắc', value: 'mien-bac' },
  { label: 'Miền Trung', value: 'mien-trung' },
  { label: 'Miền Nam', value: 'mien-nam' },
];

export const religionOptions = [
  { label: 'Không theo tôn giáo / truyền thống', value: 'khong' },
  { label: 'Phật giáo', value: 'phat-giao' },
  { label: 'Công giáo', value: 'cong-giao' },
  { label: 'Tin Lành', value: 'protestant' },
  { label: 'Cao Đài', value: 'cao_dai' },
  { label: 'Hoà Hảo', value: 'hoa_hao' },
  { label: 'Khác', value: 'other' },
];

export const scaleOptions = [
  { label: 'Nhỏ, thân mật', value: 'nho' },
  { label: 'Trung bình', value: 'vua' },
  { label: 'Lớn', value: 'lon' },
];

export const eventKindOptions = [
  { label: 'Dạm ngõ', value: 'dam_ngo' },
  { label: 'Ăn hỏi', value: 'an_hoi' },
  { label: 'Lễ gia tiên', value: 'gia_tien' },
  { label: 'Rước dâu', value: 'ruoc_dau' },
  { label: 'Tiệc nhà gái', value: 'tiec_nha_gai' },
  { label: 'Tiệc nhà trai', value: 'tiec_nha_trai' },
  { label: 'Báo hỷ', value: 'bao_hy' },
  { label: 'Lại mặt', value: 'lai_mat' },
  { label: 'Khác', value: 'other' },
];

export const checklistStatusOptions = [
  { label: 'Chưa làm', value: 'todo' },
  { label: 'Đang làm', value: 'doing' },
  { label: 'Đã xong', value: 'done' },
];

export const payerOptions = [
  { label: 'Nhà trai', value: 'groom_family' },
  { label: 'Nhà gái', value: 'bride_family' },
  { label: 'Cặp đôi', value: 'couple' },
  { label: 'Chia sẻ hai nhà', value: 'shared' },
];

export const sideOptions = [
  { label: 'Nhà trai', value: 'groom' },
  { label: 'Nhà gái', value: 'bride' },
  { label: 'Cả hai nhà', value: 'both' },
];

export const priorityOptions = [
  { label: 'Bắt buộc mời', value: 'must' },
  { label: 'Nên mời', value: 'should' },
  { label: 'Tuỳ chọn', value: 'optional' },
];

export const rsvpStatusOptions = [
  { label: 'Chưa phản hồi', value: 'pending' },
  { label: 'Tham dự', value: 'attending' },
  { label: 'Không tham dự', value: 'declined' },
];

export const roleOptions = [
  { label: 'Chủ kế hoạch', value: 'owner' },
  { label: 'Bạn đời', value: 'partner' },
  { label: 'Gia đình', value: 'family' },
];

export const permissionOptions = [
  { label: 'Không xem', value: 'khong' },
  { label: 'Chỉ xem', value: 'view' },
  { label: 'Được sửa', value: 'edit' },
];

export const permissionSections = [
  { key: 'guests', label: 'Khách mời' },
  { key: 'checklist', label: 'Checklist' },
  { key: 'schedule', label: 'Lịch trình / sự kiện' },
  { key: 'budget', label: 'Ngân sách' },
  { key: 'giftBook', label: 'Sổ tiền mừng' },
  { key: 'documents', label: 'Tài liệu' },
] as const;

export const giftKindOptions = [
  { label: 'Tiền mặt', value: 'cash' },
  { label: 'Chuyển khoản', value: 'transfer' },
  { label: 'Vàng', value: 'gold' },
  { label: 'Quà', value: 'gift' },
];

export const documentKindOptions = [
  { label: 'Giấy tờ pháp lý', value: 'paperwork' },
  { label: 'Hợp đồng', value: 'contract' },
  { label: 'Báo giá', value: 'quote' },
  { label: 'Hoá đơn', value: 'invoice' },
  { label: 'Khác', value: 'other' },
];

export const documentStatusOptions = [
  { label: 'Chưa chuẩn bị', value: 'todo' },
  { label: 'Đã sẵn sàng', value: 'ready' },
  { label: 'Đã hoàn tất', value: 'done' },
];

export const moodboardKindOptions = [
  { label: 'Hình ảnh', value: 'image' },
  { label: 'Màu sắc', value: 'color' },
  { label: 'Ghi chú', value: 'note' },
  { label: 'Quyết định', value: 'decision' },
];

export const vendorStatusOptions = [
  { label: 'Chưa tìm', value: 'todo' },
  { label: 'Đã lọc danh sách', value: 'shortlisted' },
  { label: 'Đã có báo giá', value: 'quoted' },
  { label: 'Đã đặt', value: 'booked' },
  { label: 'Đã hoàn tất', value: 'done' },
];

export const scenarioOptions = [
  { label: 'Dự kiến', value: 'expected' },
  { label: 'Chắc chắn (đã xác nhận)', value: 'guaranteed' },
  { label: 'Dự phòng', value: 'reserve' },
];

export const moderationOptions = [
  { label: 'Chờ duyệt', value: 'pending' },
  { label: 'Đã duyệt', value: 'approved' },
  { label: 'Đã ẩn', value: 'hidden' },
];

function labelOf(
  options: Array<{ label: string; value: string }>,
  value?: string | null,
): string {
  if (!value) return '—';
  return options.find((option) => option.value === value)?.label ?? value;
}

export const regionLabel = (v?: string | null) => labelOf(regionOptions, v);
export const religionLabel = (v?: string | null) => labelOf(religionOptions, v);
export const scaleLabel = (v?: string | null) => labelOf(scaleOptions, v);
export const eventKindLabel = (v?: string | null) => labelOf(eventKindOptions, v);
export const checklistStatusLabel = (v?: string | null) =>
  labelOf(checklistStatusOptions, v);
export const payerLabel = (v?: string | null) => labelOf(payerOptions, v);
export const sideLabel = (v?: string | null) => labelOf(sideOptions, v);
export const priorityLabel = (v?: string | null) => labelOf(priorityOptions, v);
export const rsvpStatusLabel = (v?: string | null) => labelOf(rsvpStatusOptions, v);
export const roleLabel = (v?: string | null) => labelOf(roleOptions, v);
export const permissionLabel = (v?: string | null) => labelOf(permissionOptions, v);
export const giftKindLabel = (v?: string | null) => labelOf(giftKindOptions, v);
export const documentKindLabel = (v?: string | null) =>
  labelOf(documentKindOptions, v);
export const documentStatusLabel = (v?: string | null) =>
  labelOf(documentStatusOptions, v);
export const moodboardKindLabel = (v?: string | null) =>
  labelOf(moodboardKindOptions, v);
export const vendorStatusLabel = (v?: string | null) =>
  labelOf(vendorStatusOptions, v);
export const scenarioLabel = (v?: string | null) => labelOf(scenarioOptions, v);
export const moderationLabel = (v?: string | null) => labelOf(moderationOptions, v);

/** Integer VND, e.g. 1500000 -> "1.500.000 ₫". Null renders as an em dash. */
export function formatMoney(value?: number | null): string {
  if (value === null || value === undefined || Number.isNaN(value)) return '—';
  return `${new Intl.NumberFormat('vi-VN').format(value)} ₫`;
}

/** Parse an ISO date or datetime; date-only strings stay in local time. */
export function parseDate(value?: string | null): Date | null {
  if (!value) return null;
  const date =
    value.length === 10 ? new Date(`${value}T00:00:00`) : new Date(value);
  return Number.isNaN(date.getTime()) ? null : date;
}

export function formatDate(value?: string | null): string {
  const date = parseDate(value);
  if (!date) return '—';
  return new Intl.DateTimeFormat('vi-VN', {
    weekday: 'short',
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    timeZone: 'Asia/Saigon',
  }).format(date);
}

export function formatDateTime(value?: string | null): string {
  const date = parseDate(value);
  if (!date) return '—';
  return new Intl.DateTimeFormat('vi-VN', {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
    timeZone: 'Asia/Saigon',
  }).format(date);
}

export function formatTime(value?: string | null): string {
  const date = parseDate(value);
  if (!date) return '';
  return new Intl.DateTimeFormat('vi-VN', {
    hour: '2-digit',
    minute: '2-digit',
    timeZone: 'Asia/Saigon',
  }).format(date);
}

/** ISO -> value for <input type="date">. */
export function toDateInput(value?: string | null): string {
  if (!value) return '';
  if (value.length === 10) return value;
  const date = parseDate(value);
  if (!date) return '';
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

/** ISO -> value for <input type="datetime-local"> (local wall clock). */
export function toDateTimeInput(value?: string | null): string {
  const date = parseDate(value);
  if (!date) return '';
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

/** datetime-local value -> ISO string, or undefined when empty. */
export function fromDateTimeInput(value: string): string | undefined {
  if (!value) return undefined;
  const date = new Date(value);
  return Number.isNaN(date.getTime()) ? undefined : date.toISOString();
}

export function todayInput(): string {
  return toDateInput(new Date().toISOString());
}

/** Whole days from today until the given date (negative when past). */
export function daysUntil(value?: string | null): number | null {
  const date = parseDate(value);
  if (!date) return null;
  const start = new Date();
  start.setHours(0, 0, 0, 0);
  const target = new Date(date);
  target.setHours(0, 0, 0, 0);
  return Math.round((target.getTime() - start.getTime()) / 86_400_000);
}

export function lunarText(lunar?: {
  day: number;
  month: number;
  year: number;
  leap?: boolean;
} | null): string {
  if (!lunar) return '—';
  return `Ngày ${lunar.day} tháng ${lunar.month}${lunar.leap ? ' nhuận' : ''} năm ${lunar.year} âm lịch`;
}

/** Human message for any thrown error, preferring the API envelope text. */
export function errorMessage(error: unknown, fallback: string): string {
  if (error instanceof ApiError) return error.message;
  if (error instanceof Error && error.message) return error.message;
  return fallback;
}

export function isForbidden(error: unknown): boolean {
  return error instanceof ApiError && error.status === 403;
}

export function isNotFound(error: unknown): boolean {
  return error instanceof ApiError && error.status === 404;
}

/** Optional number from a form field: empty/invalid becomes undefined. */
export function optionalNumber(value: unknown): number | undefined {
  if (value === '' || value === null || value === undefined) return undefined;
  const parsed = Number(value);
  return Number.isFinite(parsed) ? Math.trunc(parsed) : undefined;
}

/** Trimmed optional string: empty becomes undefined. */
export function optionalText(value: string): string | undefined {
  const trimmed = value.trim();
  return trimmed === '' ? undefined : trimmed;
}
