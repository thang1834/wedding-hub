import type {
  FeatureFlag,
  PlanLimits,
  SubscriptionPlan,
} from '~/types/growth';

/**
 * GĐ5 shared helpers. Subscription prices are not decided yet, so every
 * price surface carries this label until the business chốt pricing.
 */
export const ASSUMED_PRICE_LABEL = 'giá giả định — chưa chốt';

/** List endpoints answer either a bare array or `{ items: [...] }`. */
export function growthItems<T>(
  payload: T[] | { items?: T[] } | null | undefined,
): T[] {
  if (Array.isArray(payload)) return payload;
  return payload?.items ?? [];
}

/**
 * Fallback plans shown (clearly labelled) when the pricing API is not
 * reachable yet, so the pricing page never renders empty or invents a
 * decided price.
 */
export const fallbackSubscriptionPlans: SubscriptionPlan[] = [
  {
    code: 'free',
    name: 'Miễn phí',
    priceVnd: 0,
    priceAssumed: true,
    billingPeriod: 'month',
    limits: { branches: 1, staff: 2, listings: 1, leadsPerMonth: 10 },
    features: ['Hồ sơ nhà cung cấp công khai', 'Nhận yêu cầu báo giá cơ bản'],
  },
  {
    code: 'starter',
    name: 'Khởi đầu',
    priceVnd: 199_000,
    priceAssumed: true,
    billingPeriod: 'month',
    limits: { branches: 1, staff: 5, listings: 5, leadsPerMonth: 50 },
    features: ['Mọi tính năng Miễn phí', 'Mã ưu đãi & giờ trống', 'Báo cáo lead'],
  },
  {
    code: 'pro',
    name: 'Chuyên nghiệp',
    priceVnd: 499_000,
    priceAssumed: true,
    billingPeriod: 'month',
    limits: { branches: 3, staff: 15, listings: 20, leadsPerMonth: 200 },
    features: [
      'Mọi tính năng Khởi đầu',
      'Vị trí quảng cáo tài trợ',
      'API & webhook tích hợp',
    ],
  },
  {
    code: 'business',
    name: 'Doanh nghiệp',
    priceVnd: 999_000,
    priceAssumed: true,
    billingPeriod: 'month',
    limits: { branches: 10, staff: 50, listings: 100, leadsPerMonth: 1000 },
    features: [
      'Mọi tính năng Chuyên nghiệp',
      'Nhiều chi nhánh & phân quyền',
      'Hỗ trợ ưu tiên',
    ],
  },
];

export function billingPeriodLabel(period?: string | null): string {
  if (period === 'year' || period === 'yearly' || period === 'annual') {
    return 'năm';
  }
  return 'tháng';
}

export interface PlanLimitRow {
  key: string;
  label: string;
  limit: number | null;
  usage: number | null;
}

const limitLabels: Array<[string, string]> = [
  ['branches', 'Chi nhánh'],
  ['staff', 'Nhân sự'],
  ['listings', 'Tin/gói đăng'],
  ['leadsPerMonth', 'Lead mỗi tháng'],
];

/** Limit rows for a plan, optionally paired with current usage. */
export function planLimitRows(
  limits?: PlanLimits | null,
  usage?: Record<string, unknown> | null,
): PlanLimitRow[] {
  const usageKey: Record<string, string> = {
    branches: 'branches',
    staff: 'staff',
    listings: 'listings',
    leadsPerMonth: 'leadsThisMonth',
  };
  return limitLabels.map(([key, label]) => {
    const rawLimit = limits?.[key];
    const rawUsage = usage?.[usageKey[key] ?? key];
    return {
      key,
      label,
      limit: typeof rawLimit === 'number' ? rawLimit : null,
      usage: typeof rawUsage === 'number' ? rawUsage : null,
    };
  });
}

export function limitText(value: number | null): string {
  return value === null ? 'Không giới hạn' : String(value);
}

/** Feature flags may arrive as a list or as a `{ key: enabled }` map. */
export function normalizeFeatureFlags(payload: unknown): FeatureFlag[] {
  const items = growthItems<FeatureFlag>(
    payload as FeatureFlag[] | { items?: FeatureFlag[] },
  );
  if (items.length > 0) {
    return items
      .filter((item) => item && typeof item.key === 'string')
      .map((item) => ({ ...item, enabled: Boolean(item.enabled) }));
  }
  const record =
    payload && typeof payload === 'object'
      ? ((payload as { flags?: unknown }).flags ?? payload)
      : null;
  if (record && typeof record === 'object' && !Array.isArray(record)) {
    return Object.entries(record as Record<string, unknown>)
      .filter(([, value]) => typeof value === 'boolean')
      .map(([key, value]) => ({ key, enabled: value as boolean }));
  }
  return [];
}

export interface GrowthStatRow {
  label: string;
  value: string;
}

function statValue(value: unknown): string | null {
  if (typeof value === 'number') {
    return new Intl.NumberFormat('vi-VN').format(value);
  }
  if (typeof value === 'string' && value.trim()) return value;
  if (typeof value === 'boolean') return value ? 'Có' : 'Không';
  return null;
}

/**
 * Flatten a report object (executive report, market analytics, partner
 * statement) into label/value rows. Money-ish keys render as VND; nested
 * objects flatten one level with a prefixed label. Unknown shapes still
 * render something honest instead of an empty panel.
 */
export function growthStatRows(
  payload: unknown,
  labels: Record<string, string> = {},
): GrowthStatRow[] {
  if (!payload || typeof payload !== 'object') return [];
  const rows: GrowthStatRow[] = [];
  for (const [key, value] of Object.entries(
    payload as Record<string, unknown>,
  )) {
    if (Array.isArray(value)) {
      rows.push({ label: labels[key] ?? key, value: `${value.length} mục` });
      continue;
    }
    if (value && typeof value === 'object') {
      for (const [subKey, subValue] of Object.entries(
        value as Record<string, unknown>,
      )) {
        const text = statValue(subValue);
        if (text !== null) {
          rows.push({
            label: `${labels[key] ?? key} · ${labels[subKey] ?? subKey}`,
            value:
              /vnd|revenue|amount|total/i.test(subKey) &&
              typeof subValue === 'number'
                ? formatMoney(subValue)
                : text,
          });
        }
      }
      continue;
    }
    const text = statValue(value);
    if (text !== null) {
      rows.push({
        label: labels[key] ?? key,
        value:
          /vnd|revenue|amount|total/i.test(key) && typeof value === 'number'
            ? formatMoney(value)
            : text,
      });
    }
  }
  return rows;
}

/** Vietnamese labels for the common GĐ5 status strings. */
export function growthStatusLabel(status?: string | null): string {
  const labels: Record<string, string> = {
    active: 'Đang hoạt động',
    trialing: 'Đang dùng thử',
    trial: 'Đang dùng thử',
    past_due: 'Quá hạn thanh toán',
    cancelled: 'Đã hủy',
    canceled: 'Đã hủy',
    pending: 'Đang chờ',
    approved: 'Đã duyệt',
    rejected: 'Đã từ chối',
    confirmed: 'Đã xác nhận',
    dismissed: 'Đã bỏ qua',
    open: 'Đang mở',
    closed: 'Đã đóng',
    paid: 'Đã thanh toán',
    unpaid: 'Chưa thanh toán',
    failed: 'Thất bại',
    delivered: 'Đã gửi',
    queued: 'Đang xếp hàng',
    in_progress: 'Đang xử lý',
    done: 'Hoàn thành',
    scheduled: 'Đã lên lịch',
    running: 'Đang chạy',
    ended: 'Đã kết thúc',
  };
  if (!status) return '—';
  return labels[status] ?? status;
}
