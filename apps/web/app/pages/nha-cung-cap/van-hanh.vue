<script setup lang="ts">
import type { OpsList, OpsRecord } from '~/types/vendorOps';
import {
  CRM_STATUS_LABELS,
  formatOpsDateTime,
  formatVnd,
  GARMENT_STATUS_LABELS,
} from '~/types/vendorOps';

// Vendor operations dashboard (GĐ4 #73-#94): CRM pipeline, operations
// calendar, staff/crew/shifts/payroll, garment + equipment inventory,
// studio, venue/BEO, makeup/car/tráp, tasks, reports, templates,
// branch transfers and imports. Booking-scoped workflows act on the
// selected booking; money rates are vendor-entered configuration.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Vận hành nhà cung cấp', robots: 'noindex' });

const api = useApi();
const toast = useToast();
const { selectedOrganization, load: loadOrganizations } = useMyOrganizations();
const orgId = computed(() => selectedOrganization.value?.organizationId ?? null);
const orgBase = computed(() => (orgId.value ? `/organizations/${orgId.value}` : ''));

const tabs = [
  { key: 'crm', label: 'CRM khách' },
  { key: 'lich', label: 'Lịch vận hành' },
  { key: 'nhan-su', label: 'Nhân sự & lương' },
  { key: 'kho', label: 'Kho váy/thiết bị' },
  { key: 'studio', label: 'Studio' },
  { key: 'nha-hang', label: 'Nhà hàng & BEO' },
  { key: 'dich-vu', label: 'Makeup/Xe/Tráp' },
  { key: 'quan-tri', label: 'Việc/Báo cáo/Mẫu' },
] as const;
type TabKey = (typeof tabs)[number]['key'];
const activeTab = ref<TabKey>('crm');

const bookings = ref<OpsRecord[]>([]);
const selectedBookingId = ref<string>('');
const bookingBase = computed(() =>
  selectedBookingId.value ? `/bookings/${selectedBookingId.value}` : '',
);

const lists = reactive<Record<string, OpsRecord[]>>({});
const singles = reactive<Record<string, OpsRecord | null>>({});
const loading = ref(false);

async function fetchList(key: string, path: string) {
  if (!path) return;
  try {
    const data = await api.get<OpsList>(path);
    lists[key] = data.items ?? [];
  } catch {
    lists[key] = [];
  }
}
async function fetchSingle(key: string, path: string) {
  if (!path) return;
  try {
    singles[key] = await api.get<OpsRecord>(path);
  } catch {
    singles[key] = null;
  }
}

async function loadAll() {
  if (!orgId.value) return;
  loading.value = true;
  try {
    const data = await api.get<OpsList>('/bookings', {
      query: { organizationId: orgId.value },
    });
    bookings.value = data.items ?? [];
    if (!selectedBookingId.value && bookings.value[0]?.id) {
      selectedBookingId.value = String(bookings.value[0].id);
    }
    await Promise.all([
      fetchList('crm', `${orgBase.value}/crm-leads`),
      fetchList('calendar', `${orgBase.value}/operations-calendar`),
      fetchList('staff', `${orgBase.value}/staff-profiles`),
      fetchList('shifts', `${orgBase.value}/shifts`),
      fetchList('leave', `${orgBase.value}/leave-requests`),
      fetchList('compRules', `${orgBase.value}/compensation-rules`),
      fetchList('payroll', `${orgBase.value}/payroll-periods`),
      fetchList('garments', `${orgBase.value}/garment-units`),
      fetchList('equipment', `${orgBase.value}/equipment-units`),
      fetchList('equipRentals', `${orgBase.value}/equipment-rentals`),
      fetchList('halls', `${orgBase.value}/halls`),
      fetchList('vehicles', `${orgBase.value}/vehicles`),
      fetchList('tasks', `${orgBase.value}/internal-tasks`),
      fetchList('templates', `${orgBase.value}/templates`),
      fetchList('transfers', `${orgBase.value}/resource-transfers`),
    ]);
    await loadBookingScoped();
  } finally {
    loading.value = false;
  }
}

async function loadBookingScoped() {
  if (!bookingBase.value) return;
  await Promise.all([
    fetchList('crew', `${bookingBase.value}/crew-assignments`),
    fetchList('fittings', `${bookingBase.value}/fitting-appointments`),
    fetchList('handovers', `${bookingBase.value}/garment-handovers`),
    fetchList('retouch', `${bookingBase.value}/retouch-jobs`),
    fetchList('albums', `${bookingBase.value}/album-designs`),
    fetchList('deliveries', `${bookingBase.value}/deliveries`),
    fetchList('tastings', `${bookingBase.value}/food-tastings`),
    fetchList('makeupSubjects', `${bookingBase.value}/makeup-subjects`),
    fetchList('makeupTrials', `${bookingBase.value}/makeup-trials`),
    fetchList('trayDeliveries', `${bookingBase.value}/tray-deliveries`),
    fetchSingle('photoSession', `${bookingBase.value}/photo-session`),
    fetchSingle('banquet', `${bookingBase.value}/banquet-detail`),
    fetchSingle('beo', `${bookingBase.value}/beo`),
    fetchSingle('transport', `${bookingBase.value}/transport-detail`),
    fetchSingle('traySet', `${bookingBase.value}/tray-set`),
  ]);
}

watch(selectedBookingId, loadBookingScoped);

async function act(label: string, run: () => Promise<unknown>) {
  try {
    const result = await run();
    toast.add({ title: label, color: 'success' });
    await loadAll();
    return result;
  } catch (err) {
    toast.add({
      title: err instanceof Error ? err.message : 'Thao tác thất bại',
      color: 'error',
    });
    return null;
  }
}

// --- Forms ------------------------------------------------------------------
const crmForm = reactive({ customerName: '', phone: '', weddingDate: '', source: 'manual', budgetMaxVnd: '', needs: '' });
const staffForm = reactive({ displayName: '', roles: '', employmentType: 'employee', maxShiftsPerDay: 2, minRestHours: 8 });
const crewForm = reactive({ staffId: '', role: '' });
const shiftForm = reactive({ staffId: '', startsAt: '', endsAt: '' });
const compForm = reactive({ kind: 'per_job_fixed', role: '', fixedAmountVnd: '', percent: '' });
const payrollForm = reactive({ label: '', startsAt: '', endsAt: '' });
const garmentForm = reactive({ serial: '', name: '', size: '', color: '', rentalPriceVnd: '', assetDepositVnd: '' });
const equipmentForm = reactive({ serial: '', name: '', kind: 'equipment', assetDepositVnd: '' });
const handoverForm = reactive({ garmentUnitId: '', startsAt: '', endsAt: '' });
const galleryForm = reactive({ photoUrls: '', includedSelectionCount: 30, extraPhotoPriceVnd: '', maxSelectionCount: '' });
const galleryLink = ref('');
const hallForm = reactive({ name: '', capacityTables: '', capacityGuests: '' });
const banquetForm = reactive({ tablesMinimum: 0, tablesExpected: 0, tablesGuaranteed: 0, tablesReserve: 0, menuText: '' });
const makeupForm = reactive({ subjectName: '', artistStaffId: '', startsAt: '', endsAt: '', allergies: '' });
const vehicleForm = reactive({ name: '', plate: '', seats: '' });
const transportForm = reactive({ plate: '', routeText: '', includedKm: 0, actualKm: 0, extraKmRateVnd: 0, includedHours: 0, actualHours: 0, extraHourRateVnd: 0 });
const trayForm = reactive({ region: 'bac', itemsText: '', carrierTeamText: '', shellCount: 0 });
const taskForm = reactive({ title: '', assigneeStaffId: '', dueAt: '' });
const templateForm = reactive({ name: '', kind: 'quote', body: '' });
const importForm = reactive({ kind: 'garments', csv: '' });
const importResult = ref<OpsRecord | null>(null);
const importFileName = ref('');
const importFileError = ref<string | null>(null);

async function onImportFile(event: Event) {
  const file = (event.target as HTMLInputElement).files?.[0];
  if (!file) return;
  importFileName.value = file.name;
  importFileError.value = null;
  try {
    if (file.name.toLowerCase().endsWith('.xlsx')) {
      // Parsed in the browser, then sent via the existing CSV payload.
      importForm.csv = rowsToCsv(await parseXlsxRows(await file.arrayBuffer()));
    } else {
      importForm.csv = await file.text();
    }
  } catch (err) {
    importFileError.value =
      err instanceof Error ? err.message : 'Không đọc được file đã chọn.';
  }
}
const reportKind = ref('revenue');
const reportData = ref<OpsRecord | null>(null);

function num(value: string | number): number | undefined {
  const parsed = Number(value);
  return value === '' || Number.isNaN(parsed) ? undefined : parsed;
}
function lines(text: string): string[] {
  return text.split('\n').map((line) => line.trim()).filter(Boolean);
}

async function loadReport() {
  reportData.value = (await act('Đã tải báo cáo', () =>
    api.get<OpsRecord>(`${orgBase.value}/reports/${reportKind.value}`),
  )) as OpsRecord | null;
}

onMounted(async () => {
  await loadOrganizations();
  await loadAll();
});
</script>

<template>
  <main class="mx-auto w-full max-w-7xl px-4 py-8">
    <div class="flex flex-wrap items-center gap-3">
      <div>
        <h1 class="text-2xl font-semibold">Vận hành nhà cung cấp</h1>
        <p class="text-sm text-(--wh-text-muted)">
          {{ selectedOrganization?.name ?? 'Chưa chọn tổ chức' }} · CRM, nhân
          sự, kho, studio, nhà hàng, makeup/xe/tráp trong một nơi.
        </p>
      </div>
      <UButton to="/nha-cung-cap/quan-ly" color="neutral" variant="outline" class="ml-auto">
        Gian hàng
      </UButton>
      <UButton to="/nha-cung-cap/dat-lich" color="neutral" variant="outline">
        Đặt lịch & thanh toán
      </UButton>
    </div>

    <div class="mt-5 flex flex-wrap items-end gap-3">
      <UFormField label="Booking đang xử lý">
        <USelect
          v-model="selectedBookingId"
          class="min-w-72"
          :items="bookings.map((bk) => ({
            label: `${formatOpsDateTime(bk.startsAt)} · ${bk.status ?? ''} · ${formatVnd(bk.totalVnd)}`,
            value: String(bk.id),
          }))"
          placeholder="Chưa có booking"
        />
      </UFormField>
      <UButton :loading="loading" color="neutral" variant="soft" @click="loadAll">
        Tải lại
      </UButton>
    </div>

    <nav class="mt-6 flex gap-1 overflow-x-auto border-b border-(--wh-border)" aria-label="Mục vận hành">
      <button
        v-for="tab in tabs"
        :key="tab.key"
        type="button"
        class="whitespace-nowrap px-3 py-2 text-sm"
        :class="activeTab === tab.key ? 'border-b-2 border-(--wh-brand) font-semibold' : 'text-(--wh-text-muted)'"
        @click="activeTab = tab.key"
      >
        {{ tab.label }}
      </button>
    </nav>

    <!-- CRM -->
    <section v-if="activeTab === 'crm'" class="mt-6 space-y-6">
      <form
        class="grid gap-3 rounded-xl border border-(--wh-border) p-4 md:grid-cols-3"
        @submit.prevent="act('Đã thêm lead CRM', () => api.post(`${orgBase}/crm-leads`, { ...crmForm, budgetMaxVnd: num(crmForm.budgetMaxVnd) }))"
      >
        <UFormField label="Tên khách"><UInput v-model="crmForm.customerName" required class="w-full" /></UFormField>
        <UFormField label="Số điện thoại"><UInput v-model="crmForm.phone" class="w-full" /></UFormField>
        <UFormField label="Ngày cưới"><UInput v-model="crmForm.weddingDate" type="date" class="w-full" /></UFormField>
        <UFormField label="Nguồn khách"><UInput v-model="crmForm.source" class="w-full" /></UFormField>
        <UFormField label="Ngân sách tối đa (VNĐ)"><UInput v-model="crmForm.budgetMaxVnd" type="number" class="w-full" /></UFormField>
        <UFormField label="Nhu cầu"><UInput v-model="crmForm.needs" class="w-full" /></UFormField>
        <UButton type="submit" class="self-end">Thêm lead</UButton>
      </form>
      <div class="overflow-x-auto rounded-xl border border-(--wh-border)">
        <table class="w-full text-left text-sm">
          <thead><tr class="border-b border-(--wh-border)">
            <th class="p-3">Khách</th><th class="p-3">Nguồn</th><th class="p-3">Ngày cưới</th>
            <th class="p-3">Ngân sách</th><th class="p-3">Trạng thái</th><th class="p-3">Thao tác</th>
          </tr></thead>
          <tbody>
            <tr v-for="lead in lists.crm ?? []" :key="String(lead.id)" class="border-b border-(--wh-border)">
              <td class="p-3">{{ lead.customerName || '—' }}<br><span class="text-xs text-(--wh-text-muted)">{{ lead.phone }}</span></td>
              <td class="p-3">{{ lead.source }}</td>
              <td class="p-3">{{ lead.weddingDate || '—' }}</td>
              <td class="p-3">{{ formatVnd(lead.budgetMaxVnd) }}</td>
              <td class="p-3"><UBadge color="neutral" variant="soft">{{ CRM_STATUS_LABELS[String(lead.status)] ?? lead.status }}</UBadge></td>
              <td class="p-3">
                <div class="flex gap-1">
                  <UButton size="xs" variant="soft" @click="act('Đã cập nhật trạng thái', () => api.request(`${orgBase}/crm-leads/${lead.id}`, { method: 'PATCH', body: { status: 'consulting' } }))">Tư vấn</UButton>
                  <UButton size="xs" variant="soft" color="error" @click="act('Đã ghi lead mất', () => api.request(`${orgBase}/crm-leads/${lead.id}`, { method: 'PATCH', body: { status: 'lost', lostReason: 'Khách chọn nơi khác' } }))">Mất</UButton>
                </div>
              </td>
            </tr>
            <tr v-if="!(lists.crm ?? []).length"><td colspan="6" class="p-4 text-(--wh-text-muted)">Chưa có lead nào.</td></tr>
          </tbody>
        </table>
      </div>
    </section>

    <!-- Calendar -->
    <section v-else-if="activeTab === 'lich'" class="mt-6">
      <ul class="divide-y divide-(--wh-border) rounded-xl border border-(--wh-border)">
        <li v-for="(item, index) in lists.calendar ?? []" :key="index" class="flex flex-wrap gap-3 p-3 text-sm">
          <UBadge color="neutral" variant="soft">{{ item.kind }}</UBadge>
          <span class="font-medium">{{ item.title }}</span>
          <span class="text-(--wh-text-muted)">{{ formatOpsDateTime(item.startsAt) }} → {{ formatOpsDateTime(item.endsAt) }}</span>
        </li>
        <li v-if="!(lists.calendar ?? []).length" class="p-4 text-sm text-(--wh-text-muted)">Chưa có lịch vận hành.</li>
      </ul>
    </section>

    <!-- Staff -->
    <section v-else-if="activeTab === 'nhan-su'" class="mt-6 space-y-8">
      <form class="grid gap-3 rounded-xl border border-(--wh-border) p-4 md:grid-cols-3"
        @submit.prevent="act('Đã thêm nhân sự', () => api.post(`${orgBase}/staff-profiles`, { ...staffForm, roles: staffForm.roles.split(',').map((r) => r.trim()).filter(Boolean) }))">
        <UFormField label="Tên nhân sự"><UInput v-model="staffForm.displayName" required class="w-full" /></UFormField>
        <UFormField label="Vai trò (phẩy)"><UInput v-model="staffForm.roles" placeholder="photographer, makeup" class="w-full" /></UFormField>
        <UFormField label="Loại">
          <USelect v-model="staffForm.employmentType" class="w-full" :items="[
            { label: 'Nhân viên', value: 'employee' }, { label: 'Freelancer', value: 'freelancer' }, { label: 'Cộng tác viên', value: 'collaborator' },
          ]" />
        </UFormField>
        <UFormField label="Giới hạn ca/ngày"><UInput v-model.number="staffForm.maxShiftsPerDay" type="number" class="w-full" /></UFormField>
        <UFormField label="Nghỉ tối thiểu (giờ)"><UInput v-model.number="staffForm.minRestHours" type="number" class="w-full" /></UFormField>
        <UButton type="submit" class="self-end">Thêm nhân sự</UButton>
      </form>
      <ul class="grid gap-3 md:grid-cols-2">
        <li v-for="staff in lists.staff ?? []" :key="String(staff.id)" class="rounded-xl border border-(--wh-border) p-4 text-sm">
          <strong>{{ staff.displayName }}</strong>
          <span class="text-(--wh-text-muted)"> · {{ (staff.roles as string[] | undefined)?.join(', ') }} · {{ staff.status }}</span>
        </li>
      </ul>

      <div class="grid gap-6 lg:grid-cols-2">
        <form class="space-y-3 rounded-xl border border-(--wh-border) p-4"
          @submit.prevent="act('Đã mời ekip cho booking', () => api.post(`${bookingBase}/crew-assignments`, crewForm))">
          <h2 class="font-semibold">Phân công ekip theo booking</h2>
          <UFormField label="Nhân sự">
            <USelect v-model="crewForm.staffId" class="w-full" :items="(lists.staff ?? []).map((st) => ({ label: String(st.displayName), value: String(st.id) }))" />
          </UFormField>
          <UFormField label="Vai trò trong ekip"><UInput v-model="crewForm.role" class="w-full" /></UFormField>
          <UButton type="submit" :disabled="!selectedBookingId">Mời ekip</UButton>
          <ul class="space-y-1 text-sm">
            <li v-for="crew in lists.crew ?? []" :key="String(crew.id)">
              {{ crew.staffName }} · {{ crew.role }} · <UBadge color="neutral" variant="soft">{{ crew.status }}</UBadge>
              <UButton size="xs" variant="ghost" @click="act('Đã hoàn thành phân công', () => api.post(`/crew-assignments/${crew.id}/status`, { status: 'completed' }))">Hoàn thành</UButton>
            </li>
          </ul>
        </form>

        <form class="space-y-3 rounded-xl border border-(--wh-border) p-4"
          @submit.prevent="act('Đã xếp ca', () => api.post(`${orgBase}/shifts`, shiftForm))">
          <h2 class="font-semibold">Ca làm</h2>
          <UFormField label="Nhân sự">
            <USelect v-model="shiftForm.staffId" class="w-full" :items="(lists.staff ?? []).map((st) => ({ label: String(st.displayName), value: String(st.id) }))" />
          </UFormField>
          <UFormField label="Bắt đầu"><UInput v-model="shiftForm.startsAt" type="datetime-local" class="w-full" /></UFormField>
          <UFormField label="Kết thúc"><UInput v-model="shiftForm.endsAt" type="datetime-local" class="w-full" /></UFormField>
          <UButton type="submit">Xếp ca</UButton>
          <ul class="space-y-1 text-sm">
            <li v-for="shift in lists.shifts ?? []" :key="String(shift.id)">
              {{ shift.staffName }} · {{ formatOpsDateTime(shift.startsAt) }} → {{ formatOpsDateTime(shift.endsAt) }}
            </li>
          </ul>
        </form>
      </div>

      <div class="grid gap-6 lg:grid-cols-2">
        <form class="space-y-3 rounded-xl border border-(--wh-border) p-4"
          @submit.prevent="act('Đã tạo quy tắc lương/hoa hồng', () => api.post(`${orgBase}/compensation-rules`, { kind: compForm.kind, role: compForm.role, fixedAmountVnd: num(compForm.fixedAmountVnd), percent: num(compForm.percent) }))">
          <h2 class="font-semibold">Quy tắc lương khoán / hoa hồng (tự cấu hình)</h2>
          <UFormField label="Loại">
            <USelect v-model="compForm.kind" class="w-full" :items="[
              { label: 'Khoán theo việc', value: 'per_job_fixed' },
              { label: '% giá trị booking', value: 'percent_of_booking' },
              { label: 'Khoán theo ca chấm công', value: 'per_shift_fixed' },
            ]" />
          </UFormField>
          <UFormField label="Vai trò áp dụng"><UInput v-model="compForm.role" class="w-full" /></UFormField>
          <UFormField label="Số tiền khoán (VNĐ)"><UInput v-model="compForm.fixedAmountVnd" type="number" class="w-full" /></UFormField>
          <UFormField label="Phần trăm (%)"><UInput v-model="compForm.percent" type="number" class="w-full" /></UFormField>
          <UButton type="submit">Thêm quy tắc</UButton>
          <ul class="space-y-1 text-sm">
            <li v-for="rule in lists.compRules ?? []" :key="String(rule.id)">
              {{ rule.kind }} · {{ rule.role || 'mọi vai trò' }} · {{ formatVnd(rule.fixedAmountVnd) }}<template v-if="rule.percent"> · {{ rule.percent }}%</template>
            </li>
          </ul>
        </form>

        <form class="space-y-3 rounded-xl border border-(--wh-border) p-4"
          @submit.prevent="act('Đã tạo kỳ lương', () => api.post(`${orgBase}/payroll-periods`, payrollForm))">
          <h2 class="font-semibold">Kỳ lương & phiếu đầu vào</h2>
          <UFormField label="Tên kỳ"><UInput v-model="payrollForm.label" required class="w-full" /></UFormField>
          <UFormField label="Từ ngày"><UInput v-model="payrollForm.startsAt" type="date" class="w-full" /></UFormField>
          <UFormField label="Đến ngày"><UInput v-model="payrollForm.endsAt" type="date" class="w-full" /></UFormField>
          <UButton type="submit">Tạo kỳ</UButton>
          <ul class="space-y-2 text-sm">
            <li v-for="period in lists.payroll ?? []" :key="String(period.id)">
              <strong>{{ period.label }}</strong> · {{ period.status }}
              <UButton v-if="period.status !== 'locked'" size="xs" variant="soft"
                @click="act('Đã khóa kỳ và sinh phiếu lương', () => api.post(`${orgBase}/payroll-periods/${period.id}/lock`))">Khóa kỳ</UButton>
              <ul class="ml-4 list-disc">
                <li v-for="slip in (period.payslips as OpsRecord[] | undefined) ?? []" :key="String(slip.id)">
                  {{ slip.staffName }}: {{ formatVnd(slip.totalVnd) }}
                </li>
              </ul>
            </li>
          </ul>
        </form>
      </div>
    </section>

    <!-- Inventory -->
    <section v-else-if="activeTab === 'kho'" class="mt-6 space-y-8">
      <form class="grid gap-3 rounded-xl border border-(--wh-border) p-4 md:grid-cols-3"
        @submit.prevent="act('Đã thêm váy/áo vào kho', () => api.post(`${orgBase}/garment-units`, { ...garmentForm, rentalPriceVnd: num(garmentForm.rentalPriceVnd), assetDepositVnd: num(garmentForm.assetDepositVnd) }))">
        <UFormField label="Mã serial"><UInput v-model="garmentForm.serial" required class="w-full" /></UFormField>
        <UFormField label="Tên váy/áo"><UInput v-model="garmentForm.name" required class="w-full" /></UFormField>
        <UFormField label="Size"><UInput v-model="garmentForm.size" class="w-full" /></UFormField>
        <UFormField label="Màu"><UInput v-model="garmentForm.color" class="w-full" /></UFormField>
        <UFormField label="Giá thuê (VNĐ)"><UInput v-model="garmentForm.rentalPriceVnd" type="number" class="w-full" /></UFormField>
        <UFormField label="Ký quỹ tài sản (VNĐ)"><UInput v-model="garmentForm.assetDepositVnd" type="number" class="w-full" /></UFormField>
        <UButton type="submit" class="self-end">Thêm vào kho</UButton>
      </form>
      <div class="overflow-x-auto rounded-xl border border-(--wh-border)">
        <table class="w-full text-left text-sm">
          <thead><tr class="border-b border-(--wh-border)"><th class="p-3">Serial</th><th class="p-3">Tên</th><th class="p-3">Size/màu</th><th class="p-3">Trạng thái</th><th class="p-3">Thao tác</th></tr></thead>
          <tbody>
            <tr v-for="unit in lists.garments ?? []" :key="String(unit.id)" class="border-b border-(--wh-border)">
              <td class="p-3">{{ unit.serial }}</td><td class="p-3">{{ unit.name }}</td>
              <td class="p-3">{{ unit.size }} / {{ unit.color }}</td>
              <td class="p-3"><UBadge color="neutral" variant="soft">{{ GARMENT_STATUS_LABELS[String(unit.status)] ?? unit.status }}</UBadge></td>
              <td class="p-3">
                <UButton size="xs" variant="soft" @click="act('Đã chuyển trạng thái váy', () => api.request(`${orgBase}/garment-units/${unit.id}`, { method: 'PATCH', body: { status: unit.status === 'available' ? 'cleaning' : 'available' } }))">
                  {{ unit.status === 'available' ? 'Đem giặt' : 'Sẵn sàng' }}
                </UButton>
              </td>
            </tr>
          </tbody>
        </table>
      </div>

      <form class="grid gap-3 rounded-xl border border-(--wh-border) p-4 md:grid-cols-4"
        @submit.prevent="act('Đã giao váy theo booking', () => api.post(`${bookingBase}/garment-handovers`, handoverForm))">
        <UFormField label="Váy giao cho booking">
          <USelect v-model="handoverForm.garmentUnitId" class="w-full" :items="(lists.garments ?? []).map((u) => ({ label: `${u.serial} · ${u.name} (${GARMENT_STATUS_LABELS[String(u.status)] ?? u.status})`, value: String(u.id) }))" />
        </UFormField>
        <UFormField label="Từ"><UInput v-model="handoverForm.startsAt" type="datetime-local" class="w-full" /></UFormField>
        <UFormField label="Đến"><UInput v-model="handoverForm.endsAt" type="datetime-local" class="w-full" /></UFormField>
        <UButton type="submit" class="self-end" :disabled="!selectedBookingId">Giao váy</UButton>
      </form>
      <ul class="space-y-1 text-sm">
        <li v-for="handover in lists.handovers ?? []" :key="String(handover.id)">
          {{ handover.serial }} · {{ handover.status }} · ký quỹ {{ formatVnd(handover.assetDepositVnd) }}
          <UButton v-if="handover.status === 'checked_out'" size="xs" variant="soft"
            @click="act('Đã nhận trả váy, chuyển giặt', () => api.post(`/garment-handovers/${handover.id}/inspect`, { outcome: 'cleaning', damageDeductionVnd: 0 }))">
            Nhận trả → giặt
          </UButton>
        </li>
      </ul>

      <form class="grid gap-3 rounded-xl border border-(--wh-border) p-4 md:grid-cols-4"
        @submit.prevent="act('Đã thêm thiết bị', () => api.post(`${orgBase}/equipment-units`, { ...equipmentForm, assetDepositVnd: num(equipmentForm.assetDepositVnd) }))">
        <UFormField label="Serial thiết bị"><UInput v-model="equipmentForm.serial" required class="w-full" /></UFormField>
        <UFormField label="Tên thiết bị/decor/vỏ tráp"><UInput v-model="equipmentForm.name" required class="w-full" /></UFormField>
        <UFormField label="Loại">
          <USelect v-model="equipmentForm.kind" class="w-full" :items="[
            { label: 'Thiết bị', value: 'equipment' }, { label: 'Đạo cụ decor', value: 'decor' }, { label: 'Vỏ tráp', value: 'tray_shell' },
          ]" />
        </UFormField>
        <UFormField label="Ký quỹ (VNĐ)"><UInput v-model="equipmentForm.assetDepositVnd" type="number" class="w-full" /></UFormField>
        <UButton type="submit" class="self-end">Thêm thiết bị</UButton>
      </form>
      <ul class="grid gap-3 md:grid-cols-2">
        <li v-for="unit in lists.equipment ?? []" :key="String(unit.id)" class="rounded-xl border border-(--wh-border) p-3 text-sm">
          {{ unit.serial }} · {{ unit.name }} · {{ unit.status }}
        </li>
      </ul>
    </section>

    <!-- Studio -->
    <section v-else-if="activeTab === 'studio'" class="mt-6 space-y-6">
      <div class="rounded-xl border border-(--wh-border) p-4 text-sm">
        <h2 class="font-semibold">Buổi chụp & sao lưu</h2>
        <p class="mt-1 text-(--wh-text-muted)">
          Trạng thái: {{ singles.photoSession?.status ?? 'chưa bắt đầu' }} ·
          Sao lưu hoàn tất: {{ singles.photoSession?.backupComplete ? 'đã xong' : 'chưa' }}
        </p>
        <UButton class="mt-3" :disabled="!selectedBookingId"
          @click="act('Đã cập nhật checklist sao lưu', () => api.request(`${bookingBase}/photo-session`, { method: 'PUT', body: { status: 'proofing', shotList: ['Lễ gia tiên', 'Tiệc'], ingestChecklist: [{ label: 'Ingest thẻ nhớ', done: true }, { label: 'Sao lưu 2 bản', done: true }, { label: 'Checksum', done: true }] } }))">
          Hoàn thành ingest/sao lưu/checksum
        </UButton>
      </div>

      <form class="space-y-3 rounded-xl border border-(--wh-border) p-4"
        @submit.prevent="async () => {
          const result = await act('Đã phát hành gallery chọn ảnh', () => api.post(`${bookingBase}/photo-gallery/publish`, {
            photos: lines(galleryForm.photoUrls).map((url, index) => ({ id: `photo-${index + 1}`, url })),
            includedSelectionCount: galleryForm.includedSelectionCount,
            extraPhotoPriceVnd: num(galleryForm.extraPhotoPriceVnd),
            maxSelectionCount: num(galleryForm.maxSelectionCount),
          })) as OpsRecord | null;
          galleryLink = String(result?.galleryPath ?? '');
        }">
        <h2 class="font-semibold">Gallery proofing cho cặp đôi chọn ảnh</h2>
        <UFormField label="Đường dẫn ảnh (mỗi dòng một ảnh)">
          <UTextarea v-model="galleryForm.photoUrls" class="w-full" :rows="4" />
        </UFormField>
        <div class="grid gap-3 md:grid-cols-3">
          <UFormField label="Ảnh gồm trong gói"><UInput v-model.number="galleryForm.includedSelectionCount" type="number" class="w-full" /></UFormField>
          <UFormField label="Giá ảnh thêm (VNĐ)"><UInput v-model="galleryForm.extraPhotoPriceVnd" type="number" class="w-full" /></UFormField>
          <UFormField label="Giới hạn chọn tối đa"><UInput v-model="galleryForm.maxSelectionCount" type="number" class="w-full" /></UFormField>
        </div>
        <UButton type="submit" :disabled="!selectedBookingId">Phát hành gallery</UButton>
        <p v-if="galleryLink" class="text-sm">Link gửi cặp đôi: <NuxtLink :to="galleryLink" class="underline">{{ galleryLink }}</NuxtLink></p>
      </form>

      <div class="grid gap-6 lg:grid-cols-3">
        <div class="rounded-xl border border-(--wh-border) p-4 text-sm">
          <h3 class="font-semibold">Retouch</h3>
          <ul class="mt-2 space-y-1">
            <li v-for="job in lists.retouch ?? []" :key="String(job.id)">Vòng {{ job.round }} · {{ job.status }}</li>
          </ul>
          <UButton class="mt-3" size="sm" :disabled="!selectedBookingId"
            @click="act('Đã tạo việc retouch', () => api.post(`${bookingBase}/retouch-jobs`, { photoIds: [] }))">Tạo việc retouch</UButton>
        </div>
        <div class="rounded-xl border border-(--wh-border) p-4 text-sm">
          <h3 class="font-semibold">Album</h3>
          <ul class="mt-2 space-y-1">
            <li v-for="album in lists.albums ?? []" :key="String(album.id)">Bản {{ album.version }} · {{ album.status }}</li>
          </ul>
          <UButton class="mt-3" size="sm" :disabled="!selectedBookingId"
            @click="act('Đã tạo bản thiết kế album', () => api.post(`${bookingBase}/album-designs`, {}))">Tạo bản album</UButton>
        </div>
        <div class="rounded-xl border border-(--wh-border) p-4 text-sm">
          <h3 class="font-semibold">Giao file</h3>
          <ul class="mt-2 space-y-1">
            <li v-for="delivery in lists.deliveries ?? []" :key="String(delivery.id)">
              {{ delivery.kind }} · hết hạn {{ formatOpsDateTime(delivery.expiresAt) }}
            </li>
          </ul>
          <UButton class="mt-3" size="sm" :disabled="!selectedBookingId"
            @click="act('Đã ghi giao file', () => api.post(`${bookingBase}/deliveries`, { kind: 'files', expiresInDays: 30, retentionDays: 365 }))">Ghi giao file</UButton>
        </div>
      </div>
    </section>

    <!-- Venue -->
    <section v-else-if="activeTab === 'nha-hang'" class="mt-6 space-y-6">
      <form class="grid gap-3 rounded-xl border border-(--wh-border) p-4 md:grid-cols-4"
        @submit.prevent="act('Đã thêm sảnh', () => api.post(`${orgBase}/halls`, { ...hallForm, capacityTables: num(hallForm.capacityTables), capacityGuests: num(hallForm.capacityGuests) }))">
        <UFormField label="Tên sảnh"><UInput v-model="hallForm.name" required class="w-full" /></UFormField>
        <UFormField label="Sức chứa bàn"><UInput v-model="hallForm.capacityTables" type="number" class="w-full" /></UFormField>
        <UFormField label="Sức chứa khách"><UInput v-model="hallForm.capacityGuests" type="number" class="w-full" /></UFormField>
        <UButton type="submit" class="self-end">Thêm sảnh</UButton>
      </form>
      <ul class="flex flex-wrap gap-2 text-sm">
        <li v-for="hall in lists.halls ?? []" :key="String(hall.id)" class="rounded-full border border-(--wh-border) px-3 py-1">
          {{ hall.name }} · {{ hall.capacityTables }} bàn
        </li>
      </ul>

      <form class="space-y-3 rounded-xl border border-(--wh-border) p-4"
        @submit.prevent="act('Đã chốt số bàn/thực đơn', () => api.request(`${bookingBase}/banquet-detail`, { method: 'PATCH', body: { ...banquetForm, menu: lines(banquetForm.menuText).map((name) => ({ name })) } }))">
        <h2 class="font-semibold">Số bàn & thực đơn của booking</h2>
        <div class="grid gap-3 md:grid-cols-4">
          <UFormField label="Bàn tối thiểu"><UInput v-model.number="banquetForm.tablesMinimum" type="number" class="w-full" /></UFormField>
          <UFormField label="Bàn dự kiến"><UInput v-model.number="banquetForm.tablesExpected" type="number" class="w-full" /></UFormField>
          <UFormField label="Bàn bảo đảm"><UInput v-model.number="banquetForm.tablesGuaranteed" type="number" class="w-full" /></UFormField>
          <UFormField label="Bàn dự phòng"><UInput v-model.number="banquetForm.tablesReserve" type="number" class="w-full" /></UFormField>
        </div>
        <UFormField label="Thực đơn (mỗi dòng một món)"><UTextarea v-model="banquetForm.menuText" class="w-full" :rows="3" /></UFormField>
        <div class="flex gap-2">
          <UButton type="submit" :disabled="!selectedBookingId">Lưu số bàn</UButton>
          <UButton color="neutral" variant="soft" :disabled="!selectedBookingId"
            @click="act('Đã đồng bộ số bàn từ sơ đồ/RSVP', () => api.post(`${bookingBase}/banquet-detail/sync-seating`, { seatsPerTable: 10 }))">
            Đồng bộ từ RSVP
          </UButton>
        </div>
        <p class="text-sm text-(--wh-text-muted)">
          Hiện tại: dự kiến {{ singles.banquet?.tablesExpected ?? 0 }} · bảo đảm
          {{ singles.banquet?.tablesGuaranteed ?? 0 }} · dự phòng {{ singles.banquet?.tablesReserve ?? 0 }}
        </p>
      </form>

      <div class="rounded-xl border border-(--wh-border) p-4 text-sm">
        <h2 class="font-semibold">BEO — phiếu vận hành tiệc</h2>
        <pre class="mt-3 overflow-x-auto whitespace-pre-wrap rounded-lg bg-(--wh-surface-muted) p-3 text-xs">{{ JSON.stringify(singles.beo ?? {}, null, 2) }}</pre>
        <UButton class="mt-3" :disabled="!selectedBookingId"
          @click="act('Đã cập nhật BEO', () => api.request(`${bookingBase}/beo`, { method: 'PUT', body: { status: 'final' } }))">
          Chốt BEO
        </UButton>
      </div>
    </section>

    <!-- Makeup / car / tray -->
    <section v-else-if="activeTab === 'dich-vu'" class="mt-6 space-y-8">
      <form class="grid gap-3 rounded-xl border border-(--wh-border) p-4 md:grid-cols-3"
        @submit.prevent="act('Đã thêm khuôn mặt makeup', () => api.post(`${bookingBase}/makeup-subjects`, makeupForm))">
        <UFormField label="Người makeup"><UInput v-model="makeupForm.subjectName" required class="w-full" /></UFormField>
        <UFormField label="Makeup artist">
          <USelect v-model="makeupForm.artistStaffId" class="w-full" :items="(lists.staff ?? []).map((st) => ({ label: String(st.displayName), value: String(st.id) }))" />
        </UFormField>
        <UFormField label="Dị ứng/lưu ý"><UInput v-model="makeupForm.allergies" class="w-full" /></UFormField>
        <UFormField label="Bắt đầu"><UInput v-model="makeupForm.startsAt" type="datetime-local" class="w-full" /></UFormField>
        <UFormField label="Hoàn thành"><UInput v-model="makeupForm.endsAt" type="datetime-local" class="w-full" /></UFormField>
        <UButton type="submit" class="self-end" :disabled="!selectedBookingId">Thêm khuôn mặt</UButton>
      </form>
      <ul class="space-y-1 text-sm">
        <li v-for="subject in lists.makeupSubjects ?? []" :key="String(subject.id)">
          {{ subject.subjectName }} · {{ formatOpsDateTime(subject.startsAt) }} → {{ formatOpsDateTime(subject.endsAt) }}
        </li>
      </ul>

      <div class="grid gap-6 lg:grid-cols-2">
        <form class="space-y-3 rounded-xl border border-(--wh-border) p-4"
          @submit.prevent="act('Đã thêm xe cưới', () => api.post(`${orgBase}/vehicles`, { ...vehicleForm, seats: num(vehicleForm.seats) }))">
          <h2 class="font-semibold">Xe cưới</h2>
          <UFormField label="Tên xe"><UInput v-model="vehicleForm.name" required class="w-full" /></UFormField>
          <UFormField label="Biển số"><UInput v-model="vehicleForm.plate" required class="w-full" /></UFormField>
          <UFormField label="Số ghế"><UInput v-model="vehicleForm.seats" type="number" class="w-full" /></UFormField>
          <UButton type="submit">Thêm xe</UButton>
          <ul class="space-y-1 text-sm">
            <li v-for="vehicle in lists.vehicles ?? []" :key="String(vehicle.id)">{{ vehicle.name }} · {{ vehicle.plate }}</li>
          </ul>
        </form>

        <form class="space-y-3 rounded-xl border border-(--wh-border) p-4"
          @submit.prevent="act('Đã tính phát sinh xe', () => api.request(`${bookingBase}/transport-detail`, { method: 'PATCH', body: { ...transportForm, route: lines(transportForm.routeText) } }))">
          <h2 class="font-semibold">Lộ trình & phát sinh km/giờ</h2>
          <UFormField label="Biển số"><UInput v-model="transportForm.plate" class="w-full" /></UFormField>
          <UFormField label="Lộ trình (mỗi dòng một điểm)"><UTextarea v-model="transportForm.routeText" class="w-full" :rows="2" /></UFormField>
          <div class="grid grid-cols-2 gap-3">
            <UFormField label="Km gồm trong gói"><UInput v-model.number="transportForm.includedKm" type="number" class="w-full" /></UFormField>
            <UFormField label="Km thực tế"><UInput v-model.number="transportForm.actualKm" type="number" class="w-full" /></UFormField>
            <UFormField label="Giá/km thêm"><UInput v-model.number="transportForm.extraKmRateVnd" type="number" class="w-full" /></UFormField>
            <UFormField label="Giờ gồm trong gói"><UInput v-model.number="transportForm.includedHours" type="number" class="w-full" /></UFormField>
            <UFormField label="Giờ thực tế"><UInput v-model.number="transportForm.actualHours" type="number" class="w-full" /></UFormField>
            <UFormField label="Giá/giờ thêm"><UInput v-model.number="transportForm.extraHourRateVnd" type="number" class="w-full" /></UFormField>
          </div>
          <UButton type="submit" :disabled="!selectedBookingId">Tính phát sinh</UButton>
          <p class="text-sm">Phát sinh hiện tại: {{ formatVnd(singles.transport?.overtimeVnd) }}</p>
        </form>
      </div>

      <form class="space-y-3 rounded-xl border border-(--wh-border) p-4"
        @submit.prevent="act('Đã lưu cấu hình bộ tráp', () => api.request(`${bookingBase}/tray-set`, { method: 'PUT', body: { region: trayForm.region, shellCount: trayForm.shellCount, items: lines(trayForm.itemsText).map((name) => ({ name })), carrierTeam: lines(trayForm.carrierTeamText) } }))">
        <h2 class="font-semibold">Bộ tráp / lễ vật & đội bê tráp</h2>
        <div class="grid gap-3 md:grid-cols-3">
          <UFormField label="Vùng miền">
            <USelect v-model="trayForm.region" class="w-full" :items="[
              { label: 'Miền Bắc', value: 'bac' }, { label: 'Miền Trung', value: 'trung' },
              { label: 'Miền Nam', value: 'nam' }, { label: 'Tùy chỉnh', value: 'custom' },
            ]" />
          </UFormField>
          <UFormField label="Số vỏ tráp"><UInput v-model.number="trayForm.shellCount" type="number" class="w-full" /></UFormField>
        </div>
        <UFormField label="Các tráp (mỗi dòng một tráp)"><UTextarea v-model="trayForm.itemsText" class="w-full" :rows="3" /></UFormField>
        <UFormField label="Đội bê tráp (mỗi dòng một người)"><UTextarea v-model="trayForm.carrierTeamText" class="w-full" :rows="3" /></UFormField>
        <div class="flex gap-2">
          <UButton type="submit" :disabled="!selectedBookingId">Lưu bộ tráp</UButton>
          <UButton color="neutral" variant="soft" :disabled="!selectedBookingId"
            @click="act('Đã ghi thu hồi vỏ tráp', () => api.post(`${bookingBase}/tray-deliveries`, { direction: 'return_shells', shellCount: trayForm.shellCount }))">
            Thu hồi vỏ
          </UButton>
        </div>
      </form>
    </section>

    <!-- Admin: tasks/reports/templates/import -->
    <section v-else class="mt-6 space-y-8">
      <form class="grid gap-3 rounded-xl border border-(--wh-border) p-4 md:grid-cols-4"
        @submit.prevent="act('Đã tạo việc nội bộ', () => api.post(`${orgBase}/internal-tasks`, { ...taskForm, bookingId: selectedBookingId || undefined }))">
        <UFormField label="Việc nội bộ"><UInput v-model="taskForm.title" required class="w-full" /></UFormField>
        <UFormField label="Người phụ trách">
          <USelect v-model="taskForm.assigneeStaffId" class="w-full" :items="(lists.staff ?? []).map((st) => ({ label: String(st.displayName), value: String(st.id) }))" />
        </UFormField>
        <UFormField label="Hạn"><UInput v-model="taskForm.dueAt" type="datetime-local" class="w-full" /></UFormField>
        <UButton type="submit" class="self-end">Tạo việc</UButton>
      </form>
      <ul class="space-y-1 text-sm">
        <li v-for="task in lists.tasks ?? []" :key="String(task.id)">
          {{ task.title }} · {{ task.status }} · hạn {{ formatOpsDateTime(task.dueAt) }}
          <UButton v-if="task.status !== 'done'" size="xs" variant="ghost"
            @click="act('Đã hoàn thành việc', () => api.request(`${orgBase}/internal-tasks/${task.id}`, { method: 'PATCH', body: { status: 'done' } }))">Xong</UButton>
        </li>
      </ul>

      <div class="rounded-xl border border-(--wh-border) p-4">
        <h2 class="font-semibold">Báo cáo từ dữ liệu thật</h2>
        <div class="mt-3 flex gap-2">
          <USelect v-model="reportKind" :items="[
            { label: 'Doanh thu', value: 'revenue' }, { label: 'Công nợ', value: 'receivables' },
            { label: 'Tài nguyên', value: 'resources' }, { label: 'Hiệu quả sale', value: 'sales' },
            { label: 'Nhân sự', value: 'staff' }, { label: 'Tồn kho', value: 'inventory' },
          ]" />
          <UButton @click="loadReport">Xem báo cáo</UButton>
        </div>
        <pre v-if="reportData" class="mt-3 overflow-x-auto whitespace-pre-wrap rounded-lg bg-(--wh-surface-muted) p-3 text-xs">{{ JSON.stringify(reportData, null, 2) }}</pre>
      </div>

      <form class="space-y-3 rounded-xl border border-(--wh-border) p-4"
        @submit.prevent="act('Đã lưu mẫu (phiên bản mới)', () => api.post(`${orgBase}/templates`, templateForm))">
        <h2 class="font-semibold">Mẫu báo giá/hợp đồng/kịch bản/checklist</h2>
        <div class="grid gap-3 md:grid-cols-2">
          <UFormField label="Tên mẫu"><UInput v-model="templateForm.name" required class="w-full" /></UFormField>
          <UFormField label="Loại">
            <USelect v-model="templateForm.kind" class="w-full" :items="[
              { label: 'Báo giá', value: 'quote' }, { label: 'Hợp đồng', value: 'contract' },
              { label: 'Kịch bản', value: 'run_sheet' }, { label: 'Checklist', value: 'checklist' },
            ]" />
          </UFormField>
        </div>
        <UFormField label="Nội dung, biến dạng {{customerName}}">
          <UTextarea v-model="templateForm.body" class="w-full" :rows="4" />
        </UFormField>
        <UButton type="submit">Lưu phiên bản mới</UButton>
        <ul class="space-y-1 text-sm">
          <li v-for="template in lists.templates ?? []" :key="String(template.id)">
            {{ template.name }} · {{ template.kind }} · bản {{ template.version }}
          </li>
        </ul>
      </form>

      <form class="space-y-3 rounded-xl border border-(--wh-border) p-4"
        @submit.prevent="async () => { importResult = await act('Đã xem trước nhập dữ liệu', () => api.post(`${orgBase}/imports/preview`, importForm)) as OpsRecord | null; }">
        <h2 class="font-semibold">Nhập dữ liệu từ bảng tính (CSV/XLSX)</h2>
        <UFormField label="File bảng tính (.xlsx đọc ngay trên trình duyệt, hoặc .csv)">
          <input class="wh-input" type="file" accept=".xlsx,.csv,.txt" @change="onImportFile" />
          <p v-if="importFileName" class="mt-1 text-sm text-(--wh-text-muted)">
            Đã chọn: {{ importFileName }} — nội dung đã điền vào ô CSV bên dưới để bạn kiểm tra trước khi nhập.
          </p>
          <p v-if="importFileError" class="mt-1 text-sm text-red-600" role="alert">
            {{ importFileError }}
          </p>
        </UFormField>
        <UFormField label="Loại dữ liệu">
          <USelect v-model="importForm.kind" :items="[
            { label: 'Khách (customerName,phone,weddingDate)', value: 'customers' },
            { label: 'Nhân sự (displayName,phone)', value: 'staff' },
            { label: 'Váy (serial,name,size,color)', value: 'garments' },
            { label: 'Thiết bị (serial,name)', value: 'equipment' },
          ]" />
        </UFormField>
        <UFormField label="Nội dung CSV (dòng đầu là tên cột)">
          <UTextarea v-model="importForm.csv" class="w-full" :rows="5" />
        </UFormField>
        <div class="flex gap-2">
          <UButton type="submit" color="neutral" variant="soft">Xem trước lỗi/trùng</UButton>
          <UButton @click="async () => { importResult = await act('Đã nhập dữ liệu hợp lệ', () => api.post(`${orgBase}/imports/confirm`, importForm)) as OpsRecord | null; }">
            Xác nhận nhập
          </UButton>
        </div>
        <pre v-if="importResult" class="overflow-x-auto whitespace-pre-wrap rounded-lg bg-(--wh-surface-muted) p-3 text-xs">{{ JSON.stringify(importResult, null, 2) }}</pre>
      </form>
    </section>
  </main>
</template>
