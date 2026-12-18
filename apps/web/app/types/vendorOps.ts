/** Vendor operations (GĐ4, features #73-#94) API shapes. */
export type OpsRecord = Record<string, unknown> & { id?: string };

export interface OpsList {
  items: OpsRecord[];
}

export interface GalleryPhoto {
  id: string;
  url: string;
  caption?: string;
  watermark?: boolean;
}

export interface PhotoGallery {
  id: string;
  bookingId: string;
  photos: GalleryPhoto[];
  includedSelectionCount: number;
  maxSelectionCount?: number | null;
  extraPhotoPriceVnd?: number | null;
  selection: string[];
  comments: Record<string, string>;
  selectedCount?: number;
  extraCount?: number;
  extraChargeVnd?: number;
  expiresAt?: string;
  galleryToken?: string;
  galleryPath?: string;
}

export const CRM_STATUS_LABELS: Record<string, string> = {
  new: 'Mới',
  contacted: 'Đã liên hệ',
  consulting: 'Đang tư vấn',
  quoted: 'Đã báo giá',
  won: 'Đã chốt',
  lost: 'Đã mất',
};

export const GARMENT_STATUS_LABELS: Record<string, string> = {
  available: 'Sẵn sàng',
  reserved: 'Đã giữ',
  rented_out: 'Đang cho thuê',
  cleaning: 'Đang giặt ủi',
  alteration: 'Đang sửa size',
  maintenance: 'Bảo trì',
  retired: 'Ngừng dùng',
};

export function formatVnd(value: unknown): string {
  const amount = typeof value === 'number' ? value : Number(value ?? 0);
  return `${amount.toLocaleString('vi-VN')} ₫`;
}

export function formatOpsDateTime(value: unknown): string {
  if (typeof value !== 'string' || !value) return '—';
  const date = new Date(value);
  return Number.isNaN(date.getTime())
    ? value
    : date.toLocaleString('vi-VN', { hour12: false });
}
