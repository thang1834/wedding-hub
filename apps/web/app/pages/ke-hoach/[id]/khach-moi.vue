<script setup lang="ts">
import type {
  GuestHousehold,
  GuestImportPreview,
  GuestSummary,
  WeddingEvent,
} from '~/types/planning';

// Guests (features 20–22): households invited per event, RSVP summary
// and import from paste / CSV / TSV / XLSX with preview + duplicates.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Khách mời', robots: 'noindex' });

const route = useRoute();
const projectId = String(route.params.id);
const api = useApi();
const toast = useToast();
const { basePath } = useWeddingProject(projectId);
const { download, downloading } = useExportDownload(projectId);

const { data, loading, error, refresh } = useSectionData(async () => {
  const [households, events, summary] = await Promise.all([
    api.get<GuestHousehold[]>(`${basePath}/guest-households`),
    api.get<WeddingEvent[]>(`${basePath}/events`).catch(() => []),
    api.get<GuestSummary>(`${basePath}/guest-summary`).catch(() => null),
  ]);
  return { households, events, summary };
});

const search = ref('');
const sideFilter = ref('all');
const filtered = computed(() => {
  const keyword = search.value.trim().toLowerCase();
  return (data.value?.households ?? [])
    .filter((h) => sideFilter.value === 'all' || h.side === sideFilter.value)
    .filter(
      (h) =>
        !keyword ||
        h.name.toLowerCase().includes(keyword) ||
        (h.phone ?? '').includes(keyword) ||
        (h.relation ?? '').toLowerCase().includes(keyword),
    );
});

const eventTitle = (id: string) =>
  data.value?.events.find((event) => event.id === id)?.title ?? 'Sự kiện';

// --- Household form ------------------------------------------------------
const emptyForm = () => ({
  name: '',
  side: 'both',
  relation: '',
  priority: 'should',
  phone: '',
  email: '',
  address: '',
  invitedCount: 1 as string | number,
  plusOnes: '' as string | number,
  children: '' as string | number,
  vegetarianCount: '' as string | number,
  allergyNotes: '',
  eventIds: [] as string[],
  notes: '',
});
const form = reactive(emptyForm());
const editingId = ref<string | null>(null);
const formError = ref<string | null>(null);
const saving = ref(false);

function resetForm() {
  Object.assign(form, emptyForm());
  editingId.value = null;
  formError.value = null;
}

function startEdit(household: GuestHousehold) {
  editingId.value = household.id;
  form.name = household.name;
  form.side = household.side ?? 'both';
  form.relation = household.relation ?? '';
  form.priority = household.priority ?? 'should';
  form.phone = household.phone ?? '';
  form.email = household.email ?? '';
  form.address = household.address ?? '';
  form.invitedCount = household.invitedCount ?? 1;
  form.plusOnes = household.plusOnes ?? '';
  form.children = household.children ?? '';
  form.vegetarianCount = household.vegetarianCount ?? '';
  form.allergyNotes = household.allergyNotes ?? '';
  form.eventIds = [...(household.eventIds ?? [])];
  form.notes = household.notes ?? '';
  formError.value = null;
  window.scrollTo({ top: 0, behavior: 'smooth' });
}

async function onSave() {
  formError.value = null;
  if (!form.name.trim()) {
    formError.value = 'Vui lòng nhập tên hộ khách (ví dụ: Gia đình bác Hùng).';
    return;
  }
  const body = {
    name: form.name.trim(),
    side: form.side,
    relation: optionalText(form.relation),
    priority: form.priority,
    phone: optionalText(form.phone),
    email: optionalText(form.email),
    address: optionalText(form.address),
    invitedCount: optionalNumber(form.invitedCount) ?? 1,
    plusOnes: optionalNumber(form.plusOnes),
    children: optionalNumber(form.children),
    vegetarianCount: optionalNumber(form.vegetarianCount),
    allergyNotes: optionalText(form.allergyNotes),
    eventIds: form.eventIds,
    notes: optionalText(form.notes),
  };
  saving.value = true;
  try {
    if (editingId.value) {
      await api.request(`${basePath}/guest-households/${editingId.value}`, {
        method: 'PATCH',
        body,
      });
      toast.add({ title: 'Đã cập nhật hộ khách', color: 'success' });
    } else {
      await api.post(`${basePath}/guest-households`, body);
      toast.add({ title: 'Đã thêm hộ khách', color: 'success' });
    }
    resetForm();
    await refresh();
  } catch (err) {
    formError.value = errorMessage(err, 'Lưu hộ khách không thành công.');
  } finally {
    saving.value = false;
  }
}

async function onDelete(household: GuestHousehold) {
  if (!window.confirm(`Xoá hộ khách "${household.name}" khỏi danh sách mời?`)) return;
  try {
    await api.request(`${basePath}/guest-households/${household.id}`, { method: 'DELETE' });
    toast.add({ title: 'Đã xoá hộ khách', color: 'success' });
    if (editingId.value === household.id) resetForm();
    await refresh();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Xoá không thành công.'), color: 'error' });
  }
}

// --- Import --------------------------------------------------------------
const importOpen = ref(false);
const importFormat = ref<'csv' | 'tsv' | 'paste' | 'xlsx'>('paste');
const importText = ref('');
const importBase64 = ref<string | null>(null);
const importFileName = ref('');
const preview = ref<GuestImportPreview | null>(null);
const mapping = reactive<Record<string, string>>({});
const skipDuplicates = ref(true);
const importError = ref<string | null>(null);
const importing = ref(false);

const mappingTargets = [
  { label: 'Bỏ qua cột này', value: '' },
  { label: 'Tên hộ khách', value: 'name' },
  { label: 'Bên (nhà trai/gái)', value: 'side' },
  { label: 'Quan hệ', value: 'relation' },
  { label: 'Số điện thoại', value: 'phone' },
  { label: 'Email', value: 'email' },
  { label: 'Địa chỉ', value: 'address' },
  { label: 'Số người mời', value: 'invitedCount' },
  { label: 'Người đi kèm', value: 'plusOnes' },
  { label: 'Trẻ em', value: 'children' },
  { label: 'Ăn chay', value: 'vegetarianCount' },
  { label: 'Ghi chú', value: 'notes' },
];

async function onImportFile(event: Event) {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;
  importFileName.value = file.name;
  importError.value = null;
  preview.value = null;
  const lower = file.name.toLowerCase();
  if (lower.endsWith('.xlsx')) {
    // Parse the workbook in the browser and reuse the existing TSV
    // preview payload; only if client parsing is unavailable do we
    // fall back to sending the file to the server as base64.
    try {
      const rows = await parseXlsxRows(await file.arrayBuffer());
      importFormat.value = 'tsv';
      importText.value = rowsToTsv(rows);
      importBase64.value = null;
    } catch (err) {
      importFormat.value = 'xlsx';
      const buffer = await file.arrayBuffer();
      let binary = '';
      const bytes = new Uint8Array(buffer);
      for (let i = 0; i < bytes.length; i += 0x8000) {
        binary += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
      }
      importBase64.value = btoa(binary);
      importText.value = '';
      importError.value =
        err instanceof Error
          ? `${err.message} File sẽ được gửi lên máy chủ để đọc thay thế.`
          : null;
    }
  } else {
    importFormat.value = lower.endsWith('.tsv') ? 'tsv' : 'csv';
    importText.value = await file.text();
    importBase64.value = null;
  }
}

async function runPreview() {
  importError.value = null;
  if (importFormat.value !== 'xlsx' && !importText.value.trim()) {
    importError.value = 'Hãy dán danh sách hoặc chọn file CSV/TSV/XLSX trước.';
    return;
  }
  if (importFormat.value === 'xlsx' && !importBase64.value) {
    importError.value = 'Hãy chọn file XLSX trước.';
    return;
  }
  importing.value = true;
  try {
    const activeMapping = Object.fromEntries(
      Object.entries(mapping).filter(([, target]) => target !== ''),
    );
    preview.value = await api.post<GuestImportPreview>(
      `${basePath}/guest-households/import/preview`,
      {
        format: importFormat.value,
        content: importFormat.value === 'xlsx' ? undefined : importText.value,
        contentBase64: importFormat.value === 'xlsx' ? importBase64.value : undefined,
        mapping: Object.keys(activeMapping).length > 0 ? activeMapping : undefined,
      },
    );
    for (const header of preview.value.headers) {
      if (!(header in mapping)) mapping[header] = '';
    }
  } catch (err) {
    importError.value = errorMessage(err, 'Đọc danh sách nhập không thành công.');
  } finally {
    importing.value = false;
  }
}

async function confirmImport() {
  if (!preview.value) return;
  const rows = preview.value.rows
    .filter((row) => (row.errors?.length ?? 0) === 0)
    .map((row) => row.data);
  if (rows.length === 0) {
    importError.value = 'Không có dòng hợp lệ nào để nhập.';
    return;
  }
  importing.value = true;
  importError.value = null;
  try {
    const result = await api.post<{ created: number; skipped: number }>(
      `${basePath}/guest-households/import/confirm`,
      { rows, skipDuplicates: skipDuplicates.value },
    );
    toast.add({
      title: `Đã nhập ${result.created} hộ khách`,
      description: result.skipped > 0 ? `Bỏ qua ${result.skipped} dòng trùng/không hợp lệ.` : undefined,
      color: 'success',
    });
    preview.value = null;
    importText.value = '';
    importBase64.value = null;
    importFileName.value = '';
    importOpen.value = false;
    await refresh();
  } catch (err) {
    importError.value = errorMessage(err, 'Nhập danh sách không thành công.');
  } finally {
    importing.value = false;
  }
}

async function onExport(format: 'csv' | 'xlsx' | 'pdf') {
  try {
    await download('guests', format);
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Xuất file không thành công.'), color: 'error' });
  }
}
</script>

<template>
  <PlanningProjectShell :project-id="projectId">
    <PlanningState :loading="loading" :error="error" error-fallback="Không tải được danh sách khách mời." @retry="refresh">
      <div v-if="data" class="space-y-6">
        <!-- Summary -->
        <section v-if="data.summary" class="grid gap-4 sm:grid-cols-3" aria-label="Tổng quan khách mời">
          <div class="wh-card">
            <p class="text-sm text-(--wh-text-muted)">Số hộ khách</p>
            <p class="mt-1 text-2xl font-bold tabular-nums">{{ data.summary.households }}</p>
          </div>
          <div class="wh-card">
            <p class="text-sm text-(--wh-text-muted)">Tổng người được mời</p>
            <p class="mt-1 text-2xl font-bold tabular-nums">{{ data.summary.invitedPeople }}</p>
          </div>
          <div class="wh-card">
            <p class="text-sm text-(--wh-text-muted)">Theo bên</p>
            <p class="mt-1 text-sm">
              <template v-if="data.summary.bySide && Object.keys(data.summary.bySide).length > 0">
                <span v-for="(count, side) in data.summary.bySide" :key="side" class="mr-3">
                  {{ sideLabel(side) }}: <strong class="tabular-nums">{{ count }}</strong>
                </span>
              </template>
              <span v-else>Chưa có dữ liệu</span>
            </p>
          </div>
        </section>
        <section
          v-if="(data.summary?.byEvent?.length ?? 0) > 0"
          class="wh-card"
          aria-labelledby="rsvp-heading"
        >
          <h2 id="rsvp-heading" class="text-lg font-bold">Xác nhận tham dự theo sự kiện</h2>
          <div class="mt-3 overflow-x-auto">
            <table class="wh-table">
              <thead>
                <tr><th>Sự kiện</th><th class="num">Hộ được mời</th><th class="num">Người được mời</th><th class="num">Tham dự</th><th class="num">Từ chối</th><th class="num">Chưa trả lời</th></tr>
              </thead>
              <tbody>
                <tr v-for="row in data.summary?.byEvent ?? []" :key="row.eventId">
                  <td class="font-medium">{{ eventTitle(row.eventId) }}</td>
                  <td class="num">{{ row.invitedHouseholds ?? '—' }}</td>
                  <td class="num">{{ row.invitedPeople ?? '—' }}</td>
                  <td class="num">{{ row.attending ?? 0 }}</td>
                  <td class="num">{{ row.declined ?? 0 }}</td>
                  <td class="num">{{ row.pending ?? 0 }}</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        <div class="grid items-start gap-6 lg:grid-cols-5">
          <!-- Form + import -->
          <div class="space-y-6 lg:col-span-2">
            <section class="wh-card" aria-labelledby="form-heading">
              <h2 id="form-heading" class="text-lg font-bold">
                {{ editingId ? 'Sửa hộ khách' : 'Thêm hộ khách' }}
              </h2>
              <UAlert v-if="formError" color="error" variant="soft" :title="formError" class="mt-3" role="alert" />
              <form class="mt-4 space-y-4" novalidate @submit.prevent="onSave">
                <div>
                  <label class="wh-label" for="g-name">Tên hộ khách *</label>
                  <input id="g-name" v-model="form.name" class="wh-input" type="text" placeholder="Ví dụ: Gia đình bác Hùng" />
                </div>
                <div class="grid gap-4 sm:grid-cols-2">
                  <div>
                    <label class="wh-label" for="g-side">Bên</label>
                    <select id="g-side" v-model="form.side" class="wh-input">
                      <option v-for="o in sideOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
                    </select>
                  </div>
                  <div>
                    <label class="wh-label" for="g-priority">Mức ưu tiên</label>
                    <select id="g-priority" v-model="form.priority" class="wh-input">
                      <option v-for="o in priorityOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
                    </select>
                  </div>
                  <div>
                    <label class="wh-label" for="g-relation">Quan hệ</label>
                    <input id="g-relation" v-model="form.relation" class="wh-input" type="text" placeholder="Ví dụ: Bác ruột chú rể" />
                  </div>
                  <div>
                    <label class="wh-label" for="g-phone">Số điện thoại</label>
                    <input id="g-phone" v-model="form.phone" class="wh-input" type="tel" />
                  </div>
                  <div>
                    <label class="wh-label" for="g-email">Email</label>
                    <input id="g-email" v-model="form.email" class="wh-input" type="email" />
                  </div>
                  <div>
                    <label class="wh-label" for="g-address">Địa chỉ</label>
                    <input id="g-address" v-model="form.address" class="wh-input" type="text" />
                  </div>
                  <div>
                    <label class="wh-label" for="g-invited">Số người mời</label>
                    <input id="g-invited" v-model="form.invitedCount" class="wh-input" type="number" min="1" />
                  </div>
                  <div>
                    <label class="wh-label" for="g-plus">Người đi kèm</label>
                    <input id="g-plus" v-model="form.plusOnes" class="wh-input" type="number" min="0" />
                  </div>
                  <div>
                    <label class="wh-label" for="g-children">Trẻ em</label>
                    <input id="g-children" v-model="form.children" class="wh-input" type="number" min="0" />
                  </div>
                  <div>
                    <label class="wh-label" for="g-veg">Suất ăn chay</label>
                    <input id="g-veg" v-model="form.vegetarianCount" class="wh-input" type="number" min="0" />
                  </div>
                </div>
                <fieldset>
                  <legend class="wh-label">Mời dự sự kiện</legend>
                  <p v-if="data.events.length === 0" class="text-sm text-(--wh-text-muted)">
                    Chưa có sự kiện nào. Tạo sự kiện ở mục Sự kiện để mời theo từng lễ.
                  </p>
                  <label v-for="event in data.events" :key="event.id" class="flex items-center gap-2 py-1 text-sm">
                    <input v-model="form.eventIds" type="checkbox" :value="event.id" class="size-4 accent-(--wh-brand)" />
                    {{ event.title }}
                    <span class="text-(--wh-text-muted)">({{ formatDate(event.startsAt) }})</span>
                  </label>
                </fieldset>
                <div>
                  <label class="wh-label" for="g-allergy">Dị ứng / lưu ý ăn uống</label>
                  <input id="g-allergy" v-model="form.allergyNotes" class="wh-input" type="text" />
                </div>
                <div>
                  <label class="wh-label" for="g-notes">Ghi chú</label>
                  <textarea id="g-notes" v-model="form.notes" class="wh-input" rows="2" />
                </div>
                <div class="flex gap-2">
                  <UButton type="submit" color="primary" :loading="saving" :disabled="saving">
                    {{ editingId ? 'Lưu thay đổi' : 'Thêm hộ khách' }}
                  </UButton>
                  <UButton v-if="editingId" color="neutral" variant="ghost" @click="resetForm">Huỷ sửa</UButton>
                </div>
              </form>
            </section>

            <!-- Import -->
            <section class="wh-card" aria-labelledby="import-heading">
              <div class="flex items-center justify-between gap-2">
                <h2 id="import-heading" class="text-lg font-bold">Nhập danh sách khách</h2>
                <UButton color="neutral" variant="soft" size="sm" @click="importOpen = !importOpen">
                  {{ importOpen ? 'Thu gọn' : 'Mở nhập danh sách' }}
                </UButton>
              </div>
              <div v-if="importOpen" class="mt-4 space-y-4">
                <p class="text-sm text-(--wh-text-muted)">
                  Dán từ Excel/Google Sheets (mỗi dòng một hộ, dòng đầu là tiêu đề cột)
                  hoặc chọn file CSV, TSV, XLSX. Bạn sẽ xem trước và gán cột trước khi nhập.
                </p>
                <UAlert v-if="importError" color="error" variant="soft" :title="importError" role="alert" />
                <div>
                  <label class="wh-label" for="import-file">File danh sách</label>
                  <input id="import-file" class="wh-input" type="file" accept=".csv,.tsv,.txt,.xlsx" @change="onImportFile" />
                  <p v-if="importFileName" class="mt-1 text-sm text-(--wh-text-muted)">
                    Đã chọn: {{ importFileName }} ({{ importFormat.toUpperCase() }})
                  </p>
                </div>
                <div>
                  <label class="wh-label" for="import-text">Hoặc dán danh sách tại đây</label>
                  <textarea
                    id="import-text"
                    v-model="importText"
                    class="wh-input font-mono text-xs"
                    rows="6"
                    placeholder="Tên hộ khách&#9;Số điện thoại&#9;Số người mời"
                    @input="importFormat = 'paste'"
                  />
                </div>
                <UButton color="primary" variant="soft" :loading="importing" @click="runPreview">
                  Xem trước danh sách
                </UButton>

                <div v-if="preview" class="space-y-4">
                  <p class="text-sm">
                    <strong class="tabular-nums">{{ preview.validCount }}</strong> dòng hợp lệ ·
                    <strong class="tabular-nums">{{ preview.errorCount }}</strong> dòng lỗi ·
                    <strong class="tabular-nums">{{ preview.duplicateCount }}</strong> dòng trùng
                  </p>
                  <fieldset>
                    <legend class="wh-label">Gán cột trong file với trường dữ liệu</legend>
                    <div class="grid gap-2 sm:grid-cols-2">
                      <label v-for="header in preview.headers" :key="header" class="text-sm">
                        <span class="mb-1 block font-medium">{{ header }}</span>
                        <select v-model="mapping[header]" class="wh-input">
                          <option v-for="target in mappingTargets" :key="target.value" :value="target.value">
                            {{ target.label }}
                          </option>
                        </select>
                      </label>
                    </div>
                    <UButton color="neutral" variant="soft" size="sm" class="mt-2" :loading="importing" @click="runPreview">
                      Xem trước lại với cách gán cột này
                    </UButton>
                  </fieldset>
                  <div class="max-h-80 overflow-auto rounded-xl border border-(--wh-border)">
                    <table class="wh-table">
                      <thead>
                        <tr>
                          <th>Dòng</th>
                          <th v-for="header in preview.headers" :key="header">{{ header }}</th>
                          <th>Trạng thái</th>
                        </tr>
                      </thead>
                      <tbody>
                        <tr v-for="row in preview.rows" :key="row.rowNumber">
                          <td class="tabular-nums">{{ row.rowNumber }}</td>
                          <td v-for="header in preview.headers" :key="header">
                            {{ row.data[header] ?? row.data[mapping[header] ?? ''] ?? '—' }}
                          </td>
                          <td>
                            <UBadge v-if="(row.errors?.length ?? 0) > 0" color="error" variant="soft">
                              {{ row.errors?.join('; ') }}
                            </UBadge>
                            <UBadge v-else-if="row.duplicateOf" color="warning" variant="soft">
                              Trùng với hộ đã có
                            </UBadge>
                            <UBadge v-else color="success" variant="soft">Hợp lệ</UBadge>
                          </td>
                        </tr>
                      </tbody>
                    </table>
                  </div>
                  <label class="flex items-center gap-2 text-sm">
                    <input v-model="skipDuplicates" type="checkbox" class="size-4 accent-(--wh-brand)" />
                    Bỏ qua các dòng trùng với hộ khách đã có
                  </label>
                  <UButton color="primary" :loading="importing" @click="confirmImport">
                    Nhập {{ preview.validCount }} hộ khách hợp lệ
                  </UButton>
                </div>
              </div>
            </section>
          </div>

          <!-- List -->
          <section class="lg:col-span-3" aria-labelledby="list-heading">
            <div class="flex flex-wrap items-center justify-between gap-2">
              <h2 id="list-heading" class="text-lg font-bold">
                Danh sách hộ khách
                <span class="text-sm font-medium text-(--wh-text-muted)">({{ filtered.length }}/{{ data.households.length }})</span>
              </h2>
              <span class="flex gap-1.5">
                <UButton
                  v-for="format in (['csv', 'xlsx', 'pdf'] as const)"
                  :key="format"
                  color="neutral"
                  variant="soft"
                  size="xs"
                  :loading="downloading === `guests-${format}`"
                  @click="onExport(format)"
                >
                  Xuất {{ format.toUpperCase() }}
                </UButton>
              </span>
            </div>
            <div class="mt-3 flex flex-wrap gap-2">
              <input v-model="search" class="wh-input max-w-56" type="search" placeholder="Tìm tên, SĐT, quan hệ…" aria-label="Tìm hộ khách" />
              <select v-model="sideFilter" class="wh-input max-w-44" aria-label="Lọc theo bên">
                <option value="all">Cả hai nhà</option>
                <option v-for="o in sideOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
              </select>
            </div>
            <p
              v-if="filtered.length === 0"
              class="mt-4 rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-6 text-center text-(--wh-text-muted)"
            >
              Chưa có hộ khách nào khớp bộ lọc. Thêm từng hộ hoặc nhập danh sách từ Excel.
            </p>
            <ul v-else class="mt-4 space-y-2">
              <li v-for="household in filtered" :key="household.id" class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-4">
                <div class="flex flex-wrap items-start justify-between gap-2">
                  <div class="min-w-0">
                    <p class="font-semibold">
                      {{ household.name }}
                      <UBadge color="primary" variant="soft" class="ml-1">{{ sideLabel(household.side) }}</UBadge>
                      <UBadge color="neutral" variant="soft" class="ml-1">{{ priorityLabel(household.priority) }}</UBadge>
                    </p>
                    <p class="mt-0.5 text-sm text-(--wh-text-muted)">
                      <span v-if="household.relation">{{ household.relation }} · </span>
                      Mời {{ household.invitedCount ?? 1 }} người
                      <span v-if="household.plusOnes">+ {{ household.plusOnes }} đi kèm</span>
                      <span v-if="household.children">· {{ household.children }} trẻ em</span>
                      <span v-if="household.vegetarianCount">· {{ household.vegetarianCount }} suất chay</span>
                      <span v-if="household.phone">· {{ household.phone }}</span>
                    </p>
                    <p v-if="(household.eventIds?.length ?? 0) > 0" class="mt-1 flex flex-wrap gap-1.5">
                      <UBadge v-for="eventId in household.eventIds ?? []" :key="eventId" color="neutral" variant="soft">
                        {{ eventTitle(eventId) }}
                        <template v-if="household.rsvps?.find((r) => r.eventId === eventId)">
                          — {{ rsvpStatusLabel(household.rsvps?.find((r) => r.eventId === eventId)?.status) }}
                          <template v-if="household.rsvps?.find((r) => r.eventId === eventId)?.status === 'attending'">
                            ({{ household.rsvps?.find((r) => r.eventId === eventId)?.attendingCount ?? '?' }} người)
                          </template>
                        </template>
                      </UBadge>
                    </p>
                    <p v-else class="mt-1 text-sm text-(--wh-status-warning)">Chưa gắn sự kiện mời nào.</p>
                    <p v-if="household.allergyNotes" class="mt-1 text-sm">Lưu ý ăn uống: {{ household.allergyNotes }}</p>
                    <p v-if="household.notes" class="mt-1 text-sm text-(--wh-text-muted)">{{ household.notes }}</p>
                  </div>
                  <div class="flex gap-1.5">
                    <UButton color="neutral" variant="soft" size="sm" @click="startEdit(household)">Sửa</UButton>
                    <UButton color="error" variant="soft" size="sm" @click="onDelete(household)">Xoá</UButton>
                  </div>
                </div>
              </li>
            </ul>
          </section>
        </div>
      </div>
    </PlanningState>
  </PlanningProjectShell>
</template>
