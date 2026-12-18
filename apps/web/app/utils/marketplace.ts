import type { Coupon } from '~/types/marketplace';

/**
 * Shared labels and formatters for the marketplace area (GĐ2).
 * Vietnamese user-facing text, English identifiers. Money formatting is
 * reused from utils/planning (`formatMoney`, auto-imported).
 */

export const vendorSortOptions = [
  { label: 'Đề xuất', value: 'recommended' },
  { label: 'Giá thấp đến cao', value: 'price_asc' },
  { label: 'Giá cao đến thấp', value: 'price_desc' },
  { label: 'Đánh giá cao nhất', value: 'rating' },
];

export const ratingOptions = [
  { label: 'Mọi đánh giá', value: '' },
  { label: 'Từ 3 sao', value: '3' },
  { label: 'Từ 4 sao', value: '4' },
  { label: 'Từ 4,5 sao', value: '4.5' },
];

/** Style chips are free-form on the backend; these are filter shortcuts. */
export const styleOptions = [
  { label: 'Mọi phong cách', value: '' },
  { label: 'Truyền thống', value: 'truyen-thong' },
  { label: 'Hiện đại', value: 'hien-dai' },
  { label: 'Tối giản', value: 'toi-gian' },
  { label: 'Vintage', value: 'vintage' },
  { label: 'Sang trọng', value: 'sang-trong' },
  { label: 'Ngoài trời', value: 'ngoai-troi' },
  { label: 'Hàn Quốc', value: 'han-quoc' },
  { label: 'Châu Âu', value: 'chau-au' },
];

const styleLabels: Record<string, string> = Object.fromEntries(
  styleOptions.filter((option) => option.value).map((o) => [o.value, o.label]),
);

export function styleLabel(style?: string | null): string {
  if (!style) return '';
  return styleLabels[style] ?? prettifySlug(style);
}

/** "ha-noi" -> "Ha noi"; plain names (with spaces/diacritics) pass through. */
export function prettifySlug(value: string): string {
  if (!/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(value)) return value;
  const text = value.replace(/-/g, ' ');
  return text.charAt(0).toUpperCase() + text.slice(1);
}

/** Resolve a category/province code through a label map, else show it raw. */
export function codeLabel(
  map: Record<string, string> | undefined,
  code?: string | null,
): string {
  if (!code) return '';
  return map?.[code] ?? prettifySlug(code);
}

/** Build a code -> Vietnamese name map from reference-data rows. */
export function labelMap(
  rows: Array<{ code: string; nameVi: string }> | null | undefined,
): Record<string, string> {
  return Object.fromEntries((rows ?? []).map((row) => [row.code, row.nameVi]));
}

export function ratingText(
  average?: number | null,
  count?: number | null,
): string {
  if (average === null || average === undefined || !count) {
    return 'Chưa có đánh giá';
  }
  const rounded = Math.round(average * 10) / 10;
  return `${String(rounded).replace('.', ',')} (${count} đánh giá)`;
}

export function priceFromText(priceFromVnd?: number | null): string {
  if (priceFromVnd === null || priceFromVnd === undefined) {
    return 'Liên hệ để biết giá';
  }
  return `Giá từ ${formatMoney(priceFromVnd)}`;
}

export function priceRangeText(
  from?: number | null,
  to?: number | null,
  unit?: string | null,
): string {
  const suffix = unit ? ` / ${unit}` : '';
  if (from !== null && from !== undefined && to !== null && to !== undefined) {
    return from === to
      ? `${formatMoney(from)}${suffix}`
      : `${formatMoney(from)} – ${formatMoney(to)}${suffix}`;
  }
  if (from !== null && from !== undefined) {
    return `Từ ${formatMoney(from)}${suffix}`;
  }
  if (to !== null && to !== undefined) return `Đến ${formatMoney(to)}${suffix}`;
  return 'Liên hệ để biết giá';
}

export function discountText(coupon: Coupon): string {
  const value = coupon.discountValue;
  if (value === null || value === undefined) return coupon.title ?? 'Ưu đãi';
  const type = (coupon.discountType ?? '').toLowerCase();
  if (type.includes('percent') || type === '%') {
    const cap =
      coupon.maxDiscountVnd !== null && coupon.maxDiscountVnd !== undefined
        ? ` (tối đa ${formatMoney(coupon.maxDiscountVnd)})`
        : '';
    return `Giảm ${value}%${cap}`;
  }
  return `Giảm ${formatMoney(value)}`;
}

const couponKindLabels: Record<string, string> = {
  standard: 'Mã ưu đãi',
  empty_slot: 'Ưu đãi lịch trống',
  empty_slot_offer: 'Ưu đãi lịch trống',
  first_order: 'Ưu đãi đơn đầu',
  seasonal: 'Ưu đãi theo mùa',
};

export function couponKindLabel(kind?: string | null): string {
  if (!kind) return 'Mã ưu đãi';
  return couponKindLabels[kind] ?? prettifySlug(kind);
}

const quoteRequestStatusLabels: Record<string, string> = {
  open: 'Đang chờ báo giá',
  pending: 'Đang chờ báo giá',
  sent: 'Đã gửi yêu cầu',
  responded: 'Đã có phản hồi',
  quoted: 'Đã có báo giá',
  closed: 'Đã đóng',
  cancelled: 'Đã huỷ',
  canceled: 'Đã huỷ',
  expired: 'Đã hết hạn',
  booked: 'Đã đặt dịch vụ',
};

export function quoteRequestStatusLabel(status?: string | null): string {
  if (!status) return '—';
  return quoteRequestStatusLabels[status] ?? prettifySlug(status);
}

const leadStatusLabels: Record<string, string> = {
  new: 'Mới',
  pending: 'Chờ xử lý',
  seen: 'Đã xem',
  contacted: 'Đã liên hệ',
  responded: 'Đã phản hồi',
  quoted: 'Đã gửi báo giá',
  accepted: 'Đã chấp nhận',
  declined: 'Đã từ chối',
  rejected: 'Đã từ chối',
  expired: 'Đã hết hạn',
  cancelled: 'Đã huỷ',
  canceled: 'Đã huỷ',
  won: 'Đã chốt',
  lost: 'Không chốt',
  closed: 'Đã đóng',
};

export function leadStatusLabel(status?: string | null): string {
  if (!status) return '—';
  return leadStatusLabels[status] ?? prettifySlug(status);
}

/** Lead statuses a vendor may set from the inbox (backend validates). */
/** Backend PATCH enum for lead status: seen | responded | declined | closed. */
export const leadStatusOptions = [
  { label: 'Đã xem', value: 'seen' },
  { label: 'Đã phản hồi', value: 'responded' },
  { label: 'Đã từ chối', value: 'declined' },
  { label: 'Đã đóng', value: 'closed' },
];

const quoteStatusLabels: Record<string, string> = {
  active: 'Đang hiệu lực',
  draft: 'Bản nháp',
  sent: 'Đã gửi',
  viewed: 'Đã xem',
  accepted: 'Đã chấp nhận',
  declined: 'Đã từ chối',
  rejected: 'Đã từ chối',
  expired: 'Đã hết hạn',
  superseded: 'Đã có bản mới hơn',
  withdrawn: 'Đã rút lại',
};

export function quoteStatusLabel(status?: string | null): string {
  if (!status) return '—';
  return quoteStatusLabels[status] ?? prettifySlug(status);
}

const verificationStatusLabels: Record<string, string> = {
  draft: 'Chưa xác minh',
  unverified: 'Chưa xác minh',
  pending: 'Đang chờ xác minh',
  in_review: 'Đang chờ xác minh',
  verified: 'Đã xác minh',
  approved: 'Đã xác minh',
  rejected: 'Xác minh bị từ chối',
};

export function verificationStatusLabel(
  status?: string | null,
  verified?: boolean,
): string {
  if (status) return verificationStatusLabels[status] ?? prettifySlug(status);
  return verified ? 'Đã xác minh' : 'Chưa xác minh';
}

const profileStatusLabels: Record<string, string> = {
  draft: 'Bản nháp (chưa công khai)',
  published: 'Đang công khai',
  pending_review: 'Đang chờ duyệt',
  suspended: 'Đang tạm ẩn',
  archived: 'Đã lưu trữ',
};

export function profileStatusLabel(status?: string | null): string {
  if (!status) return 'Chưa công khai';
  return profileStatusLabels[status] ?? prettifySlug(status);
}

/** Freelancer roles are free-form; offer common shortcuts as a filter. */
export const freelancerRoleOptions = [
  { label: 'Mọi vai trò', value: '' },
  { label: 'Nhiếp ảnh gia', value: 'photographer' },
  { label: 'Quay phim', value: 'videographer' },
  { label: 'Trang điểm', value: 'makeup' },
  { label: 'MC', value: 'mc' },
  { label: 'Wedding planner', value: 'planner' },
  { label: 'Trang trí', value: 'decorator' },
  { label: 'DJ / ban nhạc', value: 'musician' },
  { label: 'Đội bê tráp', value: 'be-trap' },
];

const freelancerRoleLabels: Record<string, string> = Object.fromEntries(
  freelancerRoleOptions.filter((o) => o.value).map((o) => [o.value, o.label]),
);

export function freelancerRoleLabel(role?: string | null): string {
  if (!role) return '';
  return freelancerRoleLabels[role] ?? prettifySlug(role);
}

/** Split a comma/newline separated form field into a clean string list. */
export function splitList(value: string): string[] {
  return value
    .split(/[\n,]/)
    .map((item) => item.trim())
    .filter(Boolean);
}

export function joinList(values?: string[] | null): string {
  return (values ?? []).join(', ');
}

/** Response rate may arrive as 0..1 or 0..100; render one decimal percent. */
export function percentText(rate?: number | null): string {
  if (rate === null || rate === undefined || Number.isNaN(rate)) return '—';
  const percent = rate <= 1 ? rate * 100 : rate;
  return `${(Math.round(percent * 10) / 10).toString().replace('.', ',')}%`;
}
