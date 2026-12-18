<script setup lang="ts">
import type {
  Combo,
  EmptySlotOffer,
  Recommendation,
  VendorCard,
  VendorListResponse,
} from '~/types/marketplace';

// Marketplace vendor search (GĐ2): filters, recommendations with reasons,
// empty-slot offers, combos, multi-select RFQ and favorites. SSR renders
// the first result set; a dead API degrades to an honest error state
// instead of crashing the page.
const route = useRoute();
const api = useApi();
const demo = isDemoMode();
const config = useRuntimeConfig();
const siteUrl = (config.public.siteUrl as string).replace(/\/$/, '');

useSeoMeta({
  title: 'Nhà cung cấp dịch vụ cưới',
  description:
    'Tìm studio ảnh cưới, váy cưới, trang điểm, nhà hàng tiệc cưới, xe hoa, tráp lễ vật và các nhà cung cấp dịch vụ cưới theo danh mục, địa bàn, ngân sách và ngày tổ chức.',
  ogTitle: 'Nhà cung cấp dịch vụ cưới | Wedding Hub',
  ogDescription:
    'So sánh nhà cung cấp dịch vụ cưới, xem gói dịch vụ, đánh giá và gửi yêu cầu báo giá tới nhiều nhà cung cấp cùng lúc.',
  ogType: 'website',
  ogUrl: `${siteUrl}/nha-cung-cap`,
  ogLocale: 'vi_VN',
});

const { categories, provinces } = useReferenceData();
const categoryLabels = computed(() => labelMap(categories.data.value));
const provinceLabels = computed(() => labelMap(provinces.data.value));

const PAGE_SIZE = 12;
const queryText = (key: string) =>
  typeof route.query[key] === 'string' ? (route.query[key] as string) : '';

const filters = reactive({
  q: queryText('q'),
  category: queryText('category'),
  province: queryText('province'),
  district: queryText('district'),
  date: queryText('date'),
  budgetMax: queryText('budgetMax'),
  style: queryText('style'),
  minRating: queryText('minRating'),
  sort: queryText('sort') || 'recommended',
});
const page = ref(1);
const appliedKey = ref('');

function applyFilters() {
  page.value = 1;
  appliedKey.value = JSON.stringify({ ...filters, page: 1 });
}

function resetFilters() {
  Object.assign(filters, {
    q: '',
    category: '',
    province: '',
    district: '',
    date: '',
    budgetMax: '',
    style: '',
    minRating: '',
    sort: 'recommended',
  });
  applyFilters();
}

interface MarketplaceSections {
  vendors: VendorListResponse;
  vendorsError: string | null;
  recommendations: Recommendation[];
  emptySlotOffers: EmptySlotOffer[];
  combos: Combo[];
}

const { data, pending, refresh } = await useAsyncData<MarketplaceSections>(
  'marketplace-vendors',
  async () => {
    if (demo) {
      return {
        vendors: demoVendorList({
          q: filters.q,
          category: filters.category,
          province: filters.province,
          page: page.value,
          pageSize: PAGE_SIZE,
        }),
        vendorsError: null,
        recommendations: demoVendors.slice(0, 3).map((vendor) => ({
          vendor,
          reasons: ['Gợi ý mẫu trong bản demo'],
        })),
        emptySlotOffers: [],
        combos: [],
      };
    }
    const shared = {
      category: optionalText(filters.category),
      province: optionalText(filters.province),
      date: optionalText(filters.date),
      budgetMax: optionalNumber(filters.budgetMax),
      style: optionalText(filters.style),
    };
    let vendors: VendorListResponse = {
      items: [],
      total: 0,
      page: page.value,
      pageSize: PAGE_SIZE,
    };
    let vendorsError: string | null = null;
    try {
      vendors = await api.get<VendorListResponse>('/marketplace/vendors', {
        auth: false,
        query: {
          ...shared,
          q: optionalText(filters.q),
          district: optionalText(filters.district),
          minRating: filters.minRating ? Number(filters.minRating) : undefined,
          sort: filters.sort,
          page: page.value,
          pageSize: PAGE_SIZE,
        },
      });
    } catch (err) {
      vendorsError = errorMessage(
        err,
        'Không tải được danh sách nhà cung cấp.',
      );
    }
    const [recommendations, emptySlotOffers, combos] = await Promise.all([
      api
        .get<{ items: Recommendation[] }>('/marketplace/recommendations', {
          auth: false,
          query: shared,
        })
        .then((payload) => payload.items ?? [])
        .catch(() => [] as Recommendation[]),
      api
        .get<{ items: EmptySlotOffer[] }>('/marketplace/empty-slot-offers', {
          auth: false,
          query: {
            province: shared.province,
            category: shared.category,
            date: shared.date,
          },
        })
        .then((payload) => payload.items ?? [])
        .catch(() => [] as EmptySlotOffer[]),
      api
        .get<{ items: Combo[] }>('/marketplace/combos', { auth: false })
        .then((payload) => payload.items ?? [])
        .catch(() => [] as Combo[]),
    ]);
    return { vendors, vendorsError, recommendations, emptySlotOffers, combos };
  },
  { watch: [appliedKey, page] },
);

const totalPages = computed(() =>
  Math.max(1, Math.ceil((data.value?.vendors.total ?? 0) / PAGE_SIZE)),
);

// --- Multi-select for RFQ --------------------------------------------------
const selected = ref<Map<string, { organizationId: string; name: string }>>(
  new Map(),
);
const selectedVendors = computed(() => [...selected.value.values()]);

function toggleSelect(vendor: VendorCard) {
  const next = new Map(selected.value);
  if (next.has(vendor.organizationId)) next.delete(vendor.organizationId);
  else
    next.set(vendor.organizationId, {
      organizationId: vendor.organizationId,
      name: vendor.name,
    });
  selected.value = next;
}

// --- Favorites ---------------------------------------------------------------
const { loadFavorites, isFavorite, toggleFavorite, busyOrganizationId } =
  useFavorites();
onMounted(loadFavorites);

function scrollToRfq() {
  document
    .getElementById('xin-bao-gia')
    ?.scrollIntoView({ behavior: 'smooth', block: 'start' });
}
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6">
    <nav aria-label="Đường dẫn" class="text-sm text-(--wh-text-muted)">
      <NuxtLink to="/" class="hover:text-(--wh-brand)">Trang chủ</NuxtLink>
      <span aria-hidden="true"> / </span>
      <span aria-current="page">Nhà cung cấp</span>
    </nav>
    <h1 class="mt-3 text-3xl font-bold sm:text-4xl">Nhà cung cấp dịch vụ cưới</h1>
    <p class="mt-2 max-w-2xl text-(--wh-text-muted)">
      Tìm và so sánh nhà cung cấp theo danh mục, địa bàn, ngày tổ chức và ngân
      sách. Chọn nhiều nhà cung cấp rồi gửi một yêu cầu báo giá chung để nhận
      báo giá chi tiết từ từng nơi.
    </p>
    <p class="mt-2 text-sm text-(--wh-text-muted)">
      Bạn là nhà cung cấp?
      <NuxtLink to="/nha-cung-cap/quan-ly" class="font-medium text-(--wh-brand) hover:underline">
        Quản lý gian hàng, gói dịch vụ và yêu cầu báo giá
      </NuxtLink>
    </p>

    <!-- Filters -->
    <form
      class="mt-8 rounded-2xl border border-(--wh-border) bg-(--wh-surface-muted) p-4 sm:p-5"
      aria-label="Bộ lọc nhà cung cấp"
      @submit.prevent="applyFilters"
    >
      <div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
        <div class="sm:col-span-2">
          <label class="wh-label" for="filter-q">Tìm theo tên, dịch vụ</label>
          <input
            id="filter-q"
            v-model="filters.q"
            type="search"
            class="wh-input"
            placeholder="Ví dụ: studio, váy cưới, xe hoa…"
          />
        </div>
        <div>
          <label class="wh-label" for="filter-category">Danh mục</label>
          <select id="filter-category" v-model="filters.category" class="wh-input">
            <option value="">Mọi danh mục</option>
            <option
              v-for="category in categories.data.value ?? []"
              :key="category.code"
              :value="category.code"
            >
              {{ category.nameVi }}
            </option>
          </select>
        </div>
        <div>
          <label class="wh-label" for="filter-sort">Sắp xếp</label>
          <select id="filter-sort" v-model="filters.sort" class="wh-input">
            <option
              v-for="option in vendorSortOptions"
              :key="option.value"
              :value="option.value"
            >
              {{ option.label }}
            </option>
          </select>
        </div>
        <div>
          <label class="wh-label" for="filter-province">Tỉnh / thành</label>
          <select id="filter-province" v-model="filters.province" class="wh-input">
            <option value="">Mọi tỉnh thành</option>
            <option
              v-for="province in provinces.data.value ?? []"
              :key="province.code"
              :value="province.code"
            >
              {{ province.nameVi }}
            </option>
          </select>
        </div>
        <div>
          <label class="wh-label" for="filter-district">Quận / huyện</label>
          <input id="filter-district" v-model="filters.district" type="text" class="wh-input" />
        </div>
        <div>
          <label class="wh-label" for="filter-date">Ngày tổ chức</label>
          <input id="filter-date" v-model="filters.date" type="date" class="wh-input" />
        </div>
        <div>
          <label class="wh-label" for="filter-budget">Ngân sách tối đa (₫)</label>
          <input
            id="filter-budget"
            v-model="filters.budgetMax"
            type="number"
            min="0"
            inputmode="numeric"
            class="wh-input"
          />
        </div>
        <div>
          <label class="wh-label" for="filter-style">Phong cách</label>
          <select id="filter-style" v-model="filters.style" class="wh-input">
            <option
              v-for="option in styleOptions"
              :key="option.value"
              :value="option.value"
            >
              {{ option.label }}
            </option>
          </select>
        </div>
        <div>
          <label class="wh-label" for="filter-rating">Đánh giá tối thiểu</label>
          <select id="filter-rating" v-model="filters.minRating" class="wh-input">
            <option
              v-for="option in ratingOptions"
              :key="option.value"
              :value="option.value"
            >
              {{ option.label }}
            </option>
          </select>
        </div>
      </div>
      <div class="mt-4 flex flex-wrap gap-2">
        <UButton type="submit" color="primary" icon="i-lucide-search" :loading="pending">
          Tìm nhà cung cấp
        </UButton>
        <UButton type="button" color="neutral" variant="outline" @click="resetFilters">
          Xoá bộ lọc
        </UButton>
      </div>
    </form>

    <!-- Results -->
    <section aria-labelledby="ket-qua-heading" class="mt-10">
      <h2 id="ket-qua-heading" class="text-2xl font-bold">
        Kết quả
        <span v-if="data && !data.vendorsError" class="text-base font-normal text-(--wh-text-muted)">
          ({{ data.vendors.total }} nhà cung cấp)
        </span>
      </h2>

      <div v-if="pending" class="mt-6 grid gap-4 sm:grid-cols-2 lg:grid-cols-3" aria-busy="true">
        <USkeleton v-for="n in 6" :key="n" class="h-72 w-full" />
      </div>
      <UAlert
        v-else-if="data?.vendorsError"
        class="mt-6"
        color="error"
        variant="soft"
        icon="i-lucide-circle-alert"
        :title="data.vendorsError"
        role="alert"
        :actions="[{ label: 'Thử lại', onClick: () => refresh() }]"
      />
      <p
        v-else-if="(data?.vendors.items.length ?? 0) === 0"
        class="mt-6 rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-6 text-center text-(--wh-text-muted)"
      >
        Chưa có nhà cung cấp nào khớp bộ lọc. Hãy thử nới ngân sách, đổi ngày
        hoặc bỏ bớt điều kiện.
      </p>
      <div v-else class="mt-6 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <MarketplaceVendorCard
          v-for="vendor in data?.vendors.items ?? []"
          :key="vendor.id"
          :vendor="vendor"
          :category-labels="categoryLabels"
          :province-labels="provinceLabels"
          selectable
          :selected="selected.has(vendor.organizationId)"
          show-favorite
          :is-favorite="isFavorite(vendor.organizationId)"
          :favorite-busy="busyOrganizationId === vendor.organizationId"
          @toggle-select="toggleSelect"
          @toggle-favorite="toggleFavorite"
        />
      </div>

      <nav
        v-if="totalPages > 1"
        class="mt-8 flex items-center justify-center gap-3"
        aria-label="Phân trang kết quả"
      >
        <UButton
          color="neutral"
          variant="outline"
          icon="i-lucide-chevron-left"
          :disabled="page <= 1 || pending"
          @click="page -= 1"
        >
          Trang trước
        </UButton>
        <span class="text-sm text-(--wh-text-muted)">
          Trang {{ page }} / {{ totalPages }}
        </span>
        <UButton
          color="neutral"
          variant="outline"
          trailing-icon="i-lucide-chevron-right"
          :disabled="page >= totalPages || pending"
          @click="page += 1"
        >
          Trang sau
        </UButton>
      </nav>
    </section>

    <!-- Recommendations -->
    <section
      v-if="(data?.recommendations.length ?? 0) > 0"
      aria-labelledby="goi-y-heading"
      class="mt-14"
    >
      <h2 id="goi-y-heading" class="text-2xl font-bold">Gợi ý cho bạn</h2>
      <p class="mt-1 text-(--wh-text-muted)">
        Dựa trên ngân sách, địa bàn, phong cách và ngày tổ chức trong bộ lọc.
      </p>
      <div class="mt-6 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <div v-for="item in data?.recommendations ?? []" :key="item.vendor.id">
          <MarketplaceVendorCard
            :vendor="item.vendor"
            :category-labels="categoryLabels"
            :province-labels="provinceLabels"
            selectable
            :selected="selected.has(item.vendor.organizationId)"
            show-favorite
            :is-favorite="isFavorite(item.vendor.organizationId)"
            :favorite-busy="busyOrganizationId === item.vendor.organizationId"
            @toggle-select="toggleSelect"
            @toggle-favorite="toggleFavorite"
          />
          <ul
            v-if="(item.reasons?.length ?? 0) > 0"
            class="mt-2 space-y-1 text-sm text-(--wh-text-muted)"
            aria-label="Lý do gợi ý"
          >
            <li v-for="reason in item.reasons" :key="reason" class="flex gap-1.5">
              <UIcon name="i-lucide-sparkles" class="mt-0.5 size-4 shrink-0 text-(--wh-accent)" aria-hidden="true" />
              {{ reason }}
            </li>
          </ul>
        </div>
      </div>
    </section>

    <!-- Empty-slot offers -->
    <section
      v-if="(data?.emptySlotOffers.length ?? 0) > 0"
      aria-labelledby="lich-trong-heading"
      class="mt-14"
    >
      <h2 id="lich-trong-heading" class="text-2xl font-bold">Ưu đãi lịch trống</h2>
      <p class="mt-1 text-(--wh-text-muted)">
        Nhà cung cấp còn lịch trống giảm giá cho ngày gần — kiểm tra hạn dùng
        của từng mã trước khi đặt.
      </p>
      <div class="mt-6 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <div
          v-for="offer in data?.emptySlotOffers ?? []"
          :key="`${offer.vendor.id}-${offer.coupon.code}`"
          class="space-y-3"
        >
          <MarketplaceVendorCard
            :vendor="offer.vendor"
            :category-labels="categoryLabels"
            :province-labels="provinceLabels"
            selectable
            :selected="selected.has(offer.vendor.organizationId)"
            @toggle-select="toggleSelect"
          />
          <MarketplaceCouponCard :coupon="offer.coupon" />
        </div>
      </div>
    </section>

    <!-- Combos -->
    <section
      v-if="(data?.combos.length ?? 0) > 0"
      aria-labelledby="combo-heading"
      class="mt-14"
    >
      <h2 id="combo-heading" class="text-2xl font-bold">Combo nhiều nhà cung cấp</h2>
      <p class="mt-1 text-(--wh-text-muted)">
        Các gói kết hợp nhiều đơn vị cùng phục vụ một đám cưới.
      </p>
      <div class="mt-6 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <article
          v-for="combo in data?.combos ?? []"
          :key="combo.id"
          class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
        >
          <h3 class="font-semibold">{{ combo.title }}</h3>
          <p v-if="combo.description" class="mt-1 text-sm text-(--wh-text-muted)">
            {{ combo.description }}
          </p>
          <p class="mt-3 font-semibold text-(--wh-brand)">
            {{ priceFromText(combo.priceFromVnd) }}
          </p>
          <ul
            v-if="(combo.members?.length ?? 0) > 0"
            class="mt-3 space-y-1 text-sm"
            aria-label="Nhà cung cấp trong combo"
          >
            <li v-for="member in combo.members" :key="member.organizationId">
              <NuxtLink
                v-if="member.slug"
                :to="`/nha-cung-cap/${member.slug}`"
                class="hover:text-(--wh-brand)"
              >
                {{ member.name }}
              </NuxtLink>
              <span v-else>{{ member.name }}</span>
            </li>
          </ul>
          <UButton
            v-if="(combo.members?.length ?? 0) > 0"
            class="mt-4"
            color="primary"
            variant="soft"
            size="sm"
            @click="
              () => {
                for (const member of combo.members ?? []) {
                  selected.set(member.organizationId, {
                    organizationId: member.organizationId,
                    name: member.name,
                  });
                }
                selected = new Map(selected);
                scrollToRfq();
              }
            "
          >
            Xin báo giá combo này
          </UButton>
        </article>
      </div>
    </section>

    <!-- RFQ -->
    <section
      id="xin-bao-gia"
      aria-labelledby="rfq-heading"
      class="mt-14 scroll-mt-6 rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5 sm:p-6"
    >
      <h2 id="rfq-heading" class="text-2xl font-bold">Xin báo giá</h2>
      <p v-if="selectedVendors.length === 0" class="mt-2 text-(--wh-text-muted)">
        Tích chọn “Chọn để xin báo giá” ở các nhà cung cấp phía trên, rồi gửi
        một yêu cầu chung. Mỗi nhà cung cấp sẽ trả báo giá riêng để bạn so
        sánh.
      </p>
      <div v-else class="mt-4">
        <MarketplaceRfqForm
          :vendors="selectedVendors"
          :default-category="filters.category"
          :default-province="filters.province"
          @sent="selected = new Map()"
        />
      </div>
    </section>

    <!-- Sticky selection bar -->
    <div
      v-if="selectedVendors.length > 0"
      class="fixed inset-x-0 bottom-0 z-40 border-t border-(--wh-border) bg-(--wh-surface) px-4 py-3 shadow-lg"
    >
      <div class="mx-auto flex w-full max-w-6xl flex-wrap items-center gap-3">
        <p class="text-sm font-medium">
          Đã chọn {{ selectedVendors.length }} nhà cung cấp
        </p>
        <UButton color="primary" class="ml-auto" @click="scrollToRfq">
          Xin báo giá ngay
        </UButton>
        <UButton color="neutral" variant="ghost" @click="selected = new Map()">
          Bỏ chọn tất cả
        </UButton>
      </div>
    </div>
  </div>
</template>
