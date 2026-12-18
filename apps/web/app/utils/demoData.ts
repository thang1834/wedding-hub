import type {
  GuideDetail,
  VendorDetail,
  VendorListResponse,
} from '~/types/marketplace';
import type { PublicInvitation, PublicWeddingPage } from '~/types/planning';

/**
 * Labelled sample data for demo mode only (NUXT_PUBLIC_DEMO_MODE=true,
 * e.g. the GitHub Pages preview). Every record is marked isDemo / named
 * "(demo)" and prices are illustrative, so nothing here can be mistaken
 * for a real listing. Normal builds never read this module's data:
 * pages only fall back to it when isDemoMode() is true.
 */

export const DEMO_WEDDING_SLUG = 'minh-anh-demo';
export const DEMO_INVITATION_TOKEN = 'demo';

export const demoVendors: VendorDetail[] = [
  {
    id: 'demo-vendor-studio',
    organizationId: 'demo-org-studio',
    slug: 'studio-anh-cuoi-demo',
    name: 'Studio Ánh Sáng (demo)',
    intro:
      'Hồ sơ mẫu: studio chụp ảnh cưới phong cách tự nhiên, ekip đi tỉnh. Đây là dữ liệu demo, không phải nhà cung cấp thật.',
    description:
      'Trang mẫu để xem trước giao diện hồ sơ nhà cung cấp: portfolio, gói dịch vụ, giá tham khảo và đánh giá mẫu đều là dữ liệu demo.',
    categories: ['studio', 'photo-video'],
    province: 'ha-noi',
    district: 'Cầu Giấy',
    serviceAreas: ['ha-noi', 'bac-ninh', 'hung-yen'],
    styles: ['natural', 'editorial'],
    priceFromVnd: 8_900_000,
    ratingAverage: 4.8,
    ratingCount: 12,
    verified: false,
    featured: false,
    isDemo: true,
    availabilityEnabled: true,
    address: 'Địa chỉ mẫu, Cầu Giấy',
    openingHours: '08:00–20:00 hằng ngày (mẫu)',
    cancellationSummary: 'Chính sách mẫu: đổi lịch miễn phí trước 14 ngày.',
    portfolio: [],
    packages: [
      {
        id: 'demo-pkg-studio-1',
        name: 'Gói chụp studio (demo)',
        category: 'studio',
        priceFromVnd: 8_900_000,
        priceToVnd: 12_900_000,
        unit: 'gói',
        includes: ['2 trang phục', 'Album 30 trang', 'File gốc đã chỉnh màu'],
        excludes: ['Chi phí di chuyển ngoài Hà Nội'],
        description: 'Giá mẫu minh họa, chưa phải báo giá thật.',
      },
      {
        id: 'demo-pkg-studio-2',
        name: 'Gói phóng sự ngày cưới (demo)',
        category: 'photo-video',
        priceFromVnd: 14_900_000,
        unit: 'ngày',
        includes: ['1 quay phim + 1 chụp ảnh', 'Video highlight 3–5 phút'],
        excludes: ['In ấn phát sinh'],
        description: 'Giá mẫu minh họa, chưa phải báo giá thật.',
      },
    ],
    coupons: [
      {
        id: 'demo-coupon-1',
        code: 'DEMO10',
        title: 'Mã mẫu giảm 10% (demo)',
        discountType: 'percent',
        discountValue: 10,
      },
    ],
    reviews: [
      {
        id: 'demo-review-1',
        rating: 5,
        body: 'Đánh giá mẫu để xem trước giao diện.',
        authorName: 'Cặp đôi mẫu',
        reply: 'Cảm ơn bạn (phản hồi mẫu).',
      },
    ],
  },
  {
    id: 'demo-vendor-venue',
    organizationId: 'demo-org-venue',
    slug: 'nha-hang-tiec-cuoi-demo',
    name: 'Nhà hàng Tiệc Cưới Hoa Sen (demo)',
    intro:
      'Hồ sơ mẫu: sảnh tiệc 40 bàn, thực đơn theo vùng miền. Dữ liệu demo, không phải nhà cung cấp thật.',
    categories: ['venue', 'catering'],
    province: 'ho-chi-minh',
    district: 'Quận 7',
    serviceAreas: ['ho-chi-minh', 'dong-nai', 'binh-duong'],
    styles: ['classic'],
    priceFromVnd: 3_500_000,
    ratingAverage: 4.6,
    ratingCount: 8,
    isDemo: true,
    availabilityEnabled: true,
    packages: [
      {
        id: 'demo-pkg-venue-1',
        name: 'Thực đơn mẫu 8 món (demo)',
        category: 'venue',
        priceFromVnd: 3_500_000,
        unit: 'bàn',
        includes: ['Sảnh + âm thanh ánh sáng cơ bản', 'Bánh cưới mẫu'],
        excludes: ['Đồ uống có cồn'],
        description: 'Giá mẫu minh họa theo bàn.',
      },
    ],
    reviews: [],
  },
  {
    id: 'demo-vendor-makeup',
    organizationId: 'demo-org-makeup',
    slug: 'trang-diem-co-dau-demo',
    name: 'Makeup Ngọc Anh (demo)',
    intro:
      'Hồ sơ mẫu: trang điểm cô dâu và mẹ, thử makeup trước ngày cưới. Dữ liệu demo.',
    categories: ['makeup'],
    province: 'da-nang',
    district: 'Hải Châu',
    styles: ['natural', 'korean'],
    priceFromVnd: 1_500_000,
    ratingAverage: 4.9,
    ratingCount: 21,
    isDemo: true,
    packages: [],
    reviews: [],
  },
  {
    id: 'demo-vendor-dress',
    organizationId: 'demo-org-dress',
    slug: 'vay-cuoi-ao-dai-demo',
    name: 'Váy cưới & Áo dài An Nhiên (demo)',
    intro:
      'Hồ sơ mẫu: thuê váy cưới, áo dài ăn hỏi và vest chú rể. Dữ liệu demo.',
    categories: ['bridal-dress'],
    province: 'ha-noi',
    district: 'Ba Đình',
    styles: ['classic', 'minimal'],
    priceFromVnd: 2_900_000,
    ratingAverage: 4.7,
    ratingCount: 15,
    isDemo: true,
    packages: [],
    reviews: [],
  },
  {
    id: 'demo-vendor-decor',
    organizationId: 'demo-org-decor',
    slug: 'trang-tri-planner-demo',
    name: 'Trang trí & Planner Mộc (demo)',
    intro:
      'Hồ sơ mẫu: trang trí gia tiên, cổng hoa và điều phối ngày cưới. Dữ liệu demo.',
    categories: ['decor-planner', 'flowers'],
    province: 'bac-ninh',
    district: 'TP. Bắc Ninh',
    styles: ['rustic', 'traditional'],
    priceFromVnd: 6_000_000,
    ratingAverage: 4.5,
    ratingCount: 6,
    isDemo: true,
    packages: [],
    reviews: [],
  },
  {
    id: 'demo-vendor-trap',
    organizationId: 'demo-org-trap',
    slug: 'trap-le-vat-demo',
    name: 'Tráp lễ vật Song Hỷ (demo)',
    intro:
      'Hồ sơ mẫu: tráp ăn hỏi 5/7/9 lễ, đội bê tráp đồng phục. Dữ liệu demo.',
    categories: ['trap-le-vat', 'be-trap'],
    province: 'hai-phong',
    district: 'Ngô Quyền',
    styles: ['traditional'],
    priceFromVnd: 4_500_000,
    ratingAverage: 4.8,
    ratingCount: 9,
    isDemo: true,
    packages: [],
    reviews: [],
  },
];

export function demoVendorList(filters: {
  q?: string;
  category?: string;
  province?: string;
  page?: number;
  pageSize?: number;
}): VendorListResponse {
  const q = (filters.q ?? '').trim().toLowerCase();
  const items = demoVendors.filter((vendor) => {
    if (filters.category && !vendor.categories?.includes(filters.category)) {
      return false;
    }
    if (filters.province && vendor.province !== filters.province) return false;
    if (
      q &&
      !`${vendor.name} ${vendor.intro ?? ''}`.toLowerCase().includes(q)
    ) {
      return false;
    }
    return true;
  });
  const pageSize = filters.pageSize ?? 12;
  const page = filters.page ?? 1;
  return {
    items: items.slice((page - 1) * pageSize, page * pageSize),
    total: items.length,
    page,
    pageSize,
  };
}

export function demoVendorDetail(slug: string): VendorDetail | null {
  return demoVendors.find((vendor) => vendor.slug === slug) ?? null;
}

export const demoGuides: GuideDetail[] = [
  {
    slug: 'chon-studio-anh-cuoi-demo',
    title: 'Cách chọn studio ảnh cưới (bài mẫu demo)',
    excerpt:
      'Bài viết mẫu để xem trước giao diện cẩm nang: xem portfolio thật, hỏi rõ file gốc và chi phí phát sinh.',
    category: 'studio',
    region: 'bac',
    tags: ['demo', 'ảnh cưới'],
    publishedAt: '2026-01-01T00:00:00.000Z',
    isDemo: true,
    body: [
      'Đây là nội dung mẫu trong bản demo, không phải bài viết đã xuất bản chính thức.',
      'Khi chọn studio, hãy xem trọn một album của một cặp đôi thật thay vì chỉ ảnh chọn lọc, hỏi rõ số trang phục, số ảnh chỉnh sửa, quyền dùng file gốc và chi phí đi tỉnh.',
      'Ghi mọi hạng mục gồm/không gồm vào báo giá trước khi đặt cọc để tránh phát sinh ngày chụp.',
    ].join('\n\n'),
  },
  {
    slug: 'du-toan-ngan-sach-cuoi-demo',
    title: 'Dự toán ngân sách cưới theo hạng mục (bài mẫu demo)',
    excerpt:
      'Bài viết mẫu: chia ngân sách theo hạng mục, giữ quỹ dự phòng và theo dõi đã trả/còn nợ.',
    category: 'venue',
    region: null,
    tags: ['demo', 'ngân sách'],
    publishedAt: '2026-01-02T00:00:00.000Z',
    isDemo: true,
    body: [
      'Đây là nội dung mẫu trong bản demo.',
      'Chia ngân sách thành các hạng mục lớn (tiệc, trang phục, ảnh, trang trí, lễ vật), giữ 5–10% dự phòng và ghi lại từng khoản đã trả kèm hạn thanh toán còn lại.',
    ].join('\n\n'),
  },
  {
    slug: 'nghi-le-an-hoi-demo',
    title: 'Nghi lễ ăn hỏi miền Bắc (bài mẫu demo)',
    excerpt:
      'Bài viết mẫu: trình tự đón tráp, trao lễ và những điểm hai nhà nên thống nhất trước.',
    category: 'trap-le-vat',
    region: 'bac',
    tags: ['demo', 'ăn hỏi'],
    publishedAt: '2026-01-03T00:00:00.000Z',
    isDemo: true,
    body: [
      'Đây là nội dung mẫu trong bản demo.',
      'Hai nhà nên thống nhất trước số tráp, đội bê tráp, giờ đón lễ và người đại diện phát biểu để buổi lễ diễn ra gọn gàng.',
    ].join('\n\n'),
  },
];

export function demoGuideList(filters: {
  q?: string;
  category?: string;
}): GuideDetail[] {
  const q = (filters.q ?? '').trim().toLowerCase();
  return demoGuides.filter((guide) => {
    if (filters.category && guide.category !== filters.category) return false;
    if (q && !`${guide.title} ${guide.excerpt ?? ''}`.toLowerCase().includes(q)) {
      return false;
    }
    return true;
  });
}

export function demoGuideDetail(slug: string): GuideDetail | null {
  return demoGuides.find((guide) => guide.slug === slug) ?? null;
}

const demoEvents = [
  {
    id: 'demo-event-an-hoi',
    kind: 'an_hoi',
    title: 'Lễ ăn hỏi (mẫu)',
    startsAt: '2027-03-14T09:00:00+07:00',
    venueName: 'Tư gia nhà gái (địa điểm mẫu)',
    address: 'Địa chỉ mẫu, Hà Nội',
    dressCode: 'Áo dài / trang phục lịch sự',
    sortOrder: 1,
  },
  {
    id: 'demo-event-tiec',
    kind: 'tiec_cuoi',
    title: 'Tiệc cưới (mẫu)',
    startsAt: '2027-03-21T11:00:00+07:00',
    venueName: 'Nhà hàng mẫu (demo)',
    address: 'Địa chỉ mẫu, Hà Nội',
    dressCode: 'Trang phục dự tiệc',
    sortOrder: 2,
  },
];

export const demoWeddingPage: PublicWeddingPage = {
  project: {
    title: 'Đám cưới Minh & Anh (demo)',
    groomName: 'Minh (demo)',
    brideName: 'Anh (demo)',
    weddingDate: '2027-03-21',
  },
  website: {
    slug: DEMO_WEDDING_SLUG,
    template: 'classic',
    published: true,
    privacy: 'public',
    headline: 'Trang cưới mẫu — dữ liệu demo, không phải cặp đôi thật.',
    loveStory:
      'Câu chuyện mẫu để xem trước giao diện trang cưới: hai bạn gặp nhau, cùng chuẩn bị lễ ăn hỏi và tiệc cưới với sự hỗ trợ của hai gia đình.',
    albumUrls: [],
    weddingParty: [
      { name: 'Phù dâu mẫu', role: 'Phù dâu' },
      { name: 'Phù rể mẫu', role: 'Phù rể' },
    ],
    dressCode: 'Trang phục lịch sự, tông pastel',
    faqs: [
      {
        question: 'Đây có phải trang cưới thật không?',
        answer:
          'Không. Đây là trang mẫu trong bản demo để xem trước giao diện.',
      },
    ],
    saveTheDateText: 'Save the date (demo)',
    giftQr: null,
  },
  events: demoEvents,
  wishes: [
    {
      id: 'demo-wish-1',
      name: 'Khách mời mẫu',
      message: 'Lời chúc mẫu trong bản demo.',
      status: 'approved',
    },
  ],
  photos: [],
  countdownDays: null,
};

export const demoInvitation: PublicInvitation = {
  household: { name: 'Hộ khách mời mẫu (demo)', invitedCount: 2 },
  project: {
    title: 'Đám cưới Minh & Anh (demo)',
    groomName: 'Minh (demo)',
    brideName: 'Anh (demo)',
    weddingDate: '2027-03-21',
  },
  website: { slug: DEMO_WEDDING_SLUG, template: 'classic' },
  events: demoEvents.map((event) => ({ ...event, rsvpStatus: 'pending' })),
};
