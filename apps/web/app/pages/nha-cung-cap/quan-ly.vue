<script setup lang="ts">
import type {
  Coupon,
  LeadReport,
  QuoteLead,
  VendorPackage,
  VendorProfile,
} from '~/types/marketplace';

// Vendor dashboard (GĐ2): public profile editor + publish, service
// packages, coupons (incl. empty-slot), RFQ lead inbox with quote
// creation, lead report numbers and messages. The organisation comes
// from the signed-in user's memberships (/me); this static route wins
// over /nha-cung-cap/[slug].
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Quản lý gian hàng nhà cung cấp', robots: 'noindex' });

const api = useApi();
const toast = useToast();
const { categories, provinces } = useReferenceData();
const categoryLabels = computed(() => labelMap(categories.data.value));
const provinceLabels = computed(() => labelMap(provinces.data.value));
const {
  organizations,
  selectedOrganizationId,
  selectedOrganization,
  loading: orgsLoading,
  error: orgsError,
  load: loadOrganizations,
} = useMyOrganizations();

const orgId = computed(() => selectedOrganization.value?.organizationId ?? null);
const orgBase = computed(() =>
  orgId.value ? `/organizations/${orgId.value}` : '',
);

const tabs = [
  { key: 'tong-quan', label: 'Tổng quan', icon: 'i-lucide-layout-dashboard' },
  { key: 'ho-so', label: 'Hồ sơ công khai', icon: 'i-lucide-store' },
  { key: 'goi', label: 'Gói dịch vụ', icon: 'i-lucide-package' },
  { key: 'ma-uu-dai', label: 'Mã ưu đãi', icon: 'i-lucide-ticket-percent' },
  { key: 'yeu-cau', label: 'Yêu cầu báo giá', icon: 'i-lucide-inbox' },
  { key: 'tin-nhan', label: 'Tin nhắn', icon: 'i-lucide-messages-square' },
] as const;
type TabKey = (typeof tabs)[number]['key'];
const activeTab = ref<TabKey>('tong-quan');

// --- Lead report --------------------------------------------------------------
const report = ref<LeadReport | null>(null);
const reportLoading = ref(false);
const reportError = ref<unknown>(null);

async function loadReport() {
  if (!orgId.value) return;
  reportLoading.value = true;
  reportError.value = null;
  try {
    report.value = await api.get<LeadReport>(`${orgBase.value}/lead-reports`);
  } catch (err) {
    reportError.value = err;
  } finally {
    reportLoading.value = false;
  }
}

// --- Vendor profile -------------------------------------------------------------
const profile = ref<VendorProfile | null>(null);
const profileLoading = ref(false);
const profileError = ref<unknown>(null);
const profileSaving = ref(false);
const publishing = ref(false);

const profileForm = reactive({
  name: '',
  intro: '',
  description: '',
  categories: [] as string[],
  province: '',
  district: '',
  address: '',
  serviceAreas: '',
  styles: '',
  priceFromVnd: '' as string | number,
  coverUrl: '',
  openingHours: '',
  cancellationSummary: '',
  availabilityEnabled: false,
  portfolio: '',
});

function fillProfileForm(value: VendorProfile | null) {
  profileForm.name = value?.name ?? selectedOrganization.value?.name ?? '';
  profileForm.intro = value?.intro ?? '';
  profileForm.description = value?.description ?? '';
  profileForm.categories = [...(value?.categories ?? [])];
  profileForm.province = value?.province ?? '';
  profileForm.district = value?.district ?? '';
  profileForm.address = value?.address ?? '';
  profileForm.serviceAreas = joinList(value?.serviceAreas);
  profileForm.styles = joinList(value?.styles);
  profileForm.priceFromVnd = value?.priceFromVnd ?? '';
  profileForm.coverUrl = value?.coverUrl ?? '';
  profileForm.openingHours = value?.openingHours ?? '';
  profileForm.cancellationSummary = value?.cancellationSummary ?? '';
  profileForm.availabilityEnabled = Boolean(value?.availabilityEnabled);
  profileForm.portfolio = (value?.portfolio ?? [])
    .map((item) => (item.caption ? `${item.url} | ${item.caption}` : item.url))
    .join('\n');
}

async function loadProfile() {
  if (!orgId.value) return;
  profileLoading.value = true;
  profileError.value = null;
  try {
    profile.value = await api.get<VendorProfile>(
      `${orgBase.value}/vendor-profile`,
    );
  } catch (err) {
    // A 404 simply means the profile has not been created yet.
    profile.value = null;
    if (!isNotFound(err)) profileError.value = err;
  } finally {
    fillProfileForm(profile.value);
    profileLoading.value = false;
  }
}

async function saveProfile() {
  if (!orgId.value) return;
  if (!profileForm.name.trim()) {
    toast.add({ title: 'Hãy nhập tên hiển thị của nhà cung cấp', color: 'warning' });
    return;
  }
  profileSaving.value = true;
  try {
    profile.value = await api.request<VendorProfile>(
      `${orgBase.value}/vendor-profile`,
      {
        method: 'PUT',
        body: {
          name: profileForm.name.trim(),
          intro: optionalText(profileForm.intro),
          description: optionalText(profileForm.description),
          categories: profileForm.categories,
          province: optionalText(profileForm.province),
          district: optionalText(profileForm.district),
          address: optionalText(profileForm.address),
          serviceAreas: splitList(profileForm.serviceAreas),
          styles: splitList(profileForm.styles),
          priceFromVnd: optionalNumber(profileForm.priceFromVnd),
          coverUrl: optionalText(profileForm.coverUrl),
          openingHours: optionalText(profileForm.openingHours),
          cancellationSummary: optionalText(profileForm.cancellationSummary),
          availabilityEnabled: profileForm.availabilityEnabled,
          portfolio: profileForm.portfolio
            .split('\n')
            .map((line) => line.trim())
            .filter(Boolean)
            .map((line) => {
              const [url, ...rest] = line.split('|');
              return {
                url: (url ?? '').trim(),
                caption: optionalText(rest.join('|')),
              };
            })
            .filter((item) => item.url),
        },
      },
    );
    fillProfileForm(profile.value);
    toast.add({ title: 'Đã lưu hồ sơ nhà cung cấp', color: 'success' });
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Lưu hồ sơ không thành công.'),
      color: 'error',
    });
  } finally {
    profileSaving.value = false;
  }
}

async function publishProfile() {
  if (!orgId.value) return;
  publishing.value = true;
  try {
    const result = await api.post<VendorProfile>(
      `${orgBase.value}/vendor-profile/publish`,
    );
    if (result && typeof result === 'object') {
      profile.value = { ...(profile.value ?? {}), ...result };
      fillProfileForm(profile.value);
    } else {
      await loadProfile();
    }
    toast.add({
      title: 'Đã công khai hồ sơ',
      description: 'Cặp đôi giờ có thể tìm thấy bạn trên marketplace.',
      color: 'success',
    });
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Công khai hồ sơ không thành công.'),
      color: 'error',
    });
  } finally {
    publishing.value = false;
  }
}

// --- Service packages -----------------------------------------------------------
const packages = ref<VendorPackage[]>([]);
const packagesLoading = ref(false);
const packagesError = ref<unknown>(null);
const editingPackageId = ref<string | null>(null);
const packageSaving = ref(false);
const deletingPackageId = ref<string | null>(null);

const emptyPackageForm = () => ({
  name: '',
  category: '',
  priceFromVnd: '' as string | number,
  priceToVnd: '' as string | number,
  unit: '',
  includes: '',
  excludes: '',
  surcharges: '',
});
const packageForm = reactive(emptyPackageForm());

async function loadPackages() {
  if (!orgId.value) return;
  packagesLoading.value = true;
  packagesError.value = null;
  try {
    const payload = await api.get<VendorPackage[] | { items: VendorPackage[] }>(
      `${orgBase.value}/service-packages`,
    );
    packages.value = Array.isArray(payload) ? payload : (payload.items ?? []);
  } catch (err) {
    packagesError.value = err;
  } finally {
    packagesLoading.value = false;
  }
}

function startEditPackage(pkg: VendorPackage) {
  editingPackageId.value = pkg.id;
  packageForm.name = pkg.name;
  packageForm.category = pkg.category ?? '';
  packageForm.priceFromVnd = pkg.priceFromVnd ?? '';
  packageForm.priceToVnd = pkg.priceToVnd ?? '';
  packageForm.unit = pkg.unit ?? '';
  packageForm.includes = (pkg.includes ?? []).join('\n');
  packageForm.excludes = (pkg.excludes ?? []).join('\n');
  packageForm.surcharges = (pkg.surcharges ?? [])
    .map((item) => (item.note ? `${item.label} | ${item.note}` : item.label))
    .join('\n');
}

function resetPackageForm() {
  editingPackageId.value = null;
  Object.assign(packageForm, emptyPackageForm());
}

async function savePackage() {
  if (!orgId.value) return;
  if (!packageForm.name.trim()) {
    toast.add({ title: 'Hãy nhập tên gói dịch vụ', color: 'warning' });
    return;
  }
  const body = {
    name: packageForm.name.trim(),
    category: optionalText(packageForm.category),
    priceFromVnd: optionalNumber(packageForm.priceFromVnd),
    priceToVnd: optionalNumber(packageForm.priceToVnd),
    unit: optionalText(packageForm.unit),
    includes: splitList(packageForm.includes),
    excludes: splitList(packageForm.excludes),
    surcharges: packageForm.surcharges
      .split('\n')
      .map((line) => line.trim())
      .filter(Boolean)
      .map((line) => {
        const [label, ...rest] = line.split('|');
        return {
          label: (label ?? '').trim(),
          note: optionalText(rest.join('|')),
        };
      })
      .filter((item) => item.label),
  };
  packageSaving.value = true;
  try {
    if (editingPackageId.value) {
      await api.request(
        `${orgBase.value}/service-packages/${editingPackageId.value}`,
        { method: 'PATCH', body },
      );
      toast.add({ title: 'Đã cập nhật gói dịch vụ', color: 'success' });
    } else {
      await api.post(`${orgBase.value}/service-packages`, body);
      toast.add({ title: 'Đã thêm gói dịch vụ', color: 'success' });
    }
    resetPackageForm();
    await loadPackages();
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Lưu gói dịch vụ không thành công.'),
      color: 'error',
    });
  } finally {
    packageSaving.value = false;
  }
}

async function deletePackage(pkg: VendorPackage) {
  if (!orgId.value) return;
  deletingPackageId.value = pkg.id;
  try {
    await api.request(`${orgBase.value}/service-packages/${pkg.id}`, {
      method: 'DELETE',
    });
    packages.value = packages.value.filter((item) => item.id !== pkg.id);
    if (editingPackageId.value === pkg.id) resetPackageForm();
    toast.add({ title: `Đã xoá gói "${pkg.name}"`, color: 'success' });
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Xoá gói dịch vụ không thành công.'),
      color: 'error',
    });
  } finally {
    deletingPackageId.value = null;
  }
}

// --- Coupons ---------------------------------------------------------------------
const coupons = ref<Coupon[]>([]);
const couponsLoading = ref(false);
const couponsError = ref<unknown>(null);
const editingCouponId = ref<string | null>(null);
const couponSaving = ref(false);

const emptyCouponForm = () => ({
  code: '',
  title: '',
  discountType: 'percent',
  discountValue: '' as string | number,
  maxDiscountVnd: '' as string | number,
  minAmountVnd: '' as string | number,
  validFrom: '',
  validUntil: '',
  kind: 'standard',
  category: '',
  province: '',
  active: 'true',
});
const couponForm = reactive(emptyCouponForm());

async function loadCoupons() {
  if (!orgId.value) return;
  couponsLoading.value = true;
  couponsError.value = null;
  try {
    const payload = await api.get<Coupon[] | { items: Coupon[] }>(
      `${orgBase.value}/coupons`,
    );
    coupons.value = Array.isArray(payload) ? payload : (payload.items ?? []);
  } catch (err) {
    couponsError.value = err;
  } finally {
    couponsLoading.value = false;
  }
}

function startEditCoupon(coupon: Coupon) {
  editingCouponId.value = coupon.id ?? null;
  couponForm.code = coupon.code;
  couponForm.title = coupon.title ?? '';
  couponForm.discountType = coupon.discountType ?? 'percent';
  couponForm.discountValue = coupon.discountValue ?? '';
  couponForm.maxDiscountVnd = coupon.maxDiscountVnd ?? '';
  couponForm.minAmountVnd = coupon.minAmountVnd ?? coupon.minOrderVnd ?? '';
  couponForm.validFrom = toDateInput(coupon.validFrom);
  couponForm.validUntil = toDateInput(coupon.validUntil);
  couponForm.kind = coupon.kind ?? 'standard';
  couponForm.category = coupon.categories?.[0] ?? coupon.category ?? '';
  couponForm.province = coupon.provinces?.[0] ?? coupon.province ?? '';
  couponForm.active = coupon.active === false ? 'false' : 'true';
}

function resetCouponForm() {
  editingCouponId.value = null;
  Object.assign(couponForm, emptyCouponForm());
}

async function saveCoupon() {
  if (!orgId.value) return;
  if (!couponForm.code.trim() || !couponForm.title.trim()) {
    toast.add({
      title: 'Hãy nhập mã và tiêu đề ưu đãi',
      color: 'warning',
    });
    return;
  }
  const body = {
    code: couponForm.code.trim().toUpperCase(),
    title: optionalText(couponForm.title),
    discountType: couponForm.discountType,
    discountValue: optionalNumber(couponForm.discountValue),
    maxDiscountVnd: optionalNumber(couponForm.maxDiscountVnd),
    minAmountVnd: optionalNumber(couponForm.minAmountVnd) ?? 0,
    validFrom: optionalText(couponForm.validFrom),
    validUntil: optionalText(couponForm.validUntil),
    kind: couponForm.kind,
    categories: couponForm.category ? [couponForm.category] : [],
    provinces: couponForm.province ? [couponForm.province] : [],
    active: couponForm.active === 'true',
  };
  couponSaving.value = true;
  try {
    if (editingCouponId.value) {
      await api.request(`${orgBase.value}/coupons/${editingCouponId.value}`, {
        method: 'PATCH',
        body,
      });
      toast.add({ title: 'Đã cập nhật mã ưu đãi', color: 'success' });
    } else {
      await api.post(`${orgBase.value}/coupons`, body);
      toast.add({ title: 'Đã tạo mã ưu đãi', color: 'success' });
    }
    resetCouponForm();
    await loadCoupons();
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Lưu mã ưu đãi không thành công.'),
      color: 'error',
    });
  } finally {
    couponSaving.value = false;
  }
}

// --- Leads + quote creation -------------------------------------------------------
const leads = ref<QuoteLead[]>([]);
const leadsLoading = ref(false);
const leadsError = ref<unknown>(null);
const selectedLeadId = ref<string | null>(null);
const leadDetail = ref<QuoteLead | null>(null);
const leadDetailLoading = ref(false);
const leadDetailError = ref<unknown>(null);
const leadStatus = ref('');
const leadStatusSaving = ref(false);

async function loadLeads() {
  if (!orgId.value) return;
  leadsLoading.value = true;
  leadsError.value = null;
  try {
    const payload = await api.get<QuoteLead[] | { items: QuoteLead[] }>(
      `${orgBase.value}/leads`,
    );
    leads.value = Array.isArray(payload) ? payload : (payload.items ?? []);
  } catch (err) {
    leadsError.value = err;
  } finally {
    leadsLoading.value = false;
  }
}

async function selectLead(leadId: string) {
  if (!orgId.value) return;
  selectedLeadId.value = leadId;
  leadDetailLoading.value = true;
  leadDetailError.value = null;
  try {
    const payload = await api.get<QuoteLead | { lead: QuoteLead }>(
      `${orgBase.value}/leads/${leadId}`,
    );
    const lead =
      'lead' in payload && payload.lead
        ? (payload as { lead: QuoteLead }).lead
        : (payload as QuoteLead);
    leadDetail.value = lead;
    leadStatus.value =
      lead.status && lead.status !== 'new' ? lead.status : '';
  } catch (err) {
    leadDetailError.value = err;
    leadDetail.value = null;
  } finally {
    leadDetailLoading.value = false;
  }
}

async function saveLeadStatus() {
  if (!orgId.value || !selectedLeadId.value || !leadStatus.value) return;
  leadStatusSaving.value = true;
  try {
    await api.request(`${orgBase.value}/leads/${selectedLeadId.value}`, {
      method: 'PATCH',
      body: { status: leadStatus.value },
    });
    toast.add({ title: 'Đã cập nhật trạng thái yêu cầu', color: 'success' });
    await Promise.all([loadLeads(), selectLead(selectedLeadId.value)]);
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Cập nhật trạng thái không thành công.'),
      color: 'error',
    });
  } finally {
    leadStatusSaving.value = false;
  }
}

interface QuoteLineForm {
  label: string;
  quantity: string | number;
  unitPriceVnd: string | number;
}
const quoteForm = reactive({
  validUntil: '',
  vatIncluded: true,
  vatRatePercent: '' as string | number,
  terms: '',
  excludes: '',
  lineItems: [{ label: '', quantity: 1, unitPriceVnd: '' }] as QuoteLineForm[],
});
const quoteSaving = ref(false);
const quoteError = ref<string | null>(null);

const quoteSubtotal = computed(() =>
  quoteForm.lineItems.reduce((sum, item) => {
    const quantity = optionalNumber(item.quantity) ?? 0;
    const unitPrice = optionalNumber(item.unitPriceVnd) ?? 0;
    return sum + quantity * unitPrice;
  }, 0),
);

function addQuoteLine() {
  quoteForm.lineItems.push({ label: '', quantity: 1, unitPriceVnd: '' });
}
function removeQuoteLine(index: number) {
  quoteForm.lineItems.splice(index, 1);
  if (quoteForm.lineItems.length === 0) addQuoteLine();
}

async function submitQuote() {
  if (!orgId.value || !selectedLeadId.value) return;
  quoteError.value = null;
  const lineItems = quoteForm.lineItems
    .filter((item) => item.label.trim())
    .map((item) => {
      const quantity = optionalNumber(item.quantity) ?? 1;
      const unitPriceVnd = optionalNumber(item.unitPriceVnd) ?? 0;
      return {
        label: item.label.trim(),
        quantity,
        unitPriceVnd,
        amountVnd: quantity * unitPriceVnd,
      };
    });
  if (lineItems.length === 0) {
    quoteError.value = 'Hãy thêm ít nhất một hạng mục báo giá.';
    return;
  }
  quoteSaving.value = true;
  try {
    await api.post(`${orgBase.value}/leads/${selectedLeadId.value}/quotes`, {
      validUntil: optionalText(quoteForm.validUntil),
      lineItems,
      vatIncluded: quoteForm.vatIncluded,
      vatRatePercent:
        quoteForm.vatRatePercent === ''
          ? undefined
          : Number(quoteForm.vatRatePercent),
      terms: optionalText(quoteForm.terms),
      excludes: splitList(quoteForm.excludes),
    });
    toast.add({
      title: 'Đã gửi báo giá cho cặp đôi',
      description: quoteForm.vatIncluded
        ? 'Báo giá ghi rõ đã gồm VAT.'
        : 'Báo giá ghi rõ chưa gồm VAT.',
      color: 'success',
    });
    quoteForm.lineItems = [{ label: '', quantity: 1, unitPriceVnd: '' }];
    quoteForm.terms = '';
    quoteForm.excludes = '';
    await Promise.all([loadLeads(), selectLead(selectedLeadId.value), loadReport()]);
  } catch (err) {
    quoteError.value = errorMessage(err, 'Gửi báo giá không thành công.');
  } finally {
    quoteSaving.value = false;
  }
}

const leadRequest = computed(
  () => leadDetail.value?.request ?? leadDetail.value,
);
const leadQuotes = computed(() => leadDetail.value?.quotes ?? []);

// --- Boot / org switch --------------------------------------------------------------
async function loadAll() {
  if (!orgId.value) return;
  selectedLeadId.value = null;
  leadDetail.value = null;
  await Promise.all([
    loadReport(),
    loadProfile(),
    loadPackages(),
    loadCoupons(),
    loadLeads(),
  ]);
}

watch(selectedOrganizationId, loadAll);
onMounted(async () => {
  await loadOrganizations();
  await loadAll();
});
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6">
    <nav aria-label="Đường dẫn" class="text-sm text-(--wh-text-muted)">
      <NuxtLink to="/nha-cung-cap" class="hover:text-(--wh-brand)">Nhà cung cấp</NuxtLink>
      <span aria-hidden="true"> / </span>
      <span aria-current="page">Quản lý gian hàng</span>
    </nav>
    <h1 class="mt-3 text-3xl font-bold">Quản lý gian hàng nhà cung cấp</h1>
    <p class="mt-2 max-w-2xl text-(--wh-text-muted)">
      Hồ sơ công khai, gói dịch vụ, mã ưu đãi, yêu cầu báo giá từ cặp đôi và
      báo cáo hiệu quả gian hàng.
    </p>

    <UAlert
      v-if="orgsError"
      class="mt-6"
      color="error"
      variant="soft"
      icon="i-lucide-circle-alert"
      :title="orgsError"
      role="alert"
    />
    <div v-if="orgsLoading" class="mt-8 space-y-4" aria-busy="true">
      <USkeleton class="h-24 w-full" />
      <USkeleton class="h-24 w-full" />
    </div>
    <div
      v-else-if="organizations.length === 0"
      class="mt-8 rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-6 text-center"
    >
      <p class="text-(--wh-text-muted)">
        Tài khoản của bạn chưa thuộc tổ chức nhà cung cấp nào. Hãy tạo tổ chức
        trước, sau đó quay lại đây để mở gian hàng.
      </p>
      <UButton to="/bang-dieu-khien" color="primary" class="mt-4">
        Tạo tổ chức nhà cung cấp
      </UButton>
    </div>

    <template v-else>
      <div class="mt-8 flex flex-wrap items-end gap-3">
        <div class="w-full max-w-sm">
          <label class="wh-label" for="org-select">Tổ chức</label>
          <select id="org-select" v-model="selectedOrganizationId" class="wh-input">
            <option
              v-for="org in organizations"
              :key="org.organizationId"
              :value="org.organizationId"
            >
              {{ org.name }}
            </option>
          </select>
        </div>
        <div class="flex flex-wrap gap-1.5 pb-1">
          <UBadge v-if="profile?.featured" color="warning" variant="soft">
            Quảng cáo (nổi bật)
          </UBadge>
          <UBadge v-if="profile?.isDemo" color="neutral" variant="soft">
            Dữ liệu demo
          </UBadge>
          <UBadge
            :color="profile?.verified ? 'success' : 'neutral'"
            variant="soft"
          >
            {{ verificationStatusLabel(profile?.status, profile?.verified) }}
          </UBadge>
          <UBadge :color="profile?.published ? 'primary' : 'neutral'" variant="soft">
            {{ profile?.published ? 'Đang công khai' : 'Chưa công khai' }}
          </UBadge>
        </div>
        <UButton
          to="/nha-cung-cap/van-hanh"
          color="primary"
          variant="soft"
          icon="i-lucide-briefcase-business"
        >
          Vận hành (CRM/kho/ekip)
        </UButton>
        <UButton
          to="/nha-cung-cap/dat-lich"
          color="primary"
          variant="soft"
          icon="i-lucide-calendar-days"
          class="ml-auto"
        >
          Quản lý đặt lịch
        </UButton>
        <UButton
          v-if="profile?.slug"
          :to="`/nha-cung-cap/${profile.slug}`"
          color="neutral"
          variant="outline"
          icon="i-lucide-external-link"
        >
          Xem hồ sơ công khai
        </UButton>
      </div>

      <nav
        class="mt-6 flex gap-1 overflow-x-auto border-b border-(--wh-border) pb-px"
        aria-label="Mục quản lý gian hàng"
      >
        <button
          v-for="tab in tabs"
          :key="tab.key"
          type="button"
          class="flex shrink-0 items-center gap-1.5 rounded-t-lg px-3 py-2 text-sm font-medium whitespace-nowrap"
          :class="
            activeTab === tab.key
              ? 'bg-(--wh-brand-soft) text-(--wh-brand)'
              : 'text-(--wh-text-muted) hover:text-(--wh-brand)'
          "
          :aria-current="activeTab === tab.key ? 'page' : undefined"
          @click="activeTab = tab.key"
        >
          <UIcon :name="tab.icon" class="size-4" aria-hidden="true" />
          {{ tab.label }}
          <UBadge
            v-if="tab.key === 'yeu-cau' && leads.length > 0"
            color="primary"
            variant="soft"
          >
            {{ leads.length }}
          </UBadge>
        </button>
      </nav>

      <!-- Overview / lead report -->
      <section v-if="activeTab === 'tong-quan'" aria-labelledby="tong-quan-heading" class="mt-8">
        <h2 id="tong-quan-heading" class="text-2xl font-bold">Hiệu quả gian hàng</h2>
        <p class="mt-1 text-(--wh-text-muted)">
          Số liệu thật từ hệ thống: lượt xem hồ sơ, yêu cầu báo giá và tốc độ
          phản hồi của bạn.
        </p>
        <div class="mt-5">
          <PlanningState
            :loading="reportLoading"
            :error="reportError"
            :empty="!report"
            empty-text="Chưa có số liệu báo cáo cho tổ chức này."
            error-fallback="Không tải được báo cáo yêu cầu."
            @retry="loadReport"
          >
            <div v-if="report" class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
              <article class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5">
                <p class="text-sm text-(--wh-text-muted)">Lượt xem hồ sơ</p>
                <p class="mt-1 text-3xl font-bold tabular-nums">
                  {{ report.profileViews ?? '—' }}
                </p>
              </article>
              <article class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5">
                <p class="text-sm text-(--wh-text-muted)">Yêu cầu báo giá nhận được</p>
                <p class="mt-1 text-3xl font-bold tabular-nums">
                  {{ report.rfqCount ?? '—' }}
                </p>
              </article>
              <article class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5">
                <p class="text-sm text-(--wh-text-muted)">Đã phản hồi</p>
                <p class="mt-1 text-3xl font-bold tabular-nums">
                  {{ report.respondedCount ?? '—' }}
                  <span class="text-base font-normal text-(--wh-text-muted)">
                    ({{ percentText(report.responseRate) }})
                  </span>
                </p>
              </article>
              <article class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5">
                <p class="text-sm text-(--wh-text-muted)">Báo giá đã gửi</p>
                <p class="mt-1 text-3xl font-bold tabular-nums">
                  {{ report.quoteCount ?? '—' }}
                </p>
              </article>
              <article class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5">
                <p class="text-sm text-(--wh-text-muted)">Thời gian phản hồi trung bình</p>
                <p class="mt-1 text-3xl font-bold tabular-nums">
                  <template v-if="report.avgResponseHours !== null && report.avgResponseHours !== undefined">
                    {{ Math.round(report.avgResponseHours * 10) / 10 }} giờ
                  </template>
                  <template v-else>—</template>
                </p>
              </article>
            </div>
          </PlanningState>
        </div>
        <div class="mt-8 flex flex-wrap gap-2">
          <UButton color="primary" @click="activeTab = 'yeu-cau'">
            Xem yêu cầu báo giá
          </UButton>
          <UButton color="neutral" variant="outline" @click="activeTab = 'ho-so'">
            Chỉnh sửa hồ sơ công khai
          </UButton>
        </div>
      </section>

      <!-- Profile editor -->
      <section v-else-if="activeTab === 'ho-so'" aria-labelledby="ho-so-heading" class="mt-8">
        <h2 id="ho-so-heading" class="text-2xl font-bold">Hồ sơ công khai</h2>
        <p class="mt-1 max-w-2xl text-(--wh-text-muted)">
          Thông tin cặp đôi nhìn thấy khi tìm nhà cung cấp. Lưu hồ sơ rồi bấm
          “Công khai hồ sơ” để xuất hiện trên marketplace.
        </p>
        <UAlert
          v-if="profile && !profile.verified"
          class="mt-4"
          color="warning"
          variant="soft"
          icon="i-lucide-shield-alert"
          :title="`Trạng thái xác minh: ${verificationStatusLabel(profile.status, profile.verified)}`"
          description="Hồ sơ đã xác minh được gắn nhãn “Đã xác minh” và tạo niềm tin hơn với cặp đôi."
        />
        <div class="mt-5">
          <PlanningState
            :loading="profileLoading"
            :error="profileError"
            error-fallback="Không tải được hồ sơ nhà cung cấp."
            @retry="loadProfile"
          >
            <form class="space-y-5" @submit.prevent="saveProfile">
              <div class="grid gap-4 sm:grid-cols-2">
                <div>
                  <label class="wh-label" for="profile-name">Tên hiển thị *</label>
                  <input id="profile-name" v-model="profileForm.name" type="text" class="wh-input" />
                </div>
                <div>
                  <label class="wh-label" for="profile-price">Giá từ (₫)</label>
                  <input id="profile-price" v-model="profileForm.priceFromVnd" type="number" min="0" inputmode="numeric" class="wh-input" />
                </div>
              </div>
              <div>
                <label class="wh-label" for="profile-intro">Giới thiệu ngắn</label>
                <input id="profile-intro" v-model="profileForm.intro" type="text" class="wh-input" placeholder="Một câu tóm tắt điểm mạnh của bạn" />
              </div>
              <div>
                <label class="wh-label" for="profile-description">Giới thiệu chi tiết</label>
                <textarea id="profile-description" v-model="profileForm.description" rows="5" class="wh-input" />
              </div>
              <fieldset>
                <legend class="wh-label">Danh mục dịch vụ</legend>
                <div class="grid gap-2 sm:grid-cols-2 lg:grid-cols-3">
                  <label
                    v-for="category in categories.data.value ?? []"
                    :key="category.code"
                    class="flex cursor-pointer items-center gap-2 text-sm"
                  >
                    <input
                      v-model="profileForm.categories"
                      type="checkbox"
                      :value="category.code"
                      class="size-4 accent-(--wh-brand)"
                    />
                    {{ category.nameVi }}
                  </label>
                </div>
              </fieldset>
              <div class="grid gap-4 sm:grid-cols-2">
                <div>
                  <label class="wh-label" for="profile-province">Tỉnh / thành</label>
                  <select id="profile-province" v-model="profileForm.province" class="wh-input">
                    <option value="">Chưa xác định</option>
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
                  <label class="wh-label" for="profile-district">Quận / huyện</label>
                  <input id="profile-district" v-model="profileForm.district" type="text" class="wh-input" />
                </div>
                <div class="sm:col-span-2">
                  <label class="wh-label" for="profile-address">Địa chỉ</label>
                  <input id="profile-address" v-model="profileForm.address" type="text" class="wh-input" />
                </div>
                <div>
                  <label class="wh-label" for="profile-areas">Khu vực phục vụ (mã tỉnh, cách nhau dấu phẩy)</label>
                  <input id="profile-areas" v-model="profileForm.serviceAreas" type="text" class="wh-input" placeholder="ha-noi, bac-ninh" />
                </div>
                <div>
                  <label class="wh-label" for="profile-styles">Phong cách (cách nhau dấu phẩy)</label>
                  <input id="profile-styles" v-model="profileForm.styles" type="text" class="wh-input" placeholder="hien-dai, toi-gian" />
                </div>
                <div>
                  <label class="wh-label" for="profile-cover">Ảnh bìa (URL)</label>
                  <input id="profile-cover" v-model="profileForm.coverUrl" type="url" class="wh-input" />
                </div>
                <div>
                  <label class="wh-label" for="profile-hours">Giờ mở cửa / liên hệ</label>
                  <input id="profile-hours" v-model="profileForm.openingHours" type="text" class="wh-input" placeholder="Ví dụ: 8:00–21:00 hằng ngày" />
                </div>
              </div>
              <div>
                <label class="wh-label" for="profile-portfolio">
                  Portfolio — mỗi dòng một ảnh: URL | chú thích
                </label>
                <textarea id="profile-portfolio" v-model="profileForm.portfolio" rows="4" class="wh-input" placeholder="https://…/anh-1.jpg | Tiệc cưới tại Hà Nội" />
              </div>
              <div>
                <label class="wh-label" for="profile-cancellation">Chính sách huỷ / đổi lịch</label>
                <textarea id="profile-cancellation" v-model="profileForm.cancellationSummary" rows="3" class="wh-input" />
              </div>
              <label class="flex cursor-pointer items-start gap-2 text-sm">
                <input v-model="profileForm.availabilityEnabled" type="checkbox" class="mt-0.5 size-4 accent-(--wh-brand)" />
                <span>
                  Bật lịch khả dụng — cặp đôi lọc theo ngày tổ chức sẽ thấy bạn
                  khi còn lịch trống.
                </span>
              </label>
              <div class="flex flex-wrap gap-2">
                <UButton type="submit" color="primary" :loading="profileSaving" :disabled="profileSaving">
                  Lưu hồ sơ
                </UButton>
                <UButton
                  type="button"
                  color="primary"
                  variant="soft"
                  icon="i-lucide-globe"
                  :loading="publishing"
                  :disabled="publishing"
                  @click="publishProfile"
                >
                  Công khai hồ sơ
                </UButton>
              </div>
            </form>
          </PlanningState>
        </div>
      </section>

      <!-- Packages -->
      <section v-else-if="activeTab === 'goi'" aria-labelledby="goi-heading" class="mt-8">
        <h2 id="goi-heading" class="text-2xl font-bold">Gói dịch vụ</h2>
        <p class="mt-1 text-(--wh-text-muted)">
          Gói hiển thị công khai trên hồ sơ: giá, phần bao gồm / không bao gồm
          và phụ phí có thể phát sinh.
        </p>
        <div class="mt-6 grid items-start gap-6 lg:grid-cols-5">
          <form
            class="space-y-4 rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5 lg:col-span-2"
            @submit.prevent="savePackage"
          >
            <h3 class="font-semibold">
              {{ editingPackageId ? 'Sửa gói dịch vụ' : 'Thêm gói dịch vụ' }}
            </h3>
            <div>
              <label class="wh-label" for="package-name">Tên gói *</label>
              <input id="package-name" v-model="packageForm.name" type="text" class="wh-input" />
            </div>
            <div>
              <label class="wh-label" for="package-category">Danh mục</label>
              <select id="package-category" v-model="packageForm.category" class="wh-input">
                <option value="">Chưa phân loại</option>
                <option
                  v-for="category in categories.data.value ?? []"
                  :key="category.code"
                  :value="category.code"
                >
                  {{ category.nameVi }}
                </option>
              </select>
            </div>
            <div class="grid grid-cols-2 gap-2">
              <div>
                <label class="wh-label" for="package-price-from">Giá từ (₫)</label>
                <input id="package-price-from" v-model="packageForm.priceFromVnd" type="number" min="0" inputmode="numeric" class="wh-input" />
              </div>
              <div>
                <label class="wh-label" for="package-price-to">Giá đến (₫)</label>
                <input id="package-price-to" v-model="packageForm.priceToVnd" type="number" min="0" inputmode="numeric" class="wh-input" />
              </div>
            </div>
            <div>
              <label class="wh-label" for="package-unit">Đơn vị tính giá</label>
              <input id="package-unit" v-model="packageForm.unit" type="text" class="wh-input" placeholder="gói, bàn, buổi, bộ…" />
            </div>
            <div>
              <label class="wh-label" for="package-includes">Bao gồm (mỗi dòng một mục)</label>
              <textarea id="package-includes" v-model="packageForm.includes" rows="3" class="wh-input" />
            </div>
            <div>
              <label class="wh-label" for="package-excludes">Không bao gồm (mỗi dòng một mục)</label>
              <textarea id="package-excludes" v-model="packageForm.excludes" rows="3" class="wh-input" />
            </div>
            <div>
              <label class="wh-label" for="package-surcharges">Phụ phí (mỗi dòng: tên | ghi chú)</label>
              <textarea id="package-surcharges" v-model="packageForm.surcharges" rows="2" class="wh-input" placeholder="Đi tỉnh xa | tính theo km" />
            </div>
            <div class="flex flex-wrap gap-2">
              <UButton type="submit" color="primary" :loading="packageSaving" :disabled="packageSaving">
                {{ editingPackageId ? 'Lưu thay đổi' : 'Thêm gói' }}
              </UButton>
              <UButton
                v-if="editingPackageId"
                type="button"
                color="neutral"
                variant="ghost"
                @click="resetPackageForm"
              >
                Huỷ sửa
              </UButton>
            </div>
          </form>

          <div class="lg:col-span-3">
            <PlanningState
              :loading="packagesLoading"
              :error="packagesError"
              :empty="packages.length === 0"
              empty-text="Chưa có gói dịch vụ nào. Thêm gói đầu tiên ở biểu mẫu bên cạnh."
              error-fallback="Không tải được gói dịch vụ."
              @retry="loadPackages"
            >
              <ul class="space-y-3">
                <li
                  v-for="pkg in packages"
                  :key="pkg.id"
                  class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-4"
                >
                  <div class="flex flex-wrap items-start gap-2">
                    <div class="min-w-0 flex-1">
                      <p class="font-semibold">{{ pkg.name }}</p>
                      <p class="text-sm text-(--wh-text-muted)">
                        {{ codeLabel(categoryLabels, pkg.category) }}
                        <template v-if="pkg.category"> · </template>
                        {{ priceRangeText(pkg.priceFromVnd, pkg.priceToVnd, pkg.unit) }}
                      </p>
                      <p v-if="(pkg.includes?.length ?? 0) > 0" class="mt-1 text-sm text-(--wh-text-muted)">
                        Bao gồm: {{ pkg.includes?.join(', ') }}
                      </p>
                    </div>
                    <UButton color="neutral" variant="soft" size="sm" @click="startEditPackage(pkg)">
                      Sửa
                    </UButton>
                    <UButton
                      color="error"
                      variant="ghost"
                      size="sm"
                      icon="i-lucide-trash-2"
                      :loading="deletingPackageId === pkg.id"
                      @click="deletePackage(pkg)"
                    >
                      Xoá
                    </UButton>
                  </div>
                </li>
              </ul>
            </PlanningState>
          </div>
        </div>
      </section>

      <!-- Coupons -->
      <section v-else-if="activeTab === 'ma-uu-dai'" aria-labelledby="ma-heading" class="mt-8">
        <h2 id="ma-heading" class="text-2xl font-bold">Mã ưu đãi</h2>
        <p class="mt-1 max-w-2xl text-(--wh-text-muted)">
          Mã thường và mã “lịch trống” (empty-slot) cho ngày còn trống gần.
          Cặp đôi kiểm tra mã trước khi đặt; hệ thống tự chặn mã hết hạn.
        </p>
        <div class="mt-6 grid items-start gap-6 lg:grid-cols-5">
          <form
            class="space-y-4 rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5 lg:col-span-2"
            @submit.prevent="saveCoupon"
          >
            <h3 class="font-semibold">
              {{ editingCouponId ? 'Sửa mã ưu đãi' : 'Tạo mã ưu đãi' }}
            </h3>
            <div class="grid grid-cols-2 gap-2">
              <div>
                <label class="wh-label" for="coupon-code">Mã *</label>
                <input id="coupon-code" v-model="couponForm.code" type="text" class="wh-input uppercase" placeholder="CUOI2026" />
              </div>
              <div>
                <label class="wh-label" for="coupon-kind">Loại mã</label>
                <select id="coupon-kind" v-model="couponForm.kind" class="wh-input">
                  <option value="standard">Mã ưu đãi thường</option>
                  <option value="empty_slot">Ưu đãi lịch trống</option>
                </select>
              </div>
            </div>
            <div>
              <label class="wh-label" for="coupon-title">Tiêu đề ưu đãi *</label>
              <input id="coupon-title" v-model="couponForm.title" type="text" class="wh-input" placeholder="Ví dụ: Giảm cho ngày cưới tháng 12" />
            </div>
            <div class="grid grid-cols-2 gap-2">
              <div>
                <label class="wh-label" for="coupon-type">Kiểu giảm</label>
                <select id="coupon-type" v-model="couponForm.discountType" class="wh-input">
                  <option value="percent">Theo phần trăm (%)</option>
                  <option value="fixed">Số tiền cố định (₫)</option>
                </select>
              </div>
              <div>
                <label class="wh-label" for="coupon-value">Mức giảm</label>
                <input id="coupon-value" v-model="couponForm.discountValue" type="number" min="0" inputmode="numeric" class="wh-input" />
              </div>
              <div>
                <label class="wh-label" for="coupon-max">Giảm tối đa (₫)</label>
                <input id="coupon-max" v-model="couponForm.maxDiscountVnd" type="number" min="0" inputmode="numeric" class="wh-input" />
              </div>
              <div>
                <label class="wh-label" for="coupon-min">Đơn tối thiểu (₫)</label>
                <input id="coupon-min" v-model="couponForm.minAmountVnd" type="number" min="0" inputmode="numeric" class="wh-input" />
              </div>
              <div>
                <label class="wh-label" for="coupon-from">Hiệu lực từ</label>
                <input id="coupon-from" v-model="couponForm.validFrom" type="date" class="wh-input" />
              </div>
              <div>
                <label class="wh-label" for="coupon-until">Hạn dùng</label>
                <input id="coupon-until" v-model="couponForm.validUntil" type="date" class="wh-input" />
              </div>
              <div>
                <label class="wh-label" for="coupon-category">Danh mục áp dụng</label>
                <select id="coupon-category" v-model="couponForm.category" class="wh-input">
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
                <label class="wh-label" for="coupon-province">Tỉnh / thành áp dụng</label>
                <select id="coupon-province" v-model="couponForm.province" class="wh-input">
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
                <label class="wh-label" for="coupon-status">Trạng thái</label>
                <select id="coupon-status" v-model="couponForm.active" class="wh-input">
                  <option value="true">Đang hoạt động</option>
                  <option value="false">Tạm dừng</option>
                </select>
              </div>
            </div>
            <div class="flex flex-wrap gap-2">
              <UButton type="submit" color="primary" :loading="couponSaving" :disabled="couponSaving">
                {{ editingCouponId ? 'Lưu thay đổi' : 'Tạo mã' }}
              </UButton>
              <UButton
                v-if="editingCouponId"
                type="button"
                color="neutral"
                variant="ghost"
                @click="resetCouponForm"
              >
                Huỷ sửa
              </UButton>
            </div>
          </form>

          <div class="lg:col-span-3">
            <PlanningState
              :loading="couponsLoading"
              :error="couponsError"
              :empty="coupons.length === 0"
              empty-text="Chưa có mã ưu đãi nào. Tạo mã đầu tiên ở biểu mẫu bên cạnh."
              error-fallback="Không tải được mã ưu đãi."
              @retry="loadCoupons"
            >
              <ul class="space-y-3">
                <li
                  v-for="coupon in coupons"
                  :key="coupon.id ?? coupon.code"
                  class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-4"
                >
                  <div class="flex flex-wrap items-start gap-2">
                    <div class="min-w-0 flex-1">
                      <p class="flex flex-wrap items-center gap-2 font-semibold">
                        <code class="font-mono">{{ coupon.code }}</code>
                        <UBadge color="warning" variant="soft">
                          {{ couponKindLabel(coupon.kind) }}
                        </UBadge>
                        <UBadge
                          :color="coupon.active === false ? 'neutral' : 'success'"
                          variant="soft"
                        >
                          {{ coupon.active === false ? 'Tạm dừng' : 'Đang hoạt động' }}
                        </UBadge>
                      </p>
                      <p class="mt-1 text-sm text-(--wh-text-muted)">
                        {{ coupon.title ?? discountText(coupon) }}
                        <template v-if="coupon.title"> · {{ discountText(coupon) }}</template>
                        <template v-if="coupon.validUntil">
                          · hạn {{ formatDate(coupon.validUntil) }}
                        </template>
                        <template v-if="(coupon.categories?.length ?? 0) > 0">
                          ·
                          {{
                            coupon.categories
                              ?.map((c) => codeLabel(categoryLabels, c))
                              .join(', ')
                          }}
                        </template>
                        <template v-if="(coupon.provinces?.length ?? 0) > 0">
                          ·
                          {{
                            coupon.provinces
                              ?.map((c) => codeLabel(provinceLabels, c))
                              .join(', ')
                          }}
                        </template>
                      </p>
                    </div>
                    <UButton
                      v-if="coupon.id"
                      color="neutral"
                      variant="soft"
                      size="sm"
                      @click="startEditCoupon(coupon)"
                    >
                      Sửa
                    </UButton>
                  </div>
                </li>
              </ul>
            </PlanningState>
          </div>
        </div>
      </section>

      <!-- Leads -->
      <section v-else-if="activeTab === 'yeu-cau'" aria-labelledby="leads-heading" class="mt-8">
        <h2 id="leads-heading" class="text-2xl font-bold">Yêu cầu báo giá từ cặp đôi</h2>
        <p class="mt-1 text-(--wh-text-muted)">
          Phản hồi nhanh giúp tăng tỉ lệ chốt. Số điện thoại của cặp đôi chỉ
          hiện khi họ đồng ý chia sẻ.
        </p>
        <div class="mt-6 grid items-start gap-6 lg:grid-cols-5">
          <div class="lg:col-span-2">
            <PlanningState
              :loading="leadsLoading"
              :error="leadsError"
              :empty="leads.length === 0"
              empty-text="Chưa có yêu cầu báo giá nào. Khi cặp đôi gửi yêu cầu tới gian hàng của bạn, yêu cầu sẽ hiện ở đây."
              error-fallback="Không tải được yêu cầu báo giá."
              @retry="loadLeads"
            >
              <ul class="space-y-3">
                <li v-for="lead in leads" :key="lead.id">
                  <button
                    type="button"
                    class="w-full rounded-2xl border p-4 text-left transition"
                    :class="
                      lead.id === selectedLeadId
                        ? 'border-(--wh-brand) bg-(--wh-brand-soft)'
                        : 'border-(--wh-border) bg-(--wh-surface) hover:border-(--wh-brand)'
                    "
                    :aria-current="lead.id === selectedLeadId ? 'true' : undefined"
                    @click="selectLead(lead.id)"
                  >
                    <span class="flex flex-wrap items-center gap-2">
                      <span class="font-semibold">
                        {{
                          lead.request?.coupleName ??
                          lead.coupleName ??
                          'Yêu cầu báo giá'
                        }}
                      </span>
                      <UBadge color="primary" variant="soft">
                        {{ leadStatusLabel(lead.status) }}
                      </UBadge>
                    </span>
                    <span class="mt-1 block text-sm text-(--wh-text-muted)">
                      <template v-if="lead.request?.category ?? lead.category">
                        {{ codeLabel(categoryLabels, lead.request?.category ?? lead.category) }}
                      </template>
                      <template v-if="lead.request?.eventDate ?? lead.eventDate">
                        · {{ formatDate(lead.request?.eventDate ?? lead.eventDate) }}
                      </template>
                      <template v-if="lead.request?.province ?? lead.province">
                        · {{ codeLabel(provinceLabels, lead.request?.province ?? lead.province) }}
                      </template>
                    </span>
                    <span v-if="lead.createdAt" class="mt-1 block text-xs text-(--wh-text-muted)">
                      Nhận {{ formatDateTime(lead.createdAt) }}
                    </span>
                  </button>
                </li>
              </ul>
            </PlanningState>
          </div>

          <div class="lg:col-span-3">
            <PlanningState
              :loading="leadDetailLoading"
              :error="leadDetailError"
              error-fallback="Không tải được chi tiết yêu cầu."
              @retry="selectedLeadId && selectLead(selectedLeadId)"
            >
              <div
                v-if="!leadDetail"
                class="rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-6 text-center text-(--wh-text-muted)"
              >
                Chọn một yêu cầu ở danh sách để xem nhu cầu của cặp đôi và gửi
                báo giá.
              </div>
              <div v-else class="space-y-6">
                <article class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5">
                  <div class="flex flex-wrap items-center gap-2">
                    <h3 class="font-semibold">
                      {{ leadRequest?.coupleName ?? leadDetail.coupleName ?? 'Cặp đôi' }}
                    </h3>
                    <UBadge color="primary" variant="soft">
                      {{ leadStatusLabel(leadDetail.status) }}
                    </UBadge>
                  </div>
                  <dl class="mt-3 grid gap-2 text-sm sm:grid-cols-2">
                    <div v-if="leadRequest?.category">
                      <dt class="text-(--wh-text-muted)">Hạng mục</dt>
                      <dd class="font-medium">{{ codeLabel(categoryLabels, leadRequest.category) }}</dd>
                    </div>
                    <div v-if="leadRequest?.eventDate">
                      <dt class="text-(--wh-text-muted)">Ngày tổ chức</dt>
                      <dd class="font-medium">{{ formatDate(leadRequest.eventDate) }}</dd>
                    </div>
                    <div v-if="leadRequest?.province">
                      <dt class="text-(--wh-text-muted)">Tỉnh / thành</dt>
                      <dd class="font-medium">{{ codeLabel(provinceLabels, leadRequest.province) }}</dd>
                    </div>
                    <div v-if="leadRequest?.venue">
                      <dt class="text-(--wh-text-muted)">Địa điểm</dt>
                      <dd class="font-medium">{{ leadRequest.venue }}</dd>
                    </div>
                    <div v-if="leadRequest?.guestCount">
                      <dt class="text-(--wh-text-muted)">Số khách dự kiến</dt>
                      <dd class="font-medium">{{ leadRequest.guestCount }}</dd>
                    </div>
                    <div v-if="leadRequest?.budgetMinVnd || leadRequest?.budgetMaxVnd">
                      <dt class="text-(--wh-text-muted)">Ngân sách cặp đôi</dt>
                      <dd class="font-medium">
                        {{ priceRangeText(leadRequest.budgetMinVnd, leadRequest.budgetMaxVnd) }}
                      </dd>
                    </div>
                    <div v-if="leadRequest?.phone ?? leadDetail.phone">
                      <dt class="text-(--wh-text-muted)">Số điện thoại (cặp đôi đã đồng ý chia sẻ)</dt>
                      <dd class="font-medium">{{ leadRequest?.phone ?? leadDetail.phone }}</dd>
                    </div>
                  </dl>
                  <p v-if="leadRequest?.needs" class="mt-3 whitespace-pre-line text-sm">
                    <span class="font-medium">Nhu cầu:</span> {{ leadRequest.needs }}
                  </p>

                  <form class="mt-5 flex flex-wrap items-end gap-2" @submit.prevent="saveLeadStatus">
                    <div class="min-w-48">
                      <label class="wh-label" for="lead-status">Trạng thái xử lý</label>
                      <select id="lead-status" v-model="leadStatus" class="wh-input">
                        <option value="">Chọn trạng thái mới</option>
                        <option
                          v-for="option in leadStatusOptions"
                          :key="option.value"
                          :value="option.value"
                        >
                          {{ option.label }}
                        </option>
                      </select>
                    </div>
                    <UButton
                      type="submit"
                      color="neutral"
                      variant="outline"
                      :loading="leadStatusSaving"
                      :disabled="leadStatusSaving"
                    >
                      Cập nhật trạng thái
                    </UButton>
                  </form>
                </article>

                <article
                  v-if="leadQuotes.length > 0"
                  class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
                >
                  <h3 class="font-semibold">Báo giá đã gửi cho yêu cầu này</h3>
                  <div class="mt-4">
                    <MarketplaceQuoteCompare :quotes="leadQuotes" />
                  </div>
                </article>

                <form
                  class="space-y-4 rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5"
                  @submit.prevent="submitQuote"
                >
                  <h3 class="font-semibold">Gửi báo giá mới</h3>
                  <div class="space-y-2">
                    <div
                      v-for="(item, index) in quoteForm.lineItems"
                      :key="index"
                      class="grid items-end gap-2 sm:grid-cols-[1fr_90px_160px_auto]"
                    >
                      <div>
                        <label class="wh-label" :for="`quote-label-${index}`">Hạng mục</label>
                        <input
                          :id="`quote-label-${index}`"
                          v-model="item.label"
                          type="text"
                          class="wh-input"
                          placeholder="Ví dụ: Gói chụp phóng sự 1 ngày"
                        />
                      </div>
                      <div>
                        <label class="wh-label" :for="`quote-qty-${index}`">Số lượng</label>
                        <input
                          :id="`quote-qty-${index}`"
                          v-model="item.quantity"
                          type="number"
                          min="0"
                          inputmode="numeric"
                          class="wh-input"
                        />
                      </div>
                      <div>
                        <label class="wh-label" :for="`quote-price-${index}`">Đơn giá (₫)</label>
                        <input
                          :id="`quote-price-${index}`"
                          v-model="item.unitPriceVnd"
                          type="number"
                          min="0"
                          inputmode="numeric"
                          class="wh-input"
                        />
                      </div>
                      <UButton
                        type="button"
                        color="error"
                        variant="ghost"
                        icon="i-lucide-trash-2"
                        :aria-label="`Xoá hạng mục ${index + 1}`"
                        @click="removeQuoteLine(index)"
                      />
                    </div>
                    <UButton type="button" color="neutral" variant="soft" size="sm" icon="i-lucide-plus" @click="addQuoteLine">
                      Thêm hạng mục
                    </UButton>
                  </div>
                  <p class="text-sm">
                    Tạm tính:
                    <strong class="tabular-nums">{{ formatMoney(quoteSubtotal) }}</strong>
                    <span class="text-(--wh-text-muted)">
                      ({{ quoteForm.vatIncluded ? 'đã gồm VAT' : 'chưa gồm VAT' }})
                    </span>
                  </p>
                  <div class="grid gap-4 sm:grid-cols-2">
                    <div>
                      <label class="wh-label" for="quote-valid-until">Báo giá hiệu lực đến</label>
                      <input id="quote-valid-until" v-model="quoteForm.validUntil" type="date" class="wh-input" />
                    </div>
                    <div>
                      <label class="wh-label" for="quote-vat-rate">Thuế suất VAT (%)</label>
                      <input
                        id="quote-vat-rate"
                        v-model="quoteForm.vatRatePercent"
                        type="number"
                        min="0"
                        max="100"
                        step="0.1"
                        inputmode="decimal"
                        class="wh-input"
                        placeholder="Để trống dùng mặc định hệ thống"
                      />
                    </div>
                    <label class="flex cursor-pointer items-center gap-2 text-sm font-medium">
                      <input v-model="quoteForm.vatIncluded" type="checkbox" class="size-4 accent-(--wh-brand)" />
                      Giá hạng mục đã gồm VAT (bỏ chọn nếu VAT tính thêm vào tổng)
                    </label>
                  </div>
                  <div>
                    <label class="wh-label" for="quote-excludes">Không bao gồm (mỗi dòng một mục)</label>
                    <textarea id="quote-excludes" v-model="quoteForm.excludes" rows="2" class="wh-input" />
                  </div>
                  <div>
                    <label class="wh-label" for="quote-terms">Điều khoản (đặt cọc, thanh toán, huỷ/đổi lịch…)</label>
                    <textarea id="quote-terms" v-model="quoteForm.terms" rows="3" class="wh-input" />
                  </div>
                  <UAlert
                    v-if="quoteError"
                    color="error"
                    variant="soft"
                    icon="i-lucide-circle-alert"
                    :title="quoteError"
                    role="alert"
                  />
                  <UButton type="submit" color="primary" :loading="quoteSaving" :disabled="quoteSaving">
                    Gửi báo giá
                  </UButton>
                </form>
              </div>
            </PlanningState>
          </div>
        </div>
      </section>

      <!-- Messages -->
      <section v-else-if="activeTab === 'tin-nhan'" aria-labelledby="tin-nhan-heading" class="mt-8">
        <h2 id="tin-nhan-heading" class="text-2xl font-bold">Tin nhắn với cặp đôi</h2>
        <p class="mt-1 text-(--wh-text-muted)">
          Mỗi yêu cầu báo giá mở một cuộc trò chuyện riêng với cặp đôi.
        </p>
        <div class="mt-5">
          <MarketplaceMessageThreads perspective="vendor" />
        </div>
      </section>
    </template>
  </div>
</template>
